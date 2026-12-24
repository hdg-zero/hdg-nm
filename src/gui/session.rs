//! État de la fenêtre : applique ses demandes à [`App`] et le décrit en retour.
//!
//! La fenêtre ne prend aucune décision. Les règles (mot de passe à demander, profil à
//! activer, saisie à conserver) sont celles du mode texte.

use std::fmt::Write as _;

use super::protocol::{
    self, Create, Detail, EditorField, EditorSection, Group, Item, Place, ProfileActions,
    PromptField, Request, Section, Series, State, Status, Wifi,
};
use crate::{
    app::{
        App, Row, RowKey, Traffic, View,
        dialog::{Dialog, Editor, Prompt, Purpose},
        facts::{self, Topic},
        keymap::Action,
    },
    draft::{Field, Input},
    format::{ago, rate},
    input::TextInput,
    message::{Command, Event, Level},
    model::{Connectivity, Id, Kind, Phase, Profile, Security, Snapshot, Ssid},
};

#[derive(Debug, Default)]
pub struct Session {
    app: App,
    opened: Option<RowKey>,
}

impl Session {
    /// `now` est en millisecondes Unix, comme pour [`Self::on_tick`].
    pub fn new(now: u64) -> Self {
        Self {
            app: App::new(now, View::Wifi),
            opened: None,
        }
    }

    pub fn on_tick(&mut self, now: u64) {
        self.app.on_tick(now);
    }

    /// Délai au bout duquel l'état change sans nouvel événement.
    pub fn deadline(&self) -> Option<std::time::Duration> {
        self.app.deadline()
    }

    pub fn on_event(&mut self, event: Event) {
        self.app.on_event(event);
        self.follow();
    }

    /// Exécute une demande et renvoie les commandes à transmettre au système.
    pub fn on_request(&mut self, request: Request) -> Vec<Command> {
        // Une demande partie de la liste ne doit pas écraser une saisie en cours.
        let busy = self.app.dialog.is_some();
        let before = self.app.notice.clone();
        let commands = match request {
            Request::Open { id } => {
                self.opened = id.as_deref().and_then(decode);
                self.follow();
                return Vec::new();
            }
            Request::Dismiss => {
                self.app.notice = None;
                return Vec::new();
            }
            Request::SetText { field, value } => self.edit(&field, |draft, field| {
                draft.set_text(field, &value);
            }),
            Request::Choose { field, index } => self.edit(&field, |draft, field| {
                draft.choose(field, index);
            }),
            Request::Toggle { field } => self.edit(&field, |draft, field| {
                if field.input() == Input::Toggle {
                    draft.cycle(field, true);
                }
            }),
            Request::Accept { values } => {
                if let Some(Dialog::Prompt(prompt)) = &mut self.app.dialog {
                    for (field, value) in prompt.fields.iter_mut().zip(values) {
                        field.input = TextInput::new(value);
                    }
                }
                self.app.conclude(true)
            }
            Request::Cancel => self.app.conclude(false),
            _ if busy => Vec::new(),
            Request::Activate { id } => self.act(&id, Action::Activate),
            Request::ToggleAutoconnect { id } => self.act(&id, Action::ToggleAutoconnect),
            Request::Share { id } => self.act(&id, Action::Share),
            Request::Edit { id } => self.act(&id, Action::Edit),
            Request::Forget { id } => {
                // La fenêtre a déjà demandé confirmation.
                self.act(&id, Action::Delete);
                if matches!(self.app.dialog, Some(Dialog::Confirm(_))) {
                    self.app.conclude(true)
                } else {
                    Vec::new()
                }
            }
            Request::Scan => self.app.run(Action::Scan),
            Request::ToggleWifi => self.app.run(Action::ToggleWifi),
            Request::Hostname => self.app.run(Action::Hostname),
            Request::Create { kind } if self.app.snapshot.is_some() => {
                self.app.dialog = Some(Editor::create(match kind {
                    Create::Ethernet => Kind::Ethernet,
                    Create::Wifi => Kind::Wifi,
                    Create::Vlan => Kind::Vlan,
                }));
                Vec::new()
            }
            Request::Import { path } if self.app.snapshot.is_some() => {
                vec![Command::ImportWireGuard(path)]
            }
            Request::Create { .. } | Request::Import { .. } => Vec::new(),
        };
        // « Connexion à… » répète ce que la ligne montre déjà.
        if self.app.notice != before
            && matches!(&self.app.notice, Some(notice) if notice.level == Level::Info)
        {
            self.app.notice = None;
        }
        commands
    }

