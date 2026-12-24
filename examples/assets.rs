//! Génère les fichiers dérivés du code : page de manuel, complétions et captures.
//!
//! ```sh
//! cargo run --example assets -- man dist/          # hdg-nm.1
//! cargo run --example assets -- completions dist/  # bash, zsh, fish
//! cargo run --example assets -- captures docs/captures/
//! ```

use std::{env, error::Error, fmt::Write as _, fs, path::Path};

use base64::{Engine, engine::general_purpose::STANDARD};
use clap::CommandFactory;
use clap_complete::Shell;
use hdg_nm::{
    app::{App, View},
    cli::Cli,
    demo::{Demo, WRONG_PASSWORD},
    input::Key,
    ui::{self, theme::Theme},
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Buffer,
    style::{Color, Modifier},
};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [kind, directory] = arguments.as_slice() else {
        return Err("usage : assets <man|completions|captures> <dossier>".into());
    };
    let directory = Path::new(directory);
    fs::create_dir_all(directory)?;
    match kind.as_str() {
        "man" => manual(directory),
        "completions" => completions(directory),
        "captures" => captures(directory),
        _ => Err(format!("type inconnu : {kind}").into()),
    }
}

fn manual(directory: &Path) -> Result {
    clap_mangen::Man::new(Cli::command())
        .render(&mut fs::File::create(directory.join("hdg-nm.1"))?)?;
    Ok(())
}

fn completions(directory: &Path) -> Result {
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        clap_complete::generate_to(shell, &mut Cli::command(), "hdg-nm", directory)?;
    }
    Ok(())
}

/// Interface pilotée par la démonstration, avec une horloge simulée.
struct Scene {
    app: App,
    demo: Demo,
    now: u64,
}

impl Scene {
    fn new(view: View) -> Self {
        // Date fixe : deux générations donnent des fichiers identiques.
        let now = 1_767_225_600_000;
        let mut scene = Self {
            app: App::new(now, view),
            demo: Demo::new(now),
            now,
        };
        // Laisse le graphe de débit se remplir.
        scene.wait(45_000);
        scene
    }

    fn wait(&mut self, duration: u64) {
        let end = self.now + duration;
        while self.now < end {
            self.now = (self.now + 100).min(end);
            self.app.on_tick(self.now);
            for event in self.demo.poll(self.now) {
                self.app.on_event(event);
            }
        }
    }

    fn keys(&mut self, keys: &[Key]) -> &mut Self {
        for key in keys {
            for command in self.app.on_key(*key) {
                self.demo.send(command, self.now);
            }
            self.wait(100);
        }
        self
    }

    fn save(&self, path: &Path, width: u16, height: u16) -> Result {
        let mut terminal = Terminal::new(TestBackend::new(width, height))?;
        terminal.draw(|frame| {
            ui::render(frame, &self.app, &Theme::TRUECOLOR);
        })?;
        fs::write(path, svg(terminal.backend().buffer()))?;
        Ok(())
    }
}

fn captures(directory: &Path) -> Result {
    let down = Key::Down;
    let save = |scene: &Scene, name: &str| scene.save(&directory.join(name), 110, 28);

    save(&Scene::new(View::Wifi), "wifi.svg")?;
    save(&Scene::new(View::Connections), "connexions.svg")?;
    save(&Scene::new(View::Devices), "appareils.svg")?;

    let mut scene = Scene::new(View::Wifi);
    scene.keys(&[down, down, down, Key::Enter]);
    scene.app.on_paste("correct horse battery");
    save(&scene, "mot-de-passe.svg")?;

    let mut scene = Scene::new(View::Wifi);
    scene.keys(&[down, down, down, Key::Enter]);
    scene.app.on_paste(WRONG_PASSWORD);
    scene.keys(&[Key::Enter]).wait(2_000);
    save(&scene, "refus.svg")?;

    let mut scene = Scene::new(View::Connections);
    scene.keys(&[Key::Char('e')]);
    // Descend jusqu'à la méthode IPv4 et la passe en manuel.
    scene.keys(&[down; 9]).keys(&[Key::Right, down]);
    scene.app.on_paste("192.0.2.24/24");
    save(&scene, "editeur.svg")?;

    let mut scene = Scene::new(View::Wifi);
    scene.keys(&[Key::Char('p')]);
    save(&scene, "partage.svg")?;
    Ok(())
}

