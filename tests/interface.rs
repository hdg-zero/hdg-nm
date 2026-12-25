//! Tests de l'interface complète : touches et souris en entrée, état et texte affiché en
//! sortie. La démonstration tient lieu de `NetworkManager`, avec une horloge simulée.

use hdg_nm::{
    app::{App, Target, View, dialog::Dialog, keymap::Action},
    demo::{Demo, WRONG_PASSWORD},
    input::{Key, Mouse},
    message::{Command, Event, Level, Notice, SecretField, SecretRequest},
    model::{Phase, Secret},
    ui::{self, theme::Theme},
};
use ratatui::{Terminal, backend::TestBackend};

const START: u64 = 1_767_225_600_000;

struct Scene {
    app: App,
    demo: Demo,
    now: u64,
    size: (u16, u16),
    /// Commandes émises par l'interface.
    sent: Vec<Command>,
}

impl Scene {
    fn new(view: View) -> Self {
        let mut scene = Self {
            app: App::new(START, view),
            demo: Demo::new(START),
            now: START,
            size: (100, 30),
            sent: Vec::new(),
        };
        scene.wait(5_000);
        scene
    }

    fn wait(&mut self, duration: u64) {
        let end = self.now + duration;
        while self.now < end {
            self.now += 100;
            self.app.on_tick(self.now);
            for event in self.demo.poll(self.now) {
                self.app.on_event(event);
            }
        }
        self.draw();
    }

