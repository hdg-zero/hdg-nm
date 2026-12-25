//! Types du domaine : ce que l'interface affiche, sans dépendance à D-Bus.

use std::{fmt, sync::Arc};

/// Identifiant opaque d'un objet `NetworkManager` (son chemin D-Bus).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(Arc<str>);

impl Id {
    pub fn new(path: &str) -> Self {
        Self(path.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// SSID brut : la norme autorise 0 à 32 octets quelconques, pas forcément de l'UTF-8.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ssid(pub Vec<u8>);

impl Ssid {
    /// Vrai pour un point d'accès qui masque son nom (vide ou rempli de zéros).
    pub fn is_hidden(&self) -> bool {
        self.0.iter().all(|byte| *byte == 0)
    }
}

impl fmt::Display for Ssid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Un SSID est choisi par un tiers : il ne doit ni injecter de séquence d'échappement
        // dans le terminal, ni imiter un autre nom.
        for c in String::from_utf8_lossy(&self.0).chars() {
            let c = if is_deceptive(c) { '\u{fffd}' } else { c };
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

/// Vrai pour un caractère qui fausserait l'affichage : contrôle, saut de ligne ou marque qui
/// inverse le sens de lecture.
pub(crate) fn is_deceptive(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
        )
}

/// Valeur sensible : jamais affichée par `Debug`.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.is_empty() {
            "Secret(vide)"
        } else {
            "Secret(***)"
        })
    }
}

/// Protection annoncée par un point d'accès.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Security {
    #[default]
    Open,
    /// Chiffrement opportuniste, sans mot de passe.
    Owe,
    Wep,
    /// WPA ou WPA2 personnel.
    Psk,
    /// Transition WPA2/WPA3 personnel.
    PskSae,
    /// WPA3 personnel.
    Sae,
    Enterprise,
}

impl Security {
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Ouvert",
            Self::Owe => "OWE",
            Self::Wep => "WEP",
            Self::Psk => "WPA2",
            Self::PskSae => "WPA2/3",
            Self::Sae => "WPA3",
            Self::Enterprise => "802.1X",
        }
    }

    pub fn needs_password(self) -> bool {
        matches!(self, Self::Psk | Self::PskSae | Self::Sae)
    }
}

/// Avancement d'une connexion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Phase {
    #[default]
    Idle,
    Preparing,
    Configuring,
    Authenticating,
    Addressing,
    Checking,
    Active,
    Deactivating,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Déconnecté",
            Self::Preparing => "Préparation",
            Self::Configuring => "Association",
            Self::Authenticating => "Identification",
            Self::Addressing => "Adresse IP",
            Self::Checking => "Vérification",
            Self::Active => "Connecté",
            Self::Deactivating => "Déconnexion",
        }
    }

    /// Vrai pendant une transition : l'interface l'anime.
    pub fn is_transient(self) -> bool {
        !matches!(self, Self::Idle | Self::Active)
    }

    pub fn is_up(self) -> bool {
        !matches!(self, Self::Idle | Self::Deactivating)
    }
}

/// Accès à Internet mesuré par `NetworkManager`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Connectivity {
    #[default]
    Unknown,
    None,
    Portal,
    Limited,
    Full,
}

impl Connectivity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Accès inconnu",
            Self::None => "Hors ligne",
            Self::Portal => "Portail captif",
            Self::Limited => "Accès limité",
            Self::Full => "Internet",
        }
    }
}

/// Famille d'un appareil ou d'un profil.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Wifi,
    Ethernet,
    WireGuard,
    Vpn,
    Vlan,
    Bridge,
    Bond,
    Modem,
    Bluetooth,
    Tun,
    #[default]
    Other,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wifi => "Wi-Fi",
            Self::Ethernet => "Ethernet",
            Self::WireGuard => "WireGuard",
            Self::Vpn => "VPN",
            Self::Vlan => "VLAN",
            Self::Bridge => "Pont",
            Self::Bond => "Agrégat",
            Self::Modem => "Mobile",
            Self::Bluetooth => "Bluetooth",
            Self::Tun => "Tunnel",
            Self::Other => "Autre",
        }
    }
}

/// Réseau Wi-Fi visible : tous les points d'accès de même SSID, vus par une carte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Network {
    pub ssid: Ssid,
    pub device: Option<Id>,
    pub interface: String,
    /// Point d'accès le plus puissant.
    pub access_point: Option<Id>,
    pub bssid: String,
    pub access_points: usize,
    /// Puissance du signal, de 0 à 100.
    pub strength: u8,
    /// Fréquence en MHz.
    pub frequency: u32,
    /// Débit maximal annoncé, en kbit/s.
    pub max_bitrate: u32,
    pub security: Security,
    /// Profil enregistré correspondant.
    pub profile: Option<Id>,
    pub active: Option<Id>,
    pub phase: Phase,
}

impl Network {
    pub fn band(&self) -> &'static str {
        match self.frequency {
            2_400..=2_500 => "2,4 GHz",
            4_900..=5_924 => "5 GHz",
            5_925..=7_125 => "6 GHz",
            _ => "",
        }
    }

    pub fn channel(&self) -> Option<u32> {
        match self.frequency {
            2_484 => Some(14),
            f @ 2_412..=2_472 => Some((f - 2_407) / 5),
            f @ 5_000..=5_924 => Some((f - 5_000) / 5),
            5_935 => Some(2),
            f @ 5_955..=7_115 => Some((f - 5_950) / 5),
            _ => None,
        }
    }

    /// Niveau de 0 à 4. Trier par niveau plutôt que par pourcentage évite que les lignes
    /// sautent à chaque variation du signal.
    pub fn bars(&self) -> u8 {
        match self.strength {
            0..=19 => 0,
            20..=39 => 1,
            40..=59 => 2,
            60..=79 => 3,
            _ => 4,
        }
    }
}