    fn act(&mut self, id: &str, action: Action) -> Vec<Command> {
        match decode(id) {
            Some(key) if self.app.point(&key) => self.app.run(action),
            // La ligne a disparu entre l'affichage et le clic.
            _ => Vec::new(),
        }
    }

    fn edit(
        &mut self,
        key: &str,
        change: impl FnOnce(&mut crate::draft::Draft, Field),
    ) -> Vec<Command> {
        if let Some(Dialog::Editor(editor)) = &mut self.app.dialog
            && let Some(field) = editor.draft.fields().into_iter().find(|f| name(*f) == key)
        {
            editor.edit(|draft| change(draft, field));
        }
        Vec::new()
    }

    /// Garde ouverte la page d'un réseau enregistré qui sort de portée, et l'inverse.
    fn follow(&mut self) {
        let Some(snapshot) = &self.app.snapshot else {
            self.opened = None;
            return;
        };
        let Some(key) = &self.opened else { return };
        if row(snapshot, key).is_some() {
            return;
        }
        self.opened = match key {
            RowKey::Network(ssid, _) => snapshot
                .networks
                .iter()
                .find(|n| n.ssid == *ssid)
                .map(|n| Row::Network(n).key())
                .or_else(|| {
                    let profile = snapshot
                        .profiles
                        .iter()
                        .find(|p| p.ssid.as_ref() == Some(ssid))?;
                    Some(Row::Profile(profile).key())
                }),
            _ => None,
        };
    }

    // --- Description -------------------------------------------------------------------

    pub fn state(&self) -> State {
        let app = &self.app;
        let mut state = State {
            ready: app.snapshot.is_some() || app.unavailable.is_some(),
            unavailable: app.unavailable.clone(),
            program: env!("CARGO_PKG_VERSION"),
            scanning: app.scanning,
            dialog: app.dialog.as_ref().and_then(dialog),
            notice: app.notice.as_ref().map(|notice| protocol::Notice {
                id: app.notice_until(),
                level: match notice.level {
                    Level::Info => "info",
                    Level::Success => "success",
                    Level::Error => "error",
                },
                text: notice.text.clone(),
            }),
            ..State::default()
        };
        if let Some(snapshot) = &app.snapshot {
            state.summary = summary(snapshot);
            state.hostname.clone_from(&snapshot.hostname);
            state.version.clone_from(&snapshot.version);
            state.wifi = Wifi {
                present: snapshot.has_wifi(),
                enabled: snapshot.wifi_enabled,
                hardware: snapshot.wifi_hardware,
            };
            state.groups = self.groups(snapshot);
            state.devices = snapshot
                .devices
                .iter()
                .map(|device| self.item(Row::Device(device)))
                .collect();
            state.opened = self
                .opened
                .as_ref()
                .and_then(|key| row(snapshot, key))
                .map(|row| self.detail(snapshot, row));
        }
        state
    }

