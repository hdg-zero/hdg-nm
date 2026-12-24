//! Client de test : pilote le vrai client `NetworkManager` et observe ses événements.

// Chaque fichier de tests n'utilise qu'une partie de ces fonctions.
#![allow(dead_code, unreachable_pub)]

use std::{
    process::Command as Process,
    time::{Duration, Instant},
};

use hdg_nm::{
    draft::Draft,
    message::{Command, Event, Level, SecretRequest},
    model::{Id, Network, Phase, Profile, Snapshot},
    nm::{self, Bus},
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

pub const TIMEOUT: Duration = Duration::from_secs(40);

pub struct Client {
    commands: UnboundedSender<Command>,
    events: UnboundedReceiver<Event>,
    pub snapshot: Snapshot,
    /// Événements reçus autres que l'état, du plus ancien au plus récent.
    pub log: Vec<Event>,
}

impl Client {
    pub async fn connect() -> Self {
        let (commands, inbox) = unbounded_channel();
        let (outbox, events) = unbounded_channel();
        tokio::spawn(nm::run(Bus::System, inbox, outbox));
        let mut client = Self {
            commands,
            events,
            snapshot: Snapshot::default(),
            log: Vec::new(),
        };
        client
            .until("premier état", |c| !c.snapshot.version.is_empty())
            .await;
        client
    }

    pub fn send(&self, command: Command) {
        self.commands.send(command).expect("client actif");
    }

    /// Traite les événements jusqu'à ce que la condition soit remplie.
    pub async fn until(&mut self, what: &str, condition: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + TIMEOUT;
        while !condition(self) {
            let left = deadline.saturating_duration_since(Instant::now());
            let event = tokio::time::timeout(left, self.events.recv())
                .await
                .unwrap_or_else(|_| {
                    panic!(
                        "délai dépassé : {what}\n{:#?}\n{:#?}",
                        self.log, self.snapshot.profiles
                    )
                })
                .expect("client actif");
            match event {
                Event::Snapshot(snapshot) => self.snapshot = *snapshot,
                Event::Counters(_) => {}
                other => self.log.push(other),
            }
        }
    }

    pub fn profile(&self, name: &str) -> Option<&Profile> {
        self.snapshot.profiles.iter().find(|p| p.name == name)
    }

    pub fn network(&self, name: &str) -> Option<&Network> {
        self.snapshot
            .networks
            .iter()
            .find(|n| n.ssid.0 == name.as_bytes())
    }

    pub fn id(&self, name: &str) -> Id {
        self.profile(name)
            .and_then(|p| p.id.clone())
            .unwrap_or_else(|| panic!("profil {name} absent"))
    }

    pub fn phase(&self, name: &str) -> Phase {
        self.profile(name).map_or(Phase::Idle, |p| p.phase)
    }

    pub fn activate(&self, name: &str) {
        self.send(Command::ActivateProfile {
            profile: self.id(name),
            device: None,
            access_point: None,
        });
    }

    pub fn errors(&self) -> Vec<&str> {
        self.log
            .iter()
            .filter_map(|event| match event {
                Event::Notice(notice) if notice.level == Level::Error => Some(&*notice.text),
                Event::SaveFailed(reason) => Some(reason),
                _ => None,
            })
            .collect()
    }

    pub fn request(&self) -> Option<&SecretRequest> {
        self.log.iter().rev().find_map(|event| match event {
            Event::SecretsRequested(request) => Some(request),
            _ => None,
        })
    }

    pub async fn load(&mut self, name: &str) -> Draft {
        self.log.clear();
        self.send(Command::LoadProfile(self.id(name)));
        let loaded = |c: &Self| {
            c.log.iter().find_map(|event| match event {
                Event::ProfileLoaded(draft) => Some((**draft).clone()),
                _ => None,
            })
        };
        self.until("chargement du profil", |c| loaded(c).is_some())
            .await;
        loaded(self).expect("profil chargé")
    }

    pub async fn save(&mut self, draft: Draft) {
        self.log.clear();
        self.send(Command::SaveProfile(Box::new(draft)));
        self.until("enregistrement", |c| {
            assert_eq!(c.errors(), Vec::<&str>::new());
            c.log
                .iter()
                .any(|event| matches!(event, Event::ProfileSaved { .. }))
        })
        .await;
    }

    pub async fn delete(&mut self, name: &str) {
        self.send(Command::DeleteProfile(self.id(name)));
        self.until("suppression", |c| c.profile(name).is_none())
            .await;
    }
}

pub fn nmcli(arguments: &[&str]) -> String {
    let output = Process::new("nmcli")
        .args(arguments)
        .output()
        .expect("nmcli installé");
    assert!(
        output.status.success(),
        "nmcli {arguments:?} : {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}
