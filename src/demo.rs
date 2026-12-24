//! `NetworkManager` simulé : mêmes commandes et mêmes événements, sans rien toucher au
//! système. Sert à `--demo`, aux tests de rendu et à la documentation interactive.
//!
//! Toutes les données sont fictives (adresses de documentation, noms inventés).

use crate::{
    draft::{Draft, SecurityMode},
    message::{Command, Event, Notice, SecretField, SecretRequest},
    model::{
        Connectivity, Device, Id, IpInfo, Kind, Network, Phase, Profile, Secret, Security,
        Snapshot, Ssid,
    },
};

/// Mot de passe refusé par la démonstration, pour montrer la nouvelle demande.
pub const WRONG_PASSWORD: &str = "mauvais-mot-de-passe";

const WLAN: &str = "/demo/device/wlan0";

#[derive(Clone, Debug)]
enum Step {
    Phase(Id, Phase),
    Reveal,
    Secrets(Id),
    Counters,
}

#[derive(Debug)]
pub struct Demo {
    state: Snapshot,
    /// Étapes à venir : (échéance en ms, étape), triées à la lecture.
    steps: Vec<(u64, Step)>,
    events: Vec<Event>,
    waiting: Option<(u64, Id)>,
    next_id: u64,
    received: u64,
    sent: u64,
    seed: u64,
}

fn network(name: &str, strength: u8, frequency: u32, security: Security) -> Network {
    Network {
        ssid: Ssid(name.into()),
        device: Some(Id::new(WLAN)),
        interface: "wlan0".into(),
        access_point: Some(Id::new(&format!("/demo/ap/{name}"))),
        bssid: format!("02:00:00:00:{:02X}:{strength:02X}", name.len()),
        access_points: 1,
        strength,
        frequency,
        max_bitrate: if frequency > 5_000 {
            1_201_000
        } else {
            286_800
        },
        security,
        ..Network::default()
    }
}

fn profile(name: &str, kind: Kind, timestamp: u64) -> Profile {
    Profile {
        id: Some(Id::new(&format!("/demo/profile/{name}"))),
        uuid: format!("00000000-0000-4000-8000-{timestamp:012}"),
        name: name.into(),
        kind,
        ssid: (kind == Kind::Wifi).then(|| Ssid(name.into())),
        autoconnect: kind != Kind::WireGuard,
        timestamp,
        ..Profile::default()
    }
}

impl Demo {
    /// `now` est en millisecondes Unix.
    pub fn new(now: u64) -> Self {
        let day = 86_400;
        let today = now / 1000;
        let state = Snapshot {
            version: "démonstration".into(),
            hostname: "archlinux".into(),
            networking: true,
            wifi_enabled: true,
            wifi_hardware: true,
            connectivity: Connectivity::Full,
            last_scan: 0,
            networks: vec![
                Network {
                    access_points: 3,
                    ..network("Atelier", 88, 5_180, Security::PskSae)
                },
                network("Maison des associations", 71, 5_500, Security::Sae),
                network("Bibliothèque", 64, 2_437, Security::Open),
                network("eduroam", 58, 5_300, Security::Enterprise),
                network("Café du Port", 47, 2_412, Security::Psk),
                network("Voisin du dessus", 33, 2_462, Security::Psk),
                network("Imprimante-2F", 18, 2_437, Security::Wep),
            ],
            profiles: vec![
                profile("Atelier", Kind::Wifi, today - 60),
                profile("Café du Port", Kind::Wifi, today - 3 * day),
                profile("Partage mobile", Kind::Wifi, today - 21 * day),
                Profile {
                    interface: "enp3s0".into(),
                    ..profile("Bureau filaire", Kind::Ethernet, today - day)
                },
                Profile {
                    interface: "wg-bureau".into(),
                    ..profile("wg-bureau", Kind::WireGuard, today - 5 * day)
                },
            ],
            devices: vec![
                Device {
                    id: Some(Id::new(WLAN)),
                    interface: "wlan0".into(),
                    kind: Kind::Wifi,
                    managed: true,
                    available: true,
                    mac: "02:00:00:00:00:01".into(),
                    driver: "iwlwifi".into(),
                    mtu: 1_500,
                    ..Device::default()
                },
                Device {
                    id: Some(Id::new("/demo/device/enp3s0")),
                    interface: "enp3s0".into(),
                    kind: Kind::Ethernet,
                    managed: true,
                    mac: "02:00:00:00:00:02".into(),
                    driver: "r8169".into(),
                    mtu: 1_500,
                    ..Device::default()
                },
            ],
        };
        let mut demo = Self {
            state,
            steps: vec![(now + 1000, Step::Counters)],
            events: Vec::new(),
            waiting: None,
            next_id: 0,
            received: 0,
            sent: 0,
            seed: 7,
        };
        demo.set_phase(&Id::new("/demo/profile/Atelier"), Phase::Active);
        demo.publish();
        demo
    }