    fn draw(&mut self) -> String {
        let mut terminal =
            Terminal::new(TestBackend::new(self.size.0, self.size.1)).expect("terminal de test");
        let mut drawn = None;
        terminal
            .draw(|frame| drawn = Some(ui::render(frame, &self.app, &Theme::ANSI.plain())))
            .expect("rendu");
        self.app.set_drawn(drawn.expect("rendu effectué"));
        terminal
            .backend()
            .to_string()
            .lines()
            .map(|line| line.trim_matches('"').trim_end())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn run(&mut self, commands: Vec<Command>) {
        for command in commands {
            self.sent.push(command.clone());
            self.demo.send(command, self.now);
        }
        self.wait(100);
    }

    fn press(&mut self, keys: &[Key]) {
        for key in keys {
            let commands = self.app.on_key(*key);
            self.run(commands);
        }
    }

    /// Clique au centre d'une zone déclarée par le dernier rendu.
    fn click(&mut self, target: Target) {
        let area = self.area(target);
        let commands = self.app.on_mouse(Mouse::Click {
            column: area.0,
            row: area.1,
        });
        self.run(commands);
    }

    fn area(&self, target: Target) -> (u16, u16) {
        let mut terminal =
            Terminal::new(TestBackend::new(self.size.0, self.size.1)).expect("terminal de test");
        let mut drawn = None;
        terminal
            .draw(|frame| drawn = Some(ui::render(frame, &self.app, &Theme::TRUECOLOR)))
            .expect("rendu");
        let hit = drawn
            .expect("rendu effectué")
            .hits
            .into_iter()
            .rfind(|hit| hit.target == target)
            .unwrap_or_else(|| panic!("{target:?} absent"));
        (
            hit.area.x + hit.area.width / 2,
            hit.area.y + hit.area.height / 2,
        )
    }

    /// Sélectionne un réseau par son nom, au moyen du filtre.
    fn find(&mut self, name: &str) {
        self.press(&[Key::Esc, Key::Char('/')]);
        self.app.on_paste(name);
        self.press(&[Key::Enter]);
    }

    fn phase(&self, name: &str) -> Phase {
        self.app
            .snapshot
            .as_ref()
            .and_then(|s| s.profiles.iter().find(|p| p.name == name))
            .map_or(Phase::Idle, |p| p.phase)
    }

    fn has_profile(&self, name: &str) -> bool {
        self.app
            .snapshot
            .as_ref()
            .is_some_and(|s| s.profiles.iter().any(|p| p.name == name))
    }
}

const JOINED: &str = "Voisin du dessus";

#[test]
fn rejoindre_un_reseau() {
    let mut scene = Scene::new(View::Wifi);
    scene.find("voisin");
    scene.press(&[Key::Enter]);
    assert!(matches!(scene.app.dialog, Some(Dialog::Prompt(_))));

    // Une phrase trop courte est signalée sans rien envoyer.
    scene.app.on_paste("court");
    scene.press(&[Key::Enter]);
    assert_eq!(scene.sent, []);
    assert!(
        matches!(&scene.app.dialog, Some(Dialog::Prompt(p)) if p.error.is_some()),
        "erreur affichée"
    );

    scene.app.on_paste(" mais corrigé");
    scene.press(&[Key::Enter]);
    assert!(matches!(
        &scene.sent[..],
        [Command::ConnectNetwork { password, .. }] if password.expose() == "court mais corrigé"
    ));
    assert!(scene.app.dialog.is_none());
    scene.wait(4_000);
    assert_eq!(scene.phase(JOINED), Phase::Active);
}

#[test]
fn mot_de_passe_refuse_puis_corrige() {
    let mut scene = Scene::new(View::Wifi);
    scene.find("voisin");
    scene.press(&[Key::Enter]);
    scene.app.on_paste(WRONG_PASSWORD);
    scene.press(&[Key::Enter]);
    scene.wait(2_000);
    assert!(scene.draw().contains("refusés"));
    scene.app.on_paste("correct horse");
    scene.press(&[Key::Enter]);
    scene.wait(4_000);
    assert_eq!(scene.phase(JOINED), Phase::Active);
}

#[test]
fn abandon_apres_refus() {
    let mut scene = Scene::new(View::Wifi);
    scene.find("voisin");
    scene.press(&[Key::Enter]);
    scene.app.on_paste(WRONG_PASSWORD);
    scene.press(&[Key::Enter]);
    scene.wait(2_000);
    scene.press(&[Key::Esc]);
    assert!(matches!(
        scene.sent.last(),
        Some(Command::AnswerSecrets { values: None, .. })
    ));
    assert!(!scene.has_profile(JOINED));
}

#[test]
fn suppression_confirmee() {
    let mut scene = Scene::new(View::Connections);
    scene.find("partage mobile");
    scene.press(&[Key::Char('d'), Key::Esc]);
    assert!(scene.sent.is_empty(), "Échap ne supprime rien");
    scene.press(&[Key::Char('d'), Key::Enter]);
    assert!(!scene.has_profile("Partage mobile"));
}

#[test]
fn enregistrement_refuse_garde_la_saisie() {
    let mut scene = Scene::new(View::Connections);
    scene.find("bureau filaire");
    scene.press(&[Key::Char('e')]);
    scene.app.on_paste(" 2");
    // La réponse du système est simulée ici : la démonstration accepte tout.
    let commands = scene.app.on_key(Key::Ctrl('s'));
    assert!(matches!(&commands[..], [Command::SaveProfile(draft)] if draft.name.ends_with(" 2")));
    assert!(scene.app.dialog.is_none());
    scene
        .app
        .on_event(Event::SaveFailed("droits insuffisants".into()));
    let Some(Dialog::Editor(editor)) = &scene.app.dialog else {
        panic!("l'éditeur doit se rouvrir");
    };
    assert!(editor.draft.name.ends_with(" 2"));
    assert_eq!(
        scene.app.notice.as_ref().map(|n| n.level),
        Some(Level::Error)
    );
}

#[test]
fn echap_protege_les_modifications() {
    let mut scene = Scene::new(View::Connections);
    scene.find("bureau filaire");
    scene.press(&[Key::Char('e')]);
    scene.app.on_paste(" 2");
    scene.press(&[Key::Esc]);
    assert!(scene.app.dialog.is_some(), "premier Échap : avertissement");
    scene.press(&[Key::Esc]);
    assert!(scene.app.dialog.is_none(), "second Échap : abandon");
}

#[test]
fn demande_de_secret_sans_ecraser_une_saisie() {
    let mut scene = Scene::new(View::Wifi);
    scene.press(&[Key::Char('H')]);
    let request = |id| {
        Event::SecretsRequested(SecretRequest {
            id,
            connection: "VPN".into(),
            fields: vec![SecretField {
                key: "password".into(),
                label: "Mot de passe".into(),
                masked: true,
            }],
            retry: false,
            message: None,
        })
    };
    scene.app.on_event(request(1));
    scene.app.on_event(request(2));
    assert!(scene.draw().contains("Nom de la machine"));
    // La première demande est retirée avant d'avoir été vue ; la seconde s'affiche.
    scene.app.on_event(Event::SecretsCancelled(1));
    scene.press(&[Key::Esc]);
    scene.app.on_paste("secret");
    let commands = scene.app.on_key(Key::Enter);
    assert_eq!(
        commands,
        [Command::AnswerSecrets {
            request: 2,
            values: Some(vec![("password".into(), Secret::new("secret"))]),
        }]
    );
}

#[test]
fn mot_de_passe_masque_a_l_ecran() {
    let mut scene = Scene::new(View::Wifi);
    scene.find("voisin");
    scene.press(&[Key::Enter]);
    scene.app.on_paste("correct horse");
    assert!(!scene.draw().contains("correct horse"));
    scene.press(&[Key::Ctrl('r')]);
    assert!(scene.draw().contains("correct horse"));
}

#[test]
fn souris() {
    let mut scene = Scene::new(View::Wifi);
    scene.click(Target::View(View::Connections));
    assert_eq!(scene.app.view, View::Connections);
    scene.click(Target::Row(2));
    assert_eq!(scene.app.selected_index(), 2);
    assert!(scene.sent.is_empty(), "un clic simple sélectionne");
    scene.click(Target::Row(2));
    assert_eq!(scene.sent.len(), 1, "un double clic active");
    scene.click(Target::Action(Action::Help));
    assert!(matches!(scene.app.dialog, Some(Dialog::Help { .. })));
}

#[test]
fn selection_suivie_quand_la_liste_change() {
    let mut scene = Scene::new(View::Wifi);
    scene.find("voisin");
    scene.press(&[Key::Esc]);
    let before = scene.app.selected_index();
    scene.press(&[Key::Char('r')]);
    scene.wait(3_000);
    assert!(scene.draw().contains("Quai 9"), "nouveau réseau trouvé");
    let after = scene.app.selected_index();
    assert_ne!(before, after, "la ligne s'est déplacée");
    assert!(matches!(
        scene.app.selected(),
        Some(hdg_nm::app::Row::Network(n)) if n.ssid.to_string() == JOINED
    ));
}

#[test]
fn panne_puis_reprise() {
    let mut scene = Scene::new(View::Wifi);
    scene.press(&[Key::Char('H')]);
    scene.app.on_event(Event::Unavailable("arrêté".into()));
    assert!(scene.app.dialog.is_none());
    assert!(scene.draw().contains("arrêté"));
    // Aucune action ne part sans état connu.
    for key in ['r', 'w', 'n', 'e', 'd', 'p', 'a', 'H'] {
        assert_eq!(scene.app.on_key(Key::Char(key)), []);
    }
    assert!(scene.app.dialog.is_none());
}

/// La première synchronisation de l'heure, à la connexion, peut faire reculer l'horloge.
#[test]
fn horloge_reculee() {
    let mut scene = Scene::new(View::Wifi);
    scene.press(&[Key::Char('r')]);
    assert!(scene.app.scanning);
    scene.app.notify(Notice::info("message"));
    let earlier = scene.now - 86_400_000;
    let counters = |total| Event::Counters(vec![("wlan0".into(), total, total)]);
    scene.app.on_event(counters(1_000));
    for (elapsed, total) in [(0, 2_000), (1_000, 5_000)] {
        scene.app.on_tick(earlier + elapsed);
        scene.app.on_event(counters(total));
    }
    let traffic = scene.app.traffic("wlan0").expect("débit mesuré");
    assert_eq!(traffic.received.back(), Some(&3_000));
    scene.app.on_tick(earlier + 11_000);
    assert!(scene.app.notice.is_none() && !scene.app.scanning);
}

#[test]
fn aucun_reveil_au_repos() {
    let mut scene = Scene::new(View::Wifi);
    scene.wait(20_000);
    assert_eq!(scene.app.next_tick(), None);
}

/// Suite pseudo-aléatoire reproductible (xorshift).
struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % limit
    }

    fn pick<T: Copy>(&mut self, choices: &[T]) -> T {
        let index = self.below(choices.len() as u64);
        choices[usize::try_from(index).expect("indice petit")]
    }
}

