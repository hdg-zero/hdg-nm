//! État de l'interface et transitions. Aucune entrée-sortie : chaque transition renvoie les
//! commandes à exécuter.

pub mod dialog;
pub(crate) mod facts;
pub mod keymap;

use std::{
    collections::{HashMap, VecDeque},
    time::Duration,
};

use ratatui::layout::{Position, Rect};

use crate::{
    draft::{Draft, SecurityMode},
    input::{Key, Mouse, TextInput},
    message::{Command, Event, Level, Notice, SecretRequest},
    model::{Device, Id, Kind, Network, Phase, Profile, Secret, Security, Snapshot, Ssid},
};
use dialog::{Confirm, Dialog, Editor, Menu, Outcome, Prompt, Purpose, Share};
use keymap::Action;

/// Nombre de mesures de débit conservées, une par seconde.
pub const HISTORY: usize = 60;
const DOUBLE_CLICK_MS: u64 = 400;
const PAGE: isize = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum View {
    #[default]
    Wifi,
    Connections,
    Devices,
}

impl View {
    pub const ALL: [Self; 3] = [Self::Wifi, Self::Connections, Self::Devices];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wifi => "Wi-Fi",
            Self::Connections => "Connexions",
            Self::Devices => "Appareils",
        }
    }

    fn shift(self, delta: usize) -> Self {
        Self::ALL[(self as usize + delta) % Self::ALL.len()]
    }
}

/// Identité d'une ligne : la sélection suit l'élément quand la liste est réordonnée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowKey {
    Network(Ssid, String),
    Profile(Option<Id>),
    Device(Option<Id>),
}

#[derive(Clone, Debug, Default)]
struct Cursor {
    key: Option<RowKey>,
    /// Dernière position connue, reprise si l'élément a disparu.
    index: usize,
}

/// Ligne sélectionnée.
#[derive(Clone, Copy, Debug)]
pub enum Row<'a> {
    Network(&'a Network),
    Profile(&'a Profile),
    Device(&'a Device),
}

/// Zone cliquable, déclarée par le rendu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    View(View),
    Row(usize),
    Action(Action),
    /// Champ ou entrée d'un dialogue.
    Item(usize),
    Accept,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub area: Rect,
    pub target: Target,
}

/// Ce que le rendu apprend à l'état : zones cliquables et défilement possible.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    pub hits: Vec<Hit>,
    /// Décalage maximal de l'aide à cette taille de fenêtre.
    pub scroll_max: u16,
}

/// Débit d'une interface, en octets par seconde.
#[derive(Clone, Debug, Default)]
pub struct Traffic {
    last: Option<(u64, u64, u64)>,
    pub received: VecDeque<u64>,
    pub sent: VecDeque<u64>,
}

impl Traffic {
    fn record(&mut self, now: u64, received: u64, sent: u64) {
        if let Some((then, old_received, old_sent)) = self.last {
            if now == then {
                return;
            }
            // Un compteur remis à zéro (interface recréée) ou une horloge reculée ne doit pas
            // produire de pic.
            let rate = |new: u64, old: u64| {
                let volume = new.saturating_sub(old).saturating_mul(1000);
                now.checked_sub(then).map_or(0, |elapsed| volume / elapsed)
            };
            for (series, value) in [
                (&mut self.received, rate(received, old_received)),
                (&mut self.sent, rate(sent, old_sent)),
            ] {
                if series.len() == HISTORY {
                    series.pop_front();
                }
                series.push_back(value);
            }
        }
        self.last = Some((now, received, sent));
    }
}

#[derive(Debug, Default)]
pub struct App {
    pub snapshot: Option<Snapshot>,
    /// Raison pour laquelle `NetworkManager` est injoignable.
    pub unavailable: Option<String>,
    pub view: View,
    pub filter: TextInput,
    pub filtering: bool,
    pub dialog: Option<Dialog>,
    pub notice: Option<Notice>,
    pub scanning: bool,
    pub quit: bool,
    /// Horloge en millisecondes Unix, fournie par l'appelant.
    pub now: u64,
    cursors: [Cursor; 3],
    traffic: HashMap<String, Traffic>,
    pending_secrets: VecDeque<SecretRequest>,
    /// Éditeur dont l'enregistrement est en cours, gardé en cas de refus.
    saving: Option<Box<Editor>>,
    notice_until: u64,
    scan_until: u64,
    drawn: Drawn,
    last_click: Option<(u64, usize)>,
}