    fn groups(&self, snapshot: &Snapshot) -> Vec<Group> {
        let near = |profile: &Profile| {
            snapshot
                .networks
                .iter()
                .any(|n| profile.ssid.as_ref() == Some(&n.ssid))
        };
        let mut groups = [
            (Place::Wifi, "Connecté", false),
            (Place::Wifi, "Réseaux connus", false),
            (Place::Wifi, "À proximité", false),
            (Place::Wifi, "Hors de portée", true),
            (Place::Wired, "Connecté", false),
            (Place::Wired, "Profils", false),
            // Créées par d'autres programmes (conteneurs, machines virtuelles).
            (Place::Wired, "Interfaces virtuelles", true),
            (Place::Vpn, "Connecté", false),
            (Place::Vpn, "Tunnels", false),
        ]
        .map(|(place, title, folded)| Group {
            place,
            title,
            folded,
            items: Vec::new(),
        });
        let mut put = |place: Place, title: &str, item: Item| {
            let group = groups
                .iter_mut()
                .find(|group| group.place == place && group.title == title);
            debug_assert!(group.is_some(), "groupe inconnu : {title}");
            if let Some(group) = group {
                group.items.push(item);
            }
        };
        for network in &snapshot.networks {
            let title = match (network.phase, &network.profile) {
                (Phase::Idle, None) => "À proximité",
                (Phase::Idle, Some(_)) => "Réseaux connus",
                _ => "Connecté",
            };
            put(Place::Wifi, title, self.item(Row::Network(network)));
        }
        for profile in &snapshot.profiles {
            // Le réseau à portée représente déjà son profil.
            if snapshot.networks.iter().any(|n| n.profile == profile.id) {
                continue;
            }
            let place = match profile.kind {
                Kind::Wifi => Place::Wifi,
                Kind::WireGuard | Kind::Vpn => Place::Vpn,
                _ => Place::Wired,
            };
            let title = match (profile.kind, place) {
                (Kind::Bridge | Kind::Tun | Kind::Other, _) => "Interfaces virtuelles",
                _ if profile.phase != Phase::Idle => "Connecté",
                (_, Place::Wifi) if near(profile) => "Réseaux connus",
                (_, Place::Wifi) => "Hors de portée",
                (_, Place::Wired) => "Profils",
                (_, Place::Vpn) => "Tunnels",
            };
            put(place, title, self.item(Row::Profile(profile)));
        }
        groups
            .into_iter()
            .filter(|group| !group.items.is_empty())
            .collect()
    }

    fn item(&self, row: Row<'_>) -> Item {
        let (kind, name, phase) = match row {
            Row::Network(n) => (Kind::Wifi, n.ssid.to_string(), n.phase),
            Row::Profile(p) => (p.kind, p.name.clone(), p.phase),
            Row::Device(d) => (d.kind, d.interface.clone(), d.phase),
        };
        let access = self.restriction(row, phase);
        let (strength, bars) = match row {
            Row::Network(n) => (Some(n.strength), Some(n.bars())),
            _ => (None, None),
        };
        Item {
            id: encode(&row.key()),
            kind: slug(kind),
            name,
            caption: caption(row),
            detail: self.description(row),
            limited: access.is_some(),
            state: match phase {
                Phase::Idle => String::new(),
                Phase::Active => access.unwrap_or(phase.label()).to_owned(),
                _ => format!("{}…", phase.label()),
            },
            strength,
            bars,
            locked: matches!(row, Row::Network(n) if n.profile.is_none()
                && (n.security.needs_password() || n.security == Security::Enterprise)),
            status: match phase {
                Phase::Idle => Status::Idle,
                Phase::Active => Status::Active,
                _ => Status::Busy,
            },
            action: self.action(row, phase),
            metrics: self.metrics(row, phase),
        }
    }

