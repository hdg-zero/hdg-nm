//! Démonstration interactive : la véritable interface de hdg-nm, compilée en WebAssembly et
//! branchée sur le `NetworkManager` simulé de [`hdg_nm::demo`].
//!
//! La page transmet les entrées et affiche les lignes de HTML renvoyées par [`Player::frame`].

use std::{fmt::Write as _, time::Duration};

use hdg_nm::{
    app::{
        App, View,
        keymap::{BINDINGS, DIALOG_KEYS},
    },
    demo::Demo,
    input::{Key, Mouse},
    message::Command,
    ui::{self, theme::Theme},
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::{Buffer, Cell},
    style::{Color, Modifier},
};
use wasm_bindgen::prelude::wasm_bindgen;

/// Une session de démonstration. Les dates sont en millisecondes Unix.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Player {
    app: App,
    demo: Demo,
    terminal: Terminal<TestBackend>,
    rows: Vec<String>,
}

#[wasm_bindgen]
impl Player {
    #[wasm_bindgen(constructor)]
    pub fn new(now: f64, columns: u16, rows: u16) -> Self {
        let now = millis(now);
        let Ok(terminal) = Terminal::new(TestBackend::new(columns, rows));
        Self {
            app: App::new(now, View::Wifi),
            demo: Demo::new(now),
            terminal,
            rows: Vec::new(),
        }
    }

    pub fn resize(&mut self, columns: u16, rows: u16) {
        self.terminal.backend_mut().resize(columns, rows);
        self.rows.clear();
    }

    /// Fait avancer la session et dessine. Renvoie les lignes modifiées, sous la forme
    /// alternée numéro, HTML.
    pub fn frame(&mut self, now: f64) -> Vec<String> {
        let now = millis(now);
        self.app.on_tick(now);
        for event in self.demo.poll(now) {
            self.app.on_event(event);
        }
        let mut drawn = None;
        let Ok(_) = self
            .terminal
            .draw(|frame| drawn = Some(ui::render(frame, &self.app, &Theme::TRUECOLOR)));
        self.app.set_drawn(drawn.unwrap_or_default());

        let buffer = self.terminal.backend().buffer();
        let height = usize::from(buffer.area.height);
        self.rows.resize(height, String::new());
        let mut changed = Vec::new();
        for (index, old) in (0..buffer.area.height).zip(&mut self.rows) {
            let html = row(buffer, index);
            if html != *old {
                changed.extend([index.to_string(), html.clone()]);
                *old = html;
            }
        }
        changed
    }

    /// Délai avant la prochaine image utile, en millisecondes ; négatif si rien n'est prévu.
    pub fn next(&self, now: f64) -> i32 {
        let tick = self.app.next_tick();
        let due = self
            .demo
            .next_due()
            .map(|due| Duration::from_millis(due.saturating_sub(millis(now))));
        [tick, due].into_iter().flatten().min().map_or(-1, |delay| {
            i32::try_from(delay.as_millis()).unwrap_or(i32::MAX)
        })
    }

    /// Transmet une touche, nommée comme `KeyboardEvent.key`. Renvoie faux si elle ne
    /// concerne pas l'interface : le navigateur la garde alors.
    pub fn key(&mut self, name: &str, control: bool, shift: bool, now: f64) -> bool {
        let Some(key) = translate(name, control, shift) else {
            return false;
        };
        self.app.on_tick(millis(now));
        let commands = self.app.on_key(key);
        self.run(commands, now);
        true
    }

    pub fn click(&mut self, column: u16, row: u16, now: f64) {
        self.app.on_tick(millis(now));
        let commands = self.app.on_mouse(Mouse::Click { column, row });
        self.run(commands, now);
    }

    pub fn paste(&mut self, text: &str) {
        self.app.on_paste(text);
    }

    /// Vrai si Échap n'a plus rien à fermer : la page peut reprendre le clavier.
    #[wasm_bindgen(getter)]
    pub fn at_rest(&self) -> bool {
        self.app.dialog.is_none() && !self.app.filtering && self.app.filter.is_empty()
    }

    #[wasm_bindgen(getter)]
    pub fn quit(&self) -> bool {
        self.app.quit
    }

    fn run(&mut self, commands: Vec<Command>, now: f64) {
        for command in commands {
            self.demo.send(command, millis(now));
        }
    }
}