impl App {
    pub fn new(now: u64, view: View) -> Self {
        Self {
            view,
            now,
            ..Self::default()
        }
    }

    // --- Lecture -----------------------------------------------------------------------

    /// Lignes de la vue courante, après filtrage.
    pub fn rows(&self) -> Vec<Row<'_>> {
        let Some(snapshot) = &self.snapshot else {
            return Vec::new();
        };
        let needle = self.filter.text().trim().to_lowercase();
        let keep = |texts: &[&str]| {
            needle.is_empty()
                || texts
                    .iter()
                    .any(|text| text.to_lowercase().contains(&needle))
        };
        match self.view {
            View::Wifi => snapshot
                .networks
                .iter()
                .filter(|n| keep(&[&n.ssid.to_string(), n.security.label(), n.band()]))
                .map(Row::Network)
                .collect(),
            View::Connections => snapshot
                .profiles
                .iter()
                .filter(|p| keep(&[&p.name, p.kind.label(), &p.interface]))
                .map(Row::Profile)
                .collect(),
            View::Devices => snapshot
                .devices
                .iter()
                .filter(|d| keep(&[&d.interface, d.kind.label(), &d.connection]))
                .map(Row::Device)
                .collect(),
        }
    }

    pub fn selected_index(&self) -> usize {
        let cursor = &self.cursors[self.view as usize];
        let rows = self.rows();
        cursor
            .key
            .as_ref()
            .and_then(|key| rows.iter().position(|row| row.key() == *key))
            .unwrap_or(cursor.index)
            .min(rows.len().saturating_sub(1))
    }

    pub fn selected(&self) -> Option<Row<'_>> {
        self.rows().into_iter().nth(self.selected_index())
    }

    pub fn traffic(&self, interface: &str) -> Option<&Traffic> {
        self.traffic.get(interface)
    }

    /// Vrai si une ligne de la liste est en transition.
    fn is_busy(&self) -> bool {
        self.scanning
            || self.snapshot.as_ref().is_some_and(|s| {
                s.devices.iter().any(|d| d.phase.is_transient())
                    || s.profiles.iter().any(|p| p.phase.is_transient())
            })
    }

    /// Délai avant le prochain rafraîchissement utile ; `None` au repos, pour ne pas
    /// réveiller le processeur.
    pub fn next_tick(&self) -> Option<Duration> {
        if self.is_busy() {
            Some(Duration::from_millis(120))
        } else if self.notice.is_some() {
            Some(Duration::from_millis(
                self.notice_until.saturating_sub(self.now).clamp(50, 1000),
            ))
        } else {
            None
        }
    }

    /// Délai avant l'expiration du message affiché ou de la recherche en cours.
    pub fn deadline(&self) -> Option<Duration> {
        let notice = self.notice.as_ref().map(|_| self.notice_until);
        let scan = self.scanning.then_some(self.scan_until);
        let next = notice.into_iter().chain(scan).min()?;
        Some(Duration::from_millis(next.saturating_sub(self.now)))
    }

    fn selected_profile(&self) -> Option<&Profile> {
        let snapshot = self.snapshot.as_ref()?;
        match self.selected()? {
            Row::Network(n) => snapshot.profile(n.profile.as_ref()?),
            Row::Profile(p) => Some(p),
            Row::Device(d) => snapshot
                .profiles
                .iter()
                .find(|p| p.active.is_some() && p.active == d.active),
        }
    }

    // --- Horloge et événements ---------------------------------------------------------

    pub fn on_tick(&mut self, now: u64) {
        // L'horloge recule parfois quand la machine se synchronise, justement en rejoignant un
        // réseau : les échéances reculent avec elle.
        let back = self.now.saturating_sub(now);
        self.notice_until = self.notice_until.saturating_sub(back);
        self.scan_until = self.scan_until.saturating_sub(back);
        self.now = now;
        if self.notice.is_some() && now >= self.notice_until {
            self.notice = None;
        }
        if self.scanning && now >= self.scan_until {
            self.scanning = false;
        }
    }

    pub fn notify(&mut self, notice: Notice) {
        let duration = if notice.level == Level::Error {
            12_000
        } else {
            5_000
        };
        self.notice_until = self.now + duration;
        self.notice = Some(notice);
    }

    pub fn on_event(&mut self, event: Event) {
        match event {
            Event::Snapshot(snapshot) => self.on_snapshot(*snapshot),
            Event::Unavailable(reason) => {
                self.unavailable = Some(reason);
                self.snapshot = None;
                self.traffic.clear();
                self.pending_secrets.clear();
                self.scanning = false;
                // Un dialogue ouvert désigne des objets qui n'existent plus.
                if !matches!(self.dialog, Some(Dialog::Help { .. })) {
                    self.dialog = None;
                }
            }
            Event::Notice(notice) => self.notify(notice),
            Event::ProfileLoaded(draft) => self.open(Dialog::Editor(Box::new(Editor::new(*draft)))),
            Event::ProfileSaved {
                profile,
                name,
                active,
            } => {
                self.saving = None;
                if active && self.dialog.is_none() {
                    self.dialog = Some(Dialog::Confirm(Confirm {
                        title: name,
                        text: "Profil enregistré. Reconnecter maintenant pour appliquer les changements ?".into(),
                        accept: "Reconnecter",
                        danger: false,
                        command: Command::ActivateProfile {
                            profile,
                            device: None,
                            access_point: None,
                        },
                    }));
                } else {
                    self.notify(Notice::success(format!("Profil « {name} » enregistré.")));
                }
            }
            Event::SaveFailed(reason) => {
                self.notify(Notice::error(reason));
                if let Some(editor) = self.saving.take() {
                    self.open(Dialog::Editor(editor));
                }
            }
            Event::Share {
                ssid,
                hidden,
                password,
            } => match Share::new(ssid, password, hidden) {
                Some(share) => self.open(Dialog::Share(Box::new(share))),
                None => self.notify(Notice::error("Ce réseau ne tient pas dans un code QR.")),
            },
            Event::SecretsRequested(request) => {
                self.pending_secrets.push_back(request);
                if self.dialog.is_some() {
                    self.notify(Notice::info(
                        "Une connexion attend un mot de passe. Terminer la saisie en cours pour répondre.",
                    ));
                }
                self.next_secrets();
            }
            Event::SecretsCancelled(id) => {
                self.pending_secrets.retain(|request| request.id != id);
                if let Some(Dialog::Prompt(prompt)) = &self.dialog
                    && matches!(prompt.purpose, Purpose::Secrets(open) if open == id)
                {
                    self.dialog = None;
                    self.next_secrets();
                }
            }
            Event::Counters(counters) => {
                self.traffic
                    .retain(|name, _| counters.iter().any(|(other, ..)| other == name));
                for (interface, received, sent) in counters {
                    self.traffic
                        .entry(interface)
                        .or_default()
                        .record(self.now, received, sent);
                }
            }
        }
    }

    fn on_snapshot(&mut self, snapshot: Snapshot) {
        if let Some(previous) = &self.snapshot {
            let connected = snapshot.profiles.iter().find(|profile| {
                profile.phase == Phase::Active
                    && previous
                        .profiles
                        .iter()
                        .any(|old| old.id == profile.id && old.phase.is_transient())
            });
            let text = connected.map(|profile| format!("Connecté à « {} ».", profile.name));
            if previous.last_scan != snapshot.last_scan {
                self.scanning = false;
            }
            if let Some(text) = text {
                self.notify(Notice::success(text));
            }
        }
        self.unavailable = None;
        // La ligne que l'utilisateur a sous les yeux reste sélectionnée, même s'il n'a encore
        // rien touché : Entrée ne doit jamais viser une autre ligne que celle affichée.
        self.pin();
        self.snapshot = Some(snapshot);
    }

    /// Ouvre un dialogue sans interrompre une saisie en cours.
    fn open(&mut self, dialog: Dialog) {
        if self.dialog.is_none() {
            self.dialog = Some(dialog);
        }
    }

    fn next_secrets(&mut self) {
        if self.dialog.is_none()
            && let Some(request) = self.pending_secrets.pop_front()
        {
            self.dialog = Some(Dialog::Prompt(Prompt::secrets(request)));
        }
    }

    // --- Entrées -----------------------------------------------------------------------

    pub fn on_key(&mut self, key: Key) -> Vec<Command> {
        if key == Key::Ctrl('c') {
            self.quit = true;
            return Vec::new();
        }
        if self.dialog.is_some() {
            return self.on_dialog_key(key);
        }
        // Une erreur lue disparaît à la touche suivante.
        self.notice = None;
        if self.filtering {
            match key {
                Key::Esc => self.clear_filter(),
                Key::Enter => self.filtering = false,
                Key::Up | Key::Down | Key::PageUp | Key::PageDown => {
                    return keymap::lookup(key, self.view)
                        .map_or_else(Vec::new, |action| self.run(action));
                }
                _ => {
                    if self.filter.handle(key) {
                        self.pin_visible();
                    }
                }
            }
            return Vec::new();
        }
        if key == Key::Esc {
            self.clear_filter();
            return Vec::new();
        }
        keymap::lookup(key, self.view).map_or_else(Vec::new, |action| self.run(action))
    }

    pub fn on_paste(&mut self, text: &str) {
        match &mut self.dialog {
            Some(Dialog::Prompt(prompt)) => {
                if let Some(field) = prompt.fields.get_mut(prompt.focus) {
                    field.input.insert(text);
                    prompt.error = None;
                }
            }
            Some(Dialog::Editor(editor)) => editor.paste(text),
            None if self.filtering => {
                self.filter.insert(text);
                self.pin_visible();
            }
            _ => {}
        }
    }

    fn on_dialog_key(&mut self, key: Key) -> Vec<Command> {
        let outcome = match &mut self.dialog {
            Some(Dialog::Help { scroll }) => match key {
                Key::Down | Key::Char('j') => {
                    *scroll = (*scroll + 1).min(self.drawn.scroll_max);
                    Outcome::Stay
                }
                Key::Up | Key::Char('k') => {
                    *scroll = scroll.saturating_sub(1);
                    Outcome::Stay
                }
                Key::Esc | Key::Enter | Key::Char('?' | 'q') => Outcome::Close,
                _ => Outcome::Stay,
            },
            Some(Dialog::Confirm(confirm)) => confirm.handle(key),
            Some(Dialog::Menu(menu)) => menu.handle(key),
            Some(Dialog::Prompt(prompt)) => prompt.handle(key),
            Some(Dialog::Editor(editor)) => editor.handle(key),
            Some(Dialog::Share(share)) => match key {
                Key::Ctrl('r') | Key::Char('r') => {
                    share.reveal ^= true;
                    Outcome::Stay
                }
                Key::Esc | Key::Enter | Key::Char('q' | 'p') => Outcome::Close,
                _ => Outcome::Stay,
            },
            None => Outcome::Stay,
        };
        self.settle(outcome)
    }

    fn settle(&mut self, outcome: Outcome) -> Vec<Command> {
        let commands = match outcome {
            Outcome::Stay => return Vec::new(),
            Outcome::Open(dialog) => {
                self.dialog = Some(dialog);
                return Vec::new();
            }
            Outcome::Close => Vec::new(),
            Outcome::Run(command) => vec![command],
        };
        let closed = self.dialog.take();
        if let (Some(Dialog::Editor(editor)), [Command::SaveProfile(_)]) = (closed, &commands[..]) {
            self.saving = Some(editor);
        }
        self.next_secrets();
        commands
    }

    /// Enregistre le résultat du dernier rendu.
    pub fn set_drawn(&mut self, drawn: Drawn) {
        self.drawn = drawn;
    }

    pub fn on_mouse(&mut self, mouse: Mouse) -> Vec<Command> {
        match mouse {
            Mouse::ScrollUp => self.on_key(Key::Up),
            Mouse::ScrollDown => self.on_key(Key::Down),
            Mouse::Click { column, row } => {
                let position = Position::new(column, row);
                // Les zones dessinées en dernier sont au-dessus.
                let target = self
                    .drawn
                    .hits
                    .iter()
                    .rev()
                    .find(|hit| hit.area.contains(position))
                    .map(|hit| hit.target);
                target.map_or_else(Vec::new, |target| self.on_click(target))
            }
        }
    }

    fn on_click(&mut self, target: Target) -> Vec<Command> {
        if self.dialog.is_some() {
            return self.on_dialog_click(target);
        }
        match target {
            Target::View(view) => self.run(Action::Show(view)),
            Target::Action(action) => self.run(action),
            Target::Row(index) => {
                let double = self.last_click.is_some_and(|(then, row)| {
                    row == index && self.now.saturating_sub(then) < DOUBLE_CLICK_MS
                });
                self.select(index);
                self.last_click = (!double).then_some((self.now, index));
                if double {
                    self.run(Action::Activate)
                } else {
                    Vec::new()
                }
            }
            Target::Item(_) | Target::Accept | Target::Cancel => Vec::new(),
        }
    }

    fn on_dialog_click(&mut self, target: Target) -> Vec<Command> {
        if target == Target::Cancel {
            return self.on_dialog_key(Key::Esc);
        }
        let outcome = match (&mut self.dialog, target) {
            (Some(Dialog::Prompt(prompt)), Target::Item(index)) => {
                prompt.focus = index;
                Outcome::Stay
            }
            (Some(Dialog::Prompt(prompt)), Target::Accept) => prompt.submit(),
            (Some(Dialog::Editor(editor)), Target::Item(index)) => {
                editor.click(index);
                Outcome::Stay
            }
            (Some(Dialog::Editor(editor)), Target::Accept) => editor.submit(),
            (Some(Dialog::Menu(menu)), Target::Item(index)) => {
                menu.cursor = index;
                menu.handle(Key::Enter)
            }
            (Some(Dialog::Confirm(confirm)), Target::Accept) => confirm.handle(Key::Enter),
            _ => Outcome::Stay,
        };
        self.settle(outcome)
    }

    // --- Actions -----------------------------------------------------------------------

    fn select(&mut self, index: usize) {
        let rows = self.rows();
        let index = index.min(rows.len().saturating_sub(1));
        let key = rows.get(index).map(Row::key);
        self.cursors[self.view as usize] = Cursor { key, index };
    }

    /// Fixe la sélection sur la ligne actuellement affichée comme telle.
    fn pin(&mut self) {
        if !self.rows().is_empty() {
            self.select(self.selected_index());
        }
    }

    /// Après un changement de filtre, garde la sélection si elle est visible, sinon prend la
    /// première ligne.
    fn pin_visible(&mut self) {
        let key = self.cursors[self.view as usize].key.as_ref();
        let visible = key.is_some_and(|key| self.rows().iter().any(|row| row.key() == *key));
        if !visible && !self.rows().is_empty() {
            self.select(0);
        }
    }

    fn clear_filter(&mut self) {
        self.pin();
        self.filter = TextInput::default();
        self.filtering = false;
    }

    fn move_by(&mut self, delta: isize) {
        self.select(self.selected_index().saturating_add_signed(delta));
    }

    fn show(&mut self, view: View) {
        if self.view != view {
            self.clear_filter();
            self.view = view;
        }
    }

    pub(crate) fn run(&mut self, action: Action) -> Vec<Command> {
        match action {
            Action::Up => self.move_by(-1),
            Action::Down => self.move_by(1),
            Action::PageUp => self.move_by(-PAGE),
            Action::PageDown => self.move_by(PAGE),
            Action::First => self.select(0),
            Action::Last => self.select(usize::MAX),
            Action::Show(view) => self.show(view),
            Action::NextView => self.show(self.view.shift(1)),
            Action::PreviousView => self.show(self.view.shift(2)),
            Action::Filter => self.filtering = true,
            Action::Help => self.dialog = Some(Dialog::Help { scroll: 0 }),
            Action::Quit => self.quit = true,
            // Les actions suivantes n'ont de sens qu'avec un état connu.
            _ if self.snapshot.is_none() => {}
            Action::Activate => return self.activate(),
            Action::Scan => return self.scan(),
            Action::ToggleWifi => return self.toggle_wifi(),
            Action::New => {
                self.dialog = Some(Dialog::Menu(Menu {
                    cursor: usize::from(self.view == View::Wifi),
                }));
            }
            Action::Edit => match self.selected_profile().and_then(|p| p.id.clone()) {
                Some(id) => return vec![Command::LoadProfile(id)],
                None => self.notify(Notice::info("Aucun profil enregistré pour cette ligne.")),
            },
            Action::Delete => match self.selected_profile() {
                Some(profile) => {
                    if let Some(id) = profile.id.clone() {
                        self.dialog = Some(Dialog::Confirm(Confirm {
                            title: format!("Supprimer « {} » ?", profile.name),
                            text: "Le profil et ses mots de passe seront effacés.".into(),
                            accept: "Supprimer",
                            danger: true,
                            command: Command::DeleteProfile(id),
                        }));
                    }
                }
                None => self.notify(Notice::info("Aucun profil enregistré pour cette ligne.")),
            },
            Action::Share => match self.selected_profile() {
                Some(profile) if profile.kind == Kind::Wifi => {
                    return profile
                        .id
                        .clone()
                        .map(Command::ShareProfile)
                        .into_iter()
                        .collect();
                }
                _ => self.notify(Notice::info(
                    "Seul un réseau Wi-Fi enregistré peut être partagé.",
                )),
            },
            Action::ToggleAutoconnect => match self.selected_profile() {
                Some(profile) => {
                    let enable = !profile.autoconnect;
                    let text = format!(
                        "Connexion automatique {} pour « {} ».",
                        if enable { "activée" } else { "coupée" },
                        profile.name
                    );
                    if let Some(id) = profile.id.clone() {
                        self.notify(Notice::info(text));
                        return vec![Command::SetAutoconnect(id, enable)];
                    }
                }
                None => self.notify(Notice::info("Aucun profil enregistré pour cette ligne.")),
            },
            Action::Hostname => {
                let current = self.snapshot.as_ref().map_or("", |s| s.hostname.as_str());
                self.dialog = Some(Dialog::Prompt(Prompt::hostname(current)));
            }
        }
        Vec::new()
    }

    fn scan(&mut self) -> Vec<Command> {
        let Some(snapshot) = &self.snapshot else {
            return Vec::new();
        };
        if !snapshot.has_wifi() {
            self.notify(Notice::error("Aucune carte Wi-Fi détectée."));
        } else if !snapshot.wifi_enabled {
            self.notify(Notice::info(
                "Le Wi-Fi est éteint. Presser w pour l'allumer.",
            ));
        } else if !self.scanning {
            self.scanning = true;
            self.scan_until = self.now + 10_000;
            return vec![Command::Scan];
        }
        Vec::new()
    }

    fn toggle_wifi(&mut self) -> Vec<Command> {
        let Some(snapshot) = &self.snapshot else {
            return Vec::new();
        };
        if !snapshot.wifi_hardware {
            self.notify(Notice::error(
                "Le Wi-Fi est coupé par un interrupteur matériel (mode avion).",
            ));
            return Vec::new();
        }
        vec![Command::SetWifi(!snapshot.wifi_enabled)]
    }

    fn activate(&mut self) -> Vec<Command> {
        let Some(row) = self.selected() else {
            return Vec::new();
        };
        let (name, active, phase) = match row {
            Row::Network(n) => (n.ssid.to_string(), n.active.clone(), n.phase),
            Row::Profile(p) => (p.name.clone(), p.active.clone(), p.phase),
            Row::Device(d) => (d.interface.clone(), d.active.clone(), d.phase),
        };
        if let Some(active) = active.filter(|_| phase.is_up()) {
            self.notify(Notice::info(format!("Déconnexion de « {name} »…")));
            return vec![Command::Deactivate(active)];
        }
        let command = match row {
            Row::Network(network) => match (&network.profile, network.security) {
                (Some(profile), _) => Command::ActivateProfile {
                    profile: profile.clone(),
                    device: network.device.clone(),
                    access_point: network.access_point.clone(),
                },
                (None, Security::Wep) => {
                    self.notify(Notice::error(
                        "WEP est cassé et n'est plus pris en charge par ce client.",
                    ));
                    return Vec::new();
                }
                (None, Security::Enterprise) => {
                    let draft = Draft {
                        ssid: network.ssid.to_string(),
                        name: network.ssid.to_string(),
                        security: SecurityMode::Enterprise,
                        ..Draft::new(Kind::Wifi)
                    };
                    self.dialog = Some(Dialog::Editor(Box::new(Editor::new(draft))));
                    return Vec::new();
                }
                (None, security) if security.needs_password() => {
                    self.dialog = Some(Dialog::Prompt(Prompt::join(network.clone())));
                    return Vec::new();
                }
                (None, _) => Command::ConnectNetwork {
                    network: Box::new(network.clone()),
                    password: Secret::default(),
                },
            },
            Row::Profile(profile) => {
                let Some(id) = profile.id.clone() else {
                    return Vec::new();
                };
                Command::ActivateProfile {
                    profile: id,
                    device: None,
                    access_point: None,
                }
            }
            Row::Device(device) => {
                let best = self.best_profile(device).and_then(|p| p.id.clone());
                let Some(profile) = best else {
                    self.notify(Notice::info(
                        "Aucun profil pour cet appareil. En créer un depuis la vue Connexions.",
                    ));
                    return Vec::new();
                };
                Command::ActivateProfile {
                    profile,
                    device: device.id.clone(),
                    access_point: None,
                }
            }
        };
        self.notify(Notice::info(format!("Connexion à « {name} »…")));
        vec![command]
    }

    /// Profil utilisé le plus récemment parmi ceux qui conviennent à un appareil. En Wi-Fi,
    /// seuls les réseaux à portée sont retenus.
    pub(crate) fn best_profile(&self, device: &Device) -> Option<&Profile> {
        let snapshot = self.snapshot.as_ref()?;
        snapshot
            .profiles
            .iter()
            .filter(|p| p.kind == device.kind)
            .filter(|p| p.interface.is_empty() || p.interface == device.interface)
            .filter(|p| p.kind != Kind::Wifi || snapshot.networks.iter().any(|n| n.profile == p.id))
            .max_by_key(|p| p.timestamp)
    }
}