    /// Échéance de la prochaine étape, en millisecondes Unix.
    pub fn next_due(&self) -> Option<u64> {
        if self.events.is_empty() {
            self.steps.iter().map(|(due, _)| *due).min()
        } else {
            Some(0)
        }
    }

    /// Joue les étapes échues et renvoie les événements produits.
    pub fn poll(&mut self, now: u64) -> Vec<Event> {
        self.steps.sort_by_key(|(due, _)| *due);
        while self.steps.first().is_some_and(|(due, _)| *due <= now) {
            let (_, step) = self.steps.remove(0);
            match step {
                Step::Phase(id, phase) => {
                    self.set_phase(&id, phase);
                    self.publish();
                }
                Step::Reveal => {
                    self.state.last_scan += 1;
                    if !self.state.networks.iter().any(|n| n.ssid.0 == b"Quai 9") {
                        self.state
                            .networks
                            .push(network("Quai 9", 52, 5_955, Security::Sae));
                    }
                    self.publish();
                }
                Step::Secrets(profile) => self.ask(&profile),
                Step::Counters => {
                    self.count();
                    self.steps.push((now + 1000, Step::Counters));
                }
            }
        }
        std::mem::take(&mut self.events)
    }

    pub fn send(&mut self, command: Command, now: u64) {
        match command {
            Command::Scan => self.steps.push((now + 1_400, Step::Reveal)),
            Command::ActivateProfile { profile, .. } => self.connect(&profile, now),
            Command::ConnectNetwork { network, password } => {
                let name = network.ssid.to_string();
                let created = profile(&name, Kind::Wifi, now / 1000);
                let Some(id) = created.id.clone() else { return };
                self.state.profiles.push(created);
                if password.expose() == WRONG_PASSWORD {
                    self.set_phase(&id, Phase::Authenticating);
                    self.publish();
                    self.steps.push((now + 1_200, Step::Secrets(id)));
                } else {
                    self.connect(&id, now);
                }
            }
            Command::Deactivate(active) => {
                // L'identifiant d'activation est celui du profil dans la démonstration.
                self.cancel(&active);
                self.set_phase(&active, Phase::Deactivating);
                self.publish();
                self.steps
                    .push((now + 400, Step::Phase(active, Phase::Idle)));
            }
            Command::SetWifi(enabled) => {
                self.state.wifi_enabled = enabled;
                if enabled {
                    let fresh = Self::new(now);
                    self.state.networks = fresh.state.networks;
                    self.connect(&Id::new("/demo/profile/Atelier"), now);
                } else {
                    let ids: Vec<_> = self
                        .state
                        .profiles
                        .iter()
                        .filter(|p| p.kind == Kind::Wifi)
                        .filter_map(|p| p.id.clone())
                        .collect();
                    for id in ids {
                        self.cancel(&id);
                        self.set_phase(&id, Phase::Idle);
                    }
                    self.state.networks.clear();
                }
                self.publish();
            }
            Command::LoadProfile(id) => {
                if let Some(profile) = self.state.profile(&id) {
                    let draft = Draft {
                        id: Some(id),
                        name: profile.name.clone(),
                        interface: profile.interface.clone(),
                        autoconnect: profile.autoconnect,
                        ssid: profile
                            .ssid
                            .as_ref()
                            .map_or_else(String::new, ToString::to_string),
                        security: if profile.kind == Kind::Wifi {
                            SecurityMode::Psk
                        } else {
                            SecurityMode::Open
                        },
                        ..Draft::new(profile.kind)
                    };
                    self.events.push(Event::ProfileLoaded(Box::new(draft)));
                }
            }
            Command::SaveProfile(draft) => self.save(*draft, now),
            Command::DeleteProfile(id) => {
                self.cancel(&id);
                self.set_phase(&id, Phase::Idle);
                self.state.profiles.retain(|p| p.id.as_ref() != Some(&id));
                self.publish();
                self.events
                    .push(Event::Notice(Notice::success("Profil supprimé.")));
            }
            Command::SetAutoconnect(id, enabled) => {
                if let Some(profile) = self.profile_mut(&id) {
                    profile.autoconnect = enabled;
                }
                self.publish();
            }
            Command::ShareProfile(id) => {
                if let Some(ssid) = self.state.profile(&id).and_then(|p| p.ssid.clone()) {
                    self.events.push(Event::Share {
                        ssid,
                        hidden: false,
                        password: Secret::new("demonstration"),
                    });
                }
            }
            Command::SetHostname(name) => {
                self.events.push(Event::Notice(Notice::success(format!(
                    "La machine s'appelle maintenant « {name} »."
                ))));
                self.state.hostname = name;
                self.publish();
            }
            Command::ImportWireGuard(_) => self.events.push(Event::Notice(Notice::info(
                "L'import de fichier n'est pas disponible dans la démonstration.",
            ))),
            Command::AnswerSecrets { request, values } => {
                if let Some((_, profile)) = self.waiting.take_if(|(id, _)| *id == request) {
                    let refused = values.as_ref().is_some_and(|values| {
                        values.iter().any(|(_, v)| v.expose() == WRONG_PASSWORD)
                    });
                    if refused {
                        self.steps.push((now + 1_200, Step::Secrets(profile)));
                    } else if values.is_some() {
                        self.connect(&profile, now);
                    } else {
                        self.set_phase(&profile, Phase::Idle);
                        self.state
                            .profiles
                            .retain(|p| p.id.as_ref() != Some(&profile));
                        self.publish();
                    }
                }
            }
        }
    }