    /// Accès incomplet à Internet, si la ligne porte la route par défaut.
    fn restriction(&self, row: Row<'_>, phase: Phase) -> Option<&'static str> {
        let snapshot = self.app.snapshot.as_ref()?;
        let active = match row {
            Row::Network(n) => &n.active,
            Row::Profile(p) => &p.active,
            Row::Device(d) => &d.active,
        };
        let device = snapshot.primary()?;
        if phase != Phase::Active || active.is_none() || device.active != *active {
            return None;
        }
        match snapshot.connectivity {
            Connectivity::Portal => Some("Portail captif à valider"),
            Connectivity::Limited | Connectivity::None => Some("Sans Internet"),
            Connectivity::Full | Connectivity::Unknown => None,
        }
    }

    fn metrics(&self, row: Row<'_>, phase: Phase) -> Vec<(&'static str, String)> {
        let facts = match row {
            Row::Device(device) => facts::device_facts(device),
            _ if phase != Phase::Active => return Vec::new(),
            Row::Network(network) => facts::network_facts(&self.app, network).0,
            Row::Profile(profile) => facts::profile_facts(&self.app, profile).0,
        };
        facts
            .into_iter()
            .filter(|(_, label, value)| {
                ["IPv4", "Passerelle", "DNS", "Débit", "Lien", "MAC"].contains(label)
                    && !value.is_empty()
            })
            .map(|(_, label, value)| (label, value))
            .collect()
    }

    fn action(&self, row: Row<'_>, phase: Phase) -> Option<&'static str> {
        if phase == Phase::Deactivating {
            return None;
        }
        if phase.is_up() {
            let active = match row {
                Row::Network(n) => &n.active,
                Row::Profile(p) => &p.active,
                Row::Device(d) => &d.active,
            };
            let label = if phase == Phase::Active {
                "Déconnecter"
            } else {
                "Annuler"
            };
            return active.as_ref().map(|_| label);
        }
        match row {
            Row::Network(n) if n.profile.is_none() => match n.security {
                Security::Wep => None,
                Security::Enterprise => Some("Configurer"),
                _ => Some("Connecter"),
            },
            Row::Device(d) if !d.available || self.app.best_profile(d).is_none() => None,
            Row::Profile(p) if p.kind == Kind::Ethernet => {
                let snapshot = self.app.snapshot.as_ref()?;
                can_use_wire(snapshot, p).then_some("Connecter")
            }
            _ => Some("Connecter"),
        }
    }

    fn description(&self, row: Row<'_>) -> String {
        match row {
            Row::Network(n) if n.security == Security::Wep => "WEP, non pris en charge".into(),
            Row::Network(n) => n.security.label().into(),
            Row::Profile(p) if p.kind == Kind::Wifi && p.phase == Phase::Idle => {
                match ago(self.app.now, p.timestamp) {
                    never if p.timestamp == 0 => format!("{never} utilisé"),
                    when => format!("Utilisé {}", when.to_lowercase()),
                }
            }
            Row::Profile(p) => {
                let snapshot = self.app.snapshot.as_ref();
                let unplugged = p.kind == Kind::Ethernet
                    && p.phase == Phase::Idle
                    && snapshot.is_some_and(|s| !can_use_wire(s, p));
                let label = p.kind.label();
                join(&[label, if unplugged { "Câble débranché" } else { "" }])
            }
            Row::Device(d) if d.phase == Phase::Idle => join(&[d.kind.label(), d.state()]),
            Row::Device(d) => join(&[d.kind.label(), &d.connection]),
        }
    }

    fn detail(&self, snapshot: &Snapshot, row: Row<'_>) -> Detail {
        let app = &self.app;
        let (mut facts, device) = match row {
            Row::Network(network) => facts::network_facts(app, network),
            Row::Profile(profile) => facts::profile_facts(app, profile),
            Row::Device(device) => (
                facts::device_facts(device),
                Some(device).filter(|d| d.phase == Phase::Active),
            ),
        };
        // La page d'une connexion active montre aussi la carte qui la porte.
        if let (Some(device), false) = (device, matches!(row, Row::Device(_))) {
            let hardware = facts::device_facts(device)
                .into_iter()
                .filter(|(topic, label, _)| *topic == Topic::Hardware && *label != "Lien");
            facts.extend(hardware);
        }
        let profile = match row {
            Row::Network(n) => n.profile.as_ref().and_then(|id| snapshot.profile(id)),
            Row::Profile(p) => Some(p),
            Row::Device(_) => None,
        };
        let sections = [
            (Topic::Address, "Adresses"),
            (Topic::Radio, "Signal"),
            (Topic::Profile, "Profil"),
            (Topic::Hardware, "Carte"),
        ]
        .into_iter()
        .map(|(topic, title)| Section {
            title,
            rows: facts
                .iter()
                .filter(|(other, _, value)| *other == topic && !value.is_empty())
                .map(|(_, label, value)| (*label, value.clone()))
                .collect(),
        })
        .filter(|section| !section.rows.is_empty())
        .collect();
        let mut item = self.item(row);
        if let (true, Some((_, _, state))) = (
            item.state.is_empty(),
            facts.iter().find(|(topic, ..)| *topic == Topic::State),
        ) {
            item.state.clone_from(state);
        }
        Detail {
            item,
            profile: profile.map(|p| ProfileActions {
                autoconnect: p.autoconnect,
                shareable: p.kind == Kind::Wifi,
            }),
            sections,
            traffic: device
                .and_then(|device| app.traffic(&device.interface))
                .map(traffic),
        }
    }
}

fn row<'a>(snapshot: &'a Snapshot, key: &RowKey) -> Option<Row<'a>> {
    match key {
        RowKey::Network(..) => snapshot
            .networks
            .iter()
            .map(Row::Network)
            .find(|r| r.key() == *key),
        RowKey::Profile(id) => snapshot
            .profiles
            .iter()
            .find(|p| p.id == *id)
            .map(Row::Profile),
        RowKey::Device(id) => snapshot
            .devices
            .iter()
            .find(|d| d.id == *id)
            .map(Row::Device),
    }
}