/// Raccourcis de l'interface, par groupes de quatre : touches, description, vues, touche à
/// transmettre à [`Player::key`]. Les deux derniers sont vides pour les dialogues.
#[wasm_bindgen]
pub fn shortcuts() -> Vec<String> {
    let views = |views: &[View]| {
        let views = if views.is_empty() { &View::ALL } else { views };
        let labels: Vec<_> = views.iter().map(|view| view.label()).collect();
        labels.join(",")
    };
    BINDINGS
        .iter()
        .flat_map(|binding| {
            [
                binding.shown.to_owned(),
                binding.help.to_owned(),
                views(binding.views),
                binding
                    .keys
                    .first()
                    .map_or_else(String::new, |key| name(*key)),
            ]
        })
        .chain(DIALOG_KEYS.iter().flat_map(|(keys, help)| {
            [
                (*keys).to_owned(),
                (*help).to_owned(),
                String::new(),
                String::new(),
            ]
        }))
        .collect()
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn millis(now: f64) -> u64 {
    now as u64
}

const NAMED: &[(&str, Key)] = &[
    ("Enter", Key::Enter),
    ("Escape", Key::Esc),
    ("Tab", Key::Tab),
    ("Shift+Tab", Key::BackTab),
    ("Backspace", Key::Backspace),
    ("Delete", Key::Delete),
    ("ArrowUp", Key::Up),
    ("ArrowDown", Key::Down),
    ("ArrowLeft", Key::Left),
    ("ArrowRight", Key::Right),
    ("Home", Key::Home),
    ("End", Key::End),
    ("PageUp", Key::PageUp),
    ("PageDown", Key::PageDown),
];

fn translate(name: &str, control: bool, shift: bool) -> Option<Key> {
    if name == "Tab" && shift {
        return Some(Key::BackTab);
    }
    if let Some((_, key)) = NAMED.iter().find(|(other, _)| *other == name) {
        return Some(*key);
    }
    let mut chars = name.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    match c.to_ascii_lowercase() {
        // Les autres raccourcis Ctrl appartiennent au navigateur (copier, recharger…).
        c @ ('r' | 's' | 'u' | 'a' | 'e') if control => Some(Key::Ctrl(c)),
        _ if control => None,
        _ => Some(Key::Char(c)),
    }
}

fn name(key: Key) -> String {
    match key {
        Key::Char(c) => c.to_string(),
        key => NAMED
            .iter()
            .find(|(_, other)| *other == key)
            .map_or_else(String::new, |(name, _)| (*name).to_owned()),
    }
}

/// Convertit une ligne de la grille en HTML : un élément par suite de cellules de même style.
fn row(buffer: &Buffer, y: u16) -> String {
    let cells: Vec<&Cell> = (0..buffer.area.width).map(|x| &buffer[(x, y)]).collect();
    let mut html = String::new();
    let mut start = 0;
    while start < cells.len() {
        let first = cells[start];
        // Une icône peut être plus large que sa cellule : isolée, elle ne décale rien.
        let mut end = start + 1;
        if !is_icon(first) {
            let half = is_half(first);
            while end < cells.len()
                && !is_icon(cells[end])
                && is_half(cells[end]) == half
                && same_style(first, cells[end])
            {
                end += 1;
            }
        }
        let text: String = cells[start..end].iter().map(|cell| cell.symbol()).collect();
        if text.trim().is_empty()
            && css(first.bg).is_none()
            && !first.modifier.contains(Modifier::REVERSED)
        {
            html.push_str(&text);
        } else {
            open(&mut html, first);
            html.push_str(&escape(&text));
            html.push_str("</i>");
        }
        start = end;
    }
    html
}

fn is_icon(cell: &Cell) -> bool {
    cell.symbol()
        .chars()
        .any(|c| matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..))
}

fn is_half(cell: &Cell) -> bool {
    cell.symbol() == "▀"
}

fn same_style(a: &Cell, b: &Cell) -> bool {
    (a.fg, a.bg, a.modifier) == (b.fg, b.bg, b.modifier)
}

fn open(html: &mut String, cell: &Cell) {
    let (mut fg, mut bg) = (css(cell.fg), css(cell.bg));
    if cell.modifier.contains(Modifier::REVERSED) {
        (fg, bg) = (Some(bg.unwrap_or_else(|| "#000".into())), fg);
    }
    html.push_str("<i");
    let classes: Vec<_> = [
        (cell.modifier.contains(Modifier::BOLD), "b"),
        (cell.modifier.contains(Modifier::UNDERLINED), "u"),
        (is_icon(cell), "g"),
        (is_half(cell), "h"),
    ]
    .into_iter()
    .filter_map(|(applies, class)| applies.then_some(class))
    .collect();
    if !classes.is_empty() {
        let _ = write!(html, " class=\"{}\"", classes.join(" "));
    }
    html.push_str(" style=\"");
    if is_half(cell) {
        let _ = write!(
            html,
            "background:linear-gradient({} 50%,{} 50%)\">",
            fg.as_deref().unwrap_or("#eef1f4"),
            bg.as_deref().unwrap_or("#000")
        );
        return;
    }
    if let Some(fg) = fg {
        let _ = write!(html, "color:{fg};");
    }
    if let Some(bg) = bg {
        let _ = write!(html, "background:{bg}");
    }
    html.push_str("\">");
}

fn css(color: Color) -> Option<String> {
    match color {
        Color::Rgb(r, g, b) => Some(format!("#{r:02x}{g:02x}{b:02x}")),
        _ => None,
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_767_225_600_000.0;

    #[test]
    fn seules_les_lignes_modifiees_sont_renvoyees() {
        let mut player = Player::new(NOW, 100, 30);
        assert_eq!(player.frame(NOW).len(), 60);
        assert_eq!(player.frame(NOW), Vec::<String>::new());
        assert!(player.key("ArrowDown", false, false, NOW));
        let changed = player.frame(NOW);
        assert!(!changed.is_empty() && changed.len() < 60);
    }

    #[test]
    fn texte_saisi_echappe() {
        let mut player = Player::new(NOW, 100, 30);
        player.frame(NOW);
        player.key("/", false, false, NOW);
        player.paste("<img src=x>");
        let html = player.frame(NOW).concat();
        assert!(html.contains("&lt;img") && !html.contains("<img"));
    }

    #[test]
    fn raccourcis_du_navigateur_preserves() {
        assert_eq!(translate("c", true, false), None);
        assert_eq!(translate("F5", false, false), None);
        assert_eq!(translate("Tab", false, true), Some(Key::BackTab));
    }

    #[test]
    fn raccourcis_transmissibles() {
        for entry in shortcuts()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|e| !e[2].is_empty())
        {
            assert!(translate(&entry[3], false, false).is_some(), "{entry:?}");
        }
    }
}