    fn save(&mut self, draft: Draft, now: u64) {
        let name = draft.name.clone();
        let id = if let Some(id) = draft.id {
            if let Some(profile) = self.profile_mut(&id) {
                profile.name.clone_from(&draft.name);
                profile.interface = draft.interface;
                profile.autoconnect = draft.autoconnect;
            }
            id
        } else {
            let mut created = profile(&draft.name, draft.kind, 0);
            self.next_id += 1;
            let id = Id::new(&format!("/demo/profile/{}/{}", draft.name, self.next_id));
            created.id = Some(id.clone());
            created.interface = draft.interface;
            created.autoconnect = draft.autoconnect;
            if draft.kind == Kind::Wifi {
                created.ssid = Some(Ssid(draft.ssid.into_bytes()));
                self.connect(&id, now);
            }
            self.state.profiles.push(created);
            id
        };
        let active = self
            .state
            .profile(&id)
            .is_some_and(|p| p.phase == Phase::Active);
        self.publish();
        self.events.push(Event::ProfileSaved {
            profile: id,
            name,
            active,
        });
    }

    fn ask(&mut self, profile: &Id) {
        let Some(name) = self.state.profile(profile).map(|p| p.name.clone()) else {
            return;
        };
        self.next_id += 1;
        self.waiting = Some((self.next_id, profile.clone()));
        self.events.push(Event::SecretsRequested(SecretRequest {
            id: self.next_id,
            connection: name,
            fields: vec![SecretField {
                key: "psk".into(),
                label: "Mot de passe".into(),
                masked: true,
            }],
            retry: true,
            message: None,
        }));
    }

    fn profile_mut(&mut self, id: &Id) -> Option<&mut Profile> {
        self.state
            .profiles
            .iter_mut()
            .find(|p| p.id.as_ref() == Some(id))
    }