fn can_use_wire(snapshot: &Snapshot, profile: &Profile) -> bool {
    snapshot.devices.iter().any(|d| {
        d.kind == Kind::Ethernet
            && d.available
            && (profile.interface.is_empty() || profile.interface == d.interface)
    })
}

fn summary(snapshot: &Snapshot) -> String {
    let busy = snapshot
        .profiles
        .iter()
        .find(|p| p.phase.is_transient() && p.phase.is_up());
    if let Some(profile) = busy {
        return format!("Connexion à {}…", profile.name);
    }
    match snapshot.primary() {
        Some(device) => {
            let name = if device.connection.is_empty() {
                &device.interface
            } else {
                &device.connection
            };
            let access = match snapshot.connectivity {
                Connectivity::Unknown => "",
                connectivity => connectivity.label(),
            };
            join(&[name, access])
        }
        None if snapshot.devices.iter().any(|d| d.phase == Phase::Active) => {
            "Connecté, sans accès à Internet".into()
        }
        None => "Déconnecté".into(),
    }
}

/// Repère technique d'une ligne. Une interface qui porte le nom du profil n'apprend rien.
fn caption(row: Row<'_>) -> String {
    match row {
        Row::Network(n) => {
            let channel = n
                .channel()
                .map_or_else(String::new, |channel| format!("canal {channel}"));
            join(&[n.band(), &channel])
        }
        Row::Profile(p) => {
            let interface = if p.devices.is_empty() {
                p.interface.clone()
            } else {
                p.devices.join(", ")
            };
            if interface == p.name {
                String::new()
            } else {
                interface
            }
        }
        Row::Device(d) => d.driver.clone(),
    }
}

/// Assemble les parties présentes.
fn join(parts: &[&str]) -> String {
    let parts: Vec<_> = parts.iter().copied().filter(|p| !p.is_empty()).collect();
    parts.join(" · ")
}

fn traffic(traffic: &Traffic) -> protocol::Traffic {
    let series = |values: &std::collections::VecDeque<u64>| Series {
        label: rate(values.back().copied().unwrap_or(0)),
        values: values.iter().copied().collect(),
    };
    protocol::Traffic {
        received: series(&traffic.received),
        sent: series(&traffic.sent),
    }
}

fn dialog(dialog: &Dialog) -> Option<protocol::Dialog> {
    Some(match dialog {
        // Propres au mode texte.
        Dialog::Help { .. } | Dialog::Menu(_) => return None,
        Dialog::Confirm(confirm) => protocol::Dialog::Confirm {
            title: confirm.title.clone(),
            text: confirm.text.clone(),
            accept: confirm.accept,
            danger: confirm.danger,
        },
        Dialog::Prompt(prompt) => prompt_view(prompt),
        Dialog::Editor(editor) => editor_view(editor),
        Dialog::Share(share) => protocol::Dialog::Share {
            title: share.ssid.to_string(),
            password: share.password.expose().to_owned(),
            rows: (0..share.matrix.width)
                .map(|y| {
                    (0..share.matrix.width)
                        .map(|x| if share.matrix.is_dark(x, y) { '1' } else { '0' })
                        .collect()
                })
                .collect(),
        },
    })
}

fn prompt_view(prompt: &Prompt) -> protocol::Dialog {
    protocol::Dialog::Prompt {
        id: match &prompt.purpose {
            Purpose::Join(network) => format!("join/{}", network.ssid),
            Purpose::Hostname => "hostname".into(),
            Purpose::ImportWireGuard => "import".into(),
            Purpose::Secrets(request) => format!("secrets/{request}"),
        },
        title: prompt.title.clone(),
        text: prompt.text.clone(),
        accept: prompt.accept,
        fields: prompt
            .fields
            .iter()
            .map(|field| PromptField {
                label: field.label.clone(),
                masked: field.masked,
                value: field.input.text().to_owned(),
            })
            .collect(),
        error: prompt.error.clone(),
    }
}