const FONT: &str = "docs/site/polices/jetbrains-mono-nerd-regular.woff2";
const CELL_WIDTH: f64 = 8.4;
const CELL_HEIGHT: f64 = 19.0;
const MARGIN: f64 = 14.0;

/// Convertit une grille en SVG autonome. La police, réduite aux caractères employés, est
/// incorporée : le rendu est identique partout, y compris sur GitHub.
fn svg(buffer: &Buffer) -> String {
    let font = fs::read(FONT).map_or_else(|_| String::new(), |bytes| STANDARD.encode(bytes));
    let area = buffer.area;
    let width = f64::from(area.width) * CELL_WIDTH + 2.0 * MARGIN;
    let height = f64::from(area.height) * CELL_HEIGHT + 2.0 * MARGIN;
    // Les fonds passent d'abord : une icône peut déborder sur la cellule voisine.
    let (mut out, mut texts) = (String::new(), String::new());
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width:.1} {height:.1}\" \
         font-family=\"'hdg-mono','JetBrainsMono Nerd Font',monospace\" font-size=\"14\">\n\
         <style>@font-face{{font-family:hdg-mono;src:url(data:font/woff2;base64,{font})}}\
         text{{white-space:pre;dominant-baseline:central}}.b{{font-weight:700}}\
         .u{{text-decoration:underline;text-underline-offset:3px}}</style>\n\
         <rect width=\"{width:.1}\" height=\"{height:.1}\" rx=\"12\" fill=\"#000\"/>\n"
    );
    for y in 0..area.height {
        let mut x = 0;
        while x < area.width {
            let cell = &buffer[(x, y)];
            let (mut fg, mut bg) = (color(cell.fg), color(cell.bg));
            if cell.modifier.contains(Modifier::REVERSED) {
                (fg, bg) = (Some(bg.unwrap_or_else(|| "#000000".into())), fg);
            }
            // Regroupe les cellules voisines de même style.
            let mut end = x + 1;
            let special =
                |symbol: &str| symbol.chars().any(|c| !c.is_ascii() && !c.is_alphabetic());
            if !special(cell.symbol()) {
                while end < area.width {
                    let next = &buffer[(end, y)];
                    let same =
                        (next.fg, next.bg, next.modifier) == (cell.fg, cell.bg, cell.modifier);
                    if !same || special(next.symbol()) {
                        break;
                    }
                    end += 1;
                }
            }
            let text: String = (x..end).map(|x| buffer[(x, y)].symbol()).collect();
            let left = f64::from(x) * CELL_WIDTH + MARGIN;
            let top = f64::from(y) * CELL_HEIGHT + MARGIN;
            let span = f64::from(end - x) * CELL_WIDTH;
            if let Some(bg) = bg {
                let _ = writeln!(
                    out,
                    "<rect x=\"{left:.1}\" y=\"{top:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{bg}\"/>",
                    span + 0.3,
                    CELL_HEIGHT + 0.3
                );
            }
            if text == "▀" {
                let _ = writeln!(
                    out,
                    "<rect x=\"{left:.1}\" y=\"{top:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\"/>",
                    span + 0.3,
                    CELL_HEIGHT / 2.0 + 0.1,
                    fg.unwrap_or_default()
                );
            } else if !text.trim().is_empty() {
                let mut class = String::new();
                if cell.modifier.contains(Modifier::BOLD) {
                    class.push('b');
                }
                if cell.modifier.contains(Modifier::UNDERLINED) {
                    class.push_str(" u");
                }
                let class = if class.is_empty() {
                    class
                } else {
                    format!(" class=\"{}\"", class.trim())
                };
                let _ = writeln!(
                    texts,
                    "<text x=\"{left:.1}\" y=\"{:.1}\" fill=\"{}\"{class}>{}</text>",
                    top + CELL_HEIGHT / 2.0,
                    fg.unwrap_or_else(|| "#eef1f4".into()),
                    text.trim_end()
                        .replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;")
                );
            }
            x = end;
        }
    }
    out.push_str(&texts);
    out.push_str("</svg>\n");
    out
}

fn color(color: Color) -> Option<String> {
    match color {
        Color::Rgb(r, g, b) => Some(format!("#{r:02x}{g:02x}{b:02x}")),
        _ => None,
    }
}