/// Des milliers d'entrées quelconques, à des tailles quelconques, sans jamais paniquer.
#[test]
fn entrees_aleatoires() {
    const KEYS: &[Key] = &[
        Key::Enter,
        Key::Enter,
        Key::Esc,
        Key::Tab,
        Key::BackTab,
        Key::Backspace,
        Key::Delete,
        Key::Up,
        Key::Down,
        Key::Left,
        Key::Right,
        Key::Home,
        Key::End,
        Key::PageUp,
        Key::PageDown,
        Key::Ctrl('r'),
        Key::Ctrl('s'),
        Key::Ctrl('u'),
        Key::Ctrl('w'),
    ];
    const LETTERS: &[char] = &[
        'a', 'd', 'e', 'g', 'G', 'h', 'H', 'j', 'k', 'l', 'n', 'o', 'p', 'r', 'w', '/', '?', '1',
        '2', '3', ' ', '\u{301}', '語', '🦀',
    ];
    for seed in 1..=4 {
        let mut random = Random(seed * 0x9E37_79B9);
        let mut scene = Scene::new(View::Wifi);
        for _ in 0..1_000 {
            match random.below(12) {
                0 => {
                    let mut side = |limit| u16::try_from(random.below(limit)).expect("petite");
                    scene.size = (side(140) + 1, side(45) + 1);
                }
                1 => {
                    let column = u16::try_from(random.below(140)).expect("petite");
                    let row = u16::try_from(random.below(45)).expect("petite");
                    let commands = scene.app.on_mouse(Mouse::Click { column, row });
                    scene.run(commands);
                }
                2 => scene.app.on_paste("192.0.2.1/24 é\u{1b}[31m"),
                3..=6 => {
                    let letter = random.pick(LETTERS);
                    scene.press(&[Key::Char(letter)]);
                }
                _ => {
                    let key = random.pick(KEYS);
                    scene.press(&[key]);
                }
            }
        }
    }
}

#[test]
fn rendu() {
    let mut scene = Scene::new(View::Wifi);
    scene.size = (80, 24);
    insta::assert_snapshot!("wifi_80x24", scene.draw());
    scene.press(&[Key::Char('?')]);
    insta::assert_snapshot!("aide_80x24", scene.draw());
    scene.press(&[Key::Esc, Key::Char('2')]);
    insta::assert_snapshot!("connexions_80x24", scene.draw());
    scene.press(&[Key::Char('e')]);
    insta::assert_snapshot!("editeur_80x24", scene.draw());
    scene.press(&[Key::Esc, Key::Char('3')]);
    scene.size = (40, 10);
    insta::assert_snapshot!("appareils_40x10", scene.draw());
}