/// Pilotage par la fenêtre, qui désigne les lignes au lieu de déplacer une sélection.
#[cfg(feature = "system")]
impl App {
    /// Instant où le message affiché expire ; l'identifie aussi auprès de la fenêtre.
    pub(crate) fn notice_until(&self) -> u64 {
        self.notice_until
    }

    /// Sélectionne une ligne par son identité, dans la vue qui la contient. Renvoie faux si
    /// elle n'existe plus.
    pub(crate) fn point(&mut self, key: &RowKey) -> bool {
        self.show(match key {
            RowKey::Network(..) => View::Wifi,
            RowKey::Profile(_) => View::Connections,
            RowKey::Device(_) => View::Devices,
        });
        let index = self.rows().iter().position(|row| row.key() == *key);
        if let Some(index) = index {
            self.select(index);
        }
        index.is_some()
    }

    /// Valide ou abandonne le dialogue ouvert.
    pub(crate) fn conclude(&mut self, accept: bool) -> Vec<Command> {
        if accept {
            self.on_dialog_click(Target::Accept)
        } else {
            self.on_dialog_key(Key::Esc)
        }
    }
}

impl Row<'_> {
    pub(crate) fn key(&self) -> RowKey {
        match self {
            Row::Network(n) => RowKey::Network(n.ssid.clone(), n.interface.clone()),
            Row::Profile(p) => RowKey::Profile(p.id.clone()),
            Row::Device(d) => RowKey::Device(d.id.clone()),
        }
    }
}