fn editor_view(editor: &Editor) -> protocol::Dialog {
    let draft = &editor.draft;
    let kind = draft.kind.label();
    let field = |field: Field| EditorField {
        key: name(field),
        label: field.label(),
        hint: field.hint(),
        input: match field.input() {
            Input::Text => "text",
            Input::Secret => "secret",
            Input::Choice => "choice",
            Input::Toggle => "toggle",
        },
        value: draft.value(field),
        options: draft.options(field),
        error: editor
            .error
            .as_ref()
            .filter(|(faulty, _)| *faulty == field)
            .map(|(_, reason)| reason.clone()),
    };
    protocol::Dialog::Editor {
        title: if draft.id.is_some() {
            draft.name.clone()
        } else {
            format!("Nouveau profil {kind}")
        },
        modified: editor.is_modified(),
        leaving: editor.leaving,
        sections: draft
            .sections()
            .into_iter()
            .map(|(title, fields)| EditorSection {
                title,
                fields: fields.into_iter().map(field).collect(),
            })
            .collect(),
    }
}

/// Nom stable d'un champ, par exemple `Ip(V4, Dns)`.
fn name(field: Field) -> String {
    format!("{field:?}")
}

fn slug(kind: Kind) -> &'static str {
    match kind {
        Kind::Wifi => "wifi",
        Kind::Ethernet => "ethernet",
        Kind::WireGuard | Kind::Vpn => "vpn",
        Kind::Vlan => "vlan",
        Kind::Bridge | Kind::Bond => "bridge",
        Kind::Modem => "modem",
        Kind::Bluetooth => "bluetooth",
        Kind::Tun | Kind::Other => "other",
    }
}

// --- Identifiants ----------------------------------------------------------------------

/// Un SSID n'est pas forcément du texte : il voyage en hexadécimal.
fn encode(key: &RowKey) -> String {
    let path = |id: &Option<Id>| id.as_ref().map_or("", Id::as_str).to_owned();
    match key {
        RowKey::Network(ssid, interface) => {
            let mut id = format!("network:{interface}:");
            for byte in &ssid.0 {
                let _ = write!(id, "{byte:02x}");
            }
            id
        }
        RowKey::Profile(id) => format!("profile:{}", path(id)),
        RowKey::Device(id) => format!("device:{}", path(id)),
    }
}

fn decode(id: &str) -> Option<RowKey> {
    let (kind, rest) = id.split_once(':')?;
    match kind {
        "network" => {
            // Un nom d'interface ne contient pas « : ».
            let (interface, hex) = rest.split_once(':')?;
            let digits: Option<Vec<u8>> = hex
                .chars()
                .map(|c| c.to_digit(16).and_then(|digit| u8::try_from(digit).ok()))
                .collect();
            let bytes = digits?
                .chunks(2)
                .map(|pair| pair[0] << 4 | pair.get(1).unwrap_or(&0))
                .collect();
            Some(RowKey::Network(Ssid(bytes), interface.to_owned()))
        }
        "profile" => Some(RowKey::Profile(Some(Id::new(rest)))),
        "device" => Some(RowKey::Device(Some(Id::new(rest)))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Device, Network};

    #[test]
    fn identifiants_reversibles() {
        for key in [
            RowKey::Network(Ssid(vec![0xff, 0x00, b':']), "wlan0".into()),
            RowKey::Network(Ssid::default(), "wlan0".into()),
            RowKey::Profile(Some(Id::new("/org/freedesktop/NetworkManager/Settings/1"))),
            RowKey::Device(Some(Id::new("/org/freedesktop/NetworkManager/Devices/2"))),
        ] {
            assert_eq!(decode(&encode(&key)), Some(key));
        }
        for invalid in [
            "",
            "network",
            "network:wlan0",
            "network:wlan0:xy",
            "autre:/a",
        ] {
            assert_eq!(decode(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn cable_debranche_signale() {
        let mut snapshot = Snapshot::default();
        let profile = Profile {
            kind: Kind::Ethernet,
            interface: "enp3s0".into(),
            ..Profile::default()
        };
        assert!(!can_use_wire(&snapshot, &profile));
        snapshot.devices.push(Device {
            interface: "enp3s0".into(),
            kind: Kind::Ethernet,
            available: true,
            ..Device::default()
        });
        assert!(can_use_wire(&snapshot, &profile));
    }

    #[test]
    fn reseau_sans_action_si_wep() {
        let session = Session::new(0);
        let network = Network {
            security: Security::Wep,
            ..Network::default()
        };
        assert_eq!(session.item(Row::Network(&network)).action, None);
    }
}