/// Profil de connexion enregistré.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub id: Option<Id>,
    pub uuid: String,
    pub name: String,
    pub kind: Kind,
    pub interface: String,
    pub ssid: Option<Ssid>,
    pub autoconnect: bool,
    /// Dernière activation réussie, en secondes Unix ; 0 si jamais utilisé.
    pub timestamp: u64,
    pub active: Option<Id>,
    pub phase: Phase,
    /// Interfaces sur lesquelles le profil est actif.
    pub devices: Vec<String>,
}

/// Configuration IP effective d'un appareil.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IpInfo {
    pub addresses: Vec<String>,
    pub gateway: String,
    pub dns: Vec<String>,
}

/// Carte ou interface réseau.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Device {
    pub id: Option<Id>,
    pub interface: String,
    pub kind: Kind,
    pub managed: bool,
    /// Faux si le câble est débranché ou la carte indisponible.
    pub available: bool,
    pub phase: Phase,
    pub mac: String,
    pub driver: String,
    pub mtu: u32,
    /// Débit du lien en kbit/s, 0 si inconnu.
    pub bitrate: u32,
    pub active: Option<Id>,
    /// Nom du profil actif.
    pub connection: String,
    pub ip4: IpInfo,
    pub ip6: IpInfo,
    /// Porte la route par défaut.
    pub primary: bool,
}

impl Device {
    /// État lisible, avec la raison d'une carte inutilisable.
    pub fn state(&self) -> &'static str {
        match (self.phase, self.managed, self.available, self.kind) {
            (Phase::Idle, false, ..) => "Non géré",
            (Phase::Idle, _, false, Kind::Ethernet) => "Câble débranché",
            (Phase::Idle, _, false, _) => "Indisponible",
            (phase, ..) => phase.label(),
        }
    }
}

/// Photographie complète et cohérente de l'état réseau.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub version: String,
    pub hostname: String,
    pub networking: bool,
    pub wifi_enabled: bool,
    /// Faux si un interrupteur matériel coupe la radio.
    pub wifi_hardware: bool,
    pub connectivity: Connectivity,
    /// Fin de la dernière recherche Wi-Fi, en ms depuis le démarrage.
    pub last_scan: i64,
    pub networks: Vec<Network>,
    pub profiles: Vec<Profile>,
    pub devices: Vec<Device>,
}

impl Snapshot {
    /// Ordre d'affichage stable : l'actif, puis les réseaux connus, puis le signal.
    pub fn sort(&mut self) {
        self.networks.sort_by_cached_key(|n| {
            (
                n.phase == Phase::Idle,
                n.profile.is_none(),
                u8::MAX - n.bars(),
                n.ssid.to_string().to_lowercase(),
                n.interface.clone(),
            )
        });
        self.profiles.sort_by_cached_key(|p| {
            (
                p.phase == Phase::Idle,
                p.kind,
                p.name.to_lowercase(),
                p.uuid.clone(),
            )
        });
        self.devices.sort_by_cached_key(|d| {
            (
                !d.managed,
                !d.primary,
                d.phase == Phase::Idle,
                d.kind,
                d.interface.clone(),
            )
        });
    }

    pub fn profile(&self, id: &Id) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id.as_ref() == Some(id))
    }

    pub fn primary(&self) -> Option<&Device> {
        self.devices.iter().find(|d| d.primary)
    }

    pub fn has_wifi(&self) -> bool {
        self.devices.iter().any(|d| d.kind == Kind::Wifi)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssid_neutralise_les_sequences_de_controle() {
        assert_eq!(Ssid(b"caf\xc3\xa9".to_vec()).to_string(), "café");
        assert_eq!(
            Ssid(b"\x1b[31mrouge".to_vec()).to_string(),
            "\u{fffd}[31mrouge"
        );
        // « livebox » écrit à l'envers entre deux marques de sens de lecture.
        assert_eq!(
            Ssid("\u{202e}xobevil\u{202c}".into()).to_string(),
            "\u{fffd}xobevil\u{fffd}"
        );
        assert!(Ssid(vec![0, 0]).is_hidden());
        assert!(Ssid::default().is_hidden());
    }

    #[test]
    fn secret_absent_du_debug() {
        assert_eq!(format!("{:?}", Secret::new("motdepasse")), "Secret(***)");
    }

    #[test]
    fn canaux_et_bandes() {
        let at = |frequency| Network {
            frequency,
            ..Network::default()
        };
        assert_eq!(
            (at(2_412).channel(), at(2_412).band()),
            (Some(1), "2,4 GHz")
        );
        assert_eq!((at(5_180).channel(), at(5_180).band()), (Some(36), "5 GHz"));
        assert_eq!((at(5_955).channel(), at(5_955).band()), (Some(1), "6 GHz"));
        assert_eq!(at(0).channel(), None);
    }

    #[test]
    fn tri_actif_connu_puis_signal() {
        let network = |name: &str, strength, known: bool, phase| Network {
            ssid: Ssid(name.into()),
            strength,
            profile: known.then(|| Id::new("/p")),
            phase,
            ..Network::default()
        };
        let mut snapshot = Snapshot {
            networks: vec![
                network("fort", 95, false, Phase::Idle),
                network("b", 62, false, Phase::Idle),
                network("a", 79, false, Phase::Idle),
                network("connu", 30, true, Phase::Idle),
                network("actif", 20, true, Phase::Active),
            ],
            ..Snapshot::default()
        };
        snapshot.sort();
        let names: Vec<_> = snapshot
            .networks
            .iter()
            .map(|n| n.ssid.to_string())
            .collect();
        assert_eq!(names, ["actif", "connu", "fort", "a", "b"]);
    }
}
