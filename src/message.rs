//! Messages échangés entre l'interface et le système.

use crate::{
    draft::Draft,
    model::{Id, Network, Secret, Snapshot, Ssid},
};

/// Demande de l'interface au système.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Lance une recherche de réseaux Wi-Fi.
    Scan,
    ActivateProfile {
        profile: Id,
        device: Option<Id>,
        access_point: Option<Id>,
    },
    /// Crée un profil pour un réseau visible, puis s'y connecte.
    ConnectNetwork {
        network: Box<Network>,
        password: Secret,
    },
    Deactivate(Id),
    SetWifi(bool),
    /// Charge un profil pour l'éditer.
    LoadProfile(Id),
    SaveProfile(Box<Draft>),
    DeleteProfile(Id),
    SetAutoconnect(Id, bool),
    /// Lit le mot de passe d'un profil Wi-Fi pour le partager.
    ShareProfile(Id),
    SetHostname(String),
    ImportWireGuard(String),
    /// Répond à [`Event::SecretsRequested`] ; `None` annule.
    AnswerSecrets {
        request: u64,
        values: Option<Vec<(String, Secret)>>,
    },
}

/// Information remontée par le système.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Snapshot(Box<Snapshot>),
    /// `NetworkManager` ne répond pas ; la reprise est automatique.
    Unavailable(String),
    Notice(Notice),
    ProfileLoaded(Box<Draft>),
    /// Profil enregistré ; `active` indique que ses changements attendent une réactivation.
    ProfileSaved {
        profile: Id,
        name: String,
        active: bool,
    },
    /// Enregistrement refusé : l'éditeur est rouvert avec la saisie intacte.
    SaveFailed(String),
    Share {
        ssid: Ssid,
        hidden: bool,
        password: Secret,
    },
    SecretsRequested(SecretRequest),
    /// La demande n'a plus lieu d'être (connexion abandonnée, délai dépassé).
    SecretsCancelled(u64),
    /// Compteurs d'octets cumulés par interface : (interface, reçus, émis).
    Counters(Vec<(String, u64, u64)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Success,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub level: Level,
    pub text: String,
}

impl Notice {
    pub fn info(text: impl Into<String>) -> Self {
        Self {
            level: Level::Info,
            text: text.into(),
        }
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self {
            level: Level::Success,
            text: text.into(),
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            level: Level::Error,
            text: text.into(),
        }
    }
}

/// Secrets que `NetworkManager` réclame pour poursuivre une connexion.
#[derive(Clone, Debug, PartialEq)]
pub struct SecretRequest {
    pub id: u64,
    pub connection: String,
    pub fields: Vec<SecretField>,
    /// Les secrets précédents ont été refusés.
    pub retry: bool,
    /// Consigne transmise par un greffon VPN.
    pub message: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretField {
    pub key: String,
    pub label: String,
    pub masked: bool,
}