    fn cancel(&mut self, id: &Id) {
        self.steps
            .retain(|(_, step)| !matches!(step, Step::Phase(other, _) if other == id));
    }

    fn connect(&mut self, id: &Id, now: u64) {
        self.cancel(id);
        for (delay, phase) in [
            (0, Phase::Preparing),
            (300, Phase::Configuring),
            (900, Phase::Authenticating),
            (1_600, Phase::Addressing),
            (2_300, Phase::Checking),
            (2_600, Phase::Active),
        ] {
            self.steps
                .push((now + delay, Step::Phase(id.clone(), phase)));
        }
    }

    /// Applique une phase au profil, et à l'appareil et au réseau qui en dépendent.
    fn set_phase(&mut self, id: &Id, phase: Phase) {
        let Some(profile) = self.profile_mut(id) else {
            return;
        };
        let (kind, name) = (profile.kind, profile.name.clone());
        let device_kind = match kind {
            Kind::Wifi | Kind::Ethernet => kind,
            // Un tunnel n'a pas d'appareil physique.
            _ => {
                let active = (phase != Phase::Idle).then(|| id.clone());
                profile.phase = phase;
                profile.active = active;
                return;
            }
        };
        // Une seule connexion à la fois par appareil.
        for other in &mut self.state.profiles {
            let is_target = other.id.as_ref() == Some(id);
            if is_target && phase != Phase::Idle {
                other.phase = phase;
                other.active = Some(id.clone());
            } else if is_target || other.kind == kind {
                other.phase = Phase::Idle;
                other.active = None;
            }
        }
        if let Some(device) = self
            .state
            .devices
            .iter_mut()
            .find(|d| d.kind == device_kind)
        {
            let on = phase == Phase::Active;
            device.phase = phase;
            device.primary = on;
            device.active = (phase != Phase::Idle).then(|| id.clone());
            device.connection = if phase == Phase::Idle {
                String::new()
            } else {
                name
            };
            device.bitrate = if on { 866_700 } else { 0 };
            (device.ip4, device.ip6) = if on {
                (
                    IpInfo {
                        addresses: vec!["192.0.2.24/24".into()],
                        gateway: "192.0.2.1".into(),
                        dns: vec!["192.0.2.1".into()],
                    },
                    IpInfo {
                        addresses: vec!["2001:db8::24/64".into()],
                        gateway: "fe80::1".into(),
                        dns: Vec::new(),
                    },
                )
            } else {
                Default::default()
            };
        }
        self.state.connectivity = if self.state.devices.iter().any(|d| d.primary) {
            Connectivity::Full
        } else {
            Connectivity::None
        };
    }

    fn publish(&mut self) {
        let profiles = &self.state.profiles;
        for network in &mut self.state.networks {
            let known = profiles
                .iter()
                .find(|p| p.ssid.as_ref() == Some(&network.ssid));
            network.profile = known.and_then(|p| p.id.clone());
            network.active = known.and_then(|p| p.active.clone());
            network.phase = known.map_or(Phase::Idle, |p| p.phase);
        }
        for profile in &mut self.state.profiles {
            profile.devices = match (profile.phase, profile.kind) {
                (Phase::Idle, _) => Vec::new(),
                (_, Kind::Wifi) => vec!["wlan0".into()],
                _ => vec![profile.interface.clone()],
            };
        }
        let mut snapshot = self.state.clone();
        snapshot.sort();
        self.events.push(Event::Snapshot(Box::new(snapshot)));
    }

    /// Trafic pseudo-aléatoire, reproductible.
    fn count(&mut self) {
        let mut random = |max: u64| {
            self.seed = self
                .seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.seed >> 33) % max
        };
        let (received, sent) = (random(2_400_000), random(300_000));
        let Some(device) = self.state.devices.iter().find(|d| d.primary) else {
            return;
        };
        self.received += received;
        self.sent += sent;
        self.events.push(Event::Counters(vec![(
            device.interface.clone(),
            self.received,
            self.sent,
        )]));
    }
}
