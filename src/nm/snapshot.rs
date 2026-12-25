//! Construction d'un [`Snapshot`] à partir de l'arbre d'objets D-Bus.
//!
//! `GetManagedObjects` renvoie tous les objets et toutes leurs propriétés en un appel :
//! l'état affiché est cohérent, et son coût ne dépend pas du nombre d'objets suivis.

use std::{
    collections::{HashMap, HashSet},
    net::Ipv6Addr,
};

use zbus::{OwnedObjectPath, OwnedVariant, fdo::ManagedObjects, names::OwnedInterfaceName};

use super::{
    proxies::Settings,
    settings::{self, get, text},
};
use crate::model::{
    Connectivity, Device, Id, IpInfo, Kind, Network, Phase, Profile, Security, Snapshot, Ssid,
};

const NM: &str = "org.freedesktop.NetworkManager";
const ROOT: &str = "/org/freedesktop/NetworkManager";

/// États d'une connexion active (`NMActiveConnectionState`).
pub(super) const ACTIVATED: u32 = 2;
pub(super) const DEACTIVATED: u32 = 4;

type Interfaces = HashMap<OwnedInterfaceName, HashMap<String, OwnedVariant>>;

/// Propriétés d'une interface. Une propriété absente ou d'un type inattendu prend sa valeur
/// par défaut : une version différente de `NetworkManager` dégrade l'affichage sans l'arrêter.
#[derive(Clone, Copy)]
struct Props<'a>(Option<&'a HashMap<String, OwnedVariant>>);

impl<'a> Props<'a> {
    fn of(interfaces: Option<&'a Interfaces>, suffix: &str) -> Self {
        let name = if suffix.is_empty() {
            NM.to_owned()
        } else {
            format!("{NM}.{suffix}")
        };
        Self(interfaces.and_then(|i| {
            i.iter()
                .find(|(interface, _)| interface.as_str() == name)
                .map(|(_, properties)| properties)
        }))
    }

    fn exists(self) -> bool {
        self.0.is_some()
    }

    fn get<T: TryFrom<OwnedVariant> + Default>(self, name: &str) -> T {
        self.0
            .and_then(|properties| properties.get(name))
            .and_then(|value| T::try_from(value.clone()).ok())
            .unwrap_or_default()
    }

    fn path(self, name: &str) -> Option<Id> {
        let path = OwnedObjectPath::try_from(self.0?.get(name)?.clone()).ok()?;
        (path.as_str() != "/").then(|| Id::new(path.as_str()))
    }

    fn paths(self, name: &str) -> Vec<Id> {
        self.get::<Vec<OwnedObjectPath>>(name)
            .iter()
            .map(|path| Id::new(path.as_str()))
            .collect()
    }
}

struct Active {
    id: Id,
    profile: Option<Id>,
    specific: Option<Id>,
    name: String,
    state: u32,
    devices: Vec<Id>,
}

/// Profils connus, dont les réglages sont à lire.
pub(super) fn profile_paths(objects: &ManagedObjects) -> Vec<Id> {
    objects
        .iter()
        .filter(|(_, interfaces)| Props::of(Some(interfaces), "Settings.Connection").exists())
        .map(|(path, _)| Id::new(path.as_str()))
        .collect()
}

pub(super) fn wifi_devices(objects: &ManagedObjects) -> Vec<Id> {
    objects
        .iter()
        .filter(|(_, interfaces)| Props::of(Some(interfaces), "Device.Wireless").exists())
        .map(|(path, _)| Id::new(path.as_str()))
        .collect()
}

/// Vrai si un profil est actif ou en cours d'activation.
pub(super) fn is_active(objects: &ManagedObjects, profile: &Id) -> bool {
    objects.values().any(|interfaces| {
        let active = Props::of(Some(interfaces), "Connection.Active");
        active.path("Connection").as_ref() == Some(profile)
            && matches!(active.get::<u32>("State"), 1 | ACTIVATED)
    })
}

/// État d'une connexion active ; `None` si elle a disparu.
pub(super) fn activation(objects: &ManagedObjects, active: &Id) -> Option<u32> {
    let (_, interfaces) = objects
        .iter()
        .find(|(path, _)| path.as_str() == active.as_str())?;
    let active = Props::of(Some(interfaces), "Connection.Active");
    active.exists().then(|| active.get("State"))
}

pub(super) fn build(objects: &ManagedObjects, profiles: &HashMap<Id, Settings>) -> Snapshot {
    let by_path: HashMap<&str, &Interfaces> = objects
        .iter()
        .map(|(path, interfaces)| (path.as_str(), interfaces))
        .collect();
    let at = |path: &str| by_path.get(path).copied();
    let manager = Props::of(at(ROOT), "");
    let settings_manager = Props::of(at("/org/freedesktop/NetworkManager/Settings"), "Settings");

    let actives: Vec<Active> = objects
        .iter()
        .filter_map(|(path, interfaces)| {
            let active = Props::of(Some(interfaces), "Connection.Active");
            active.exists().then(|| Active {
                id: Id::new(path.as_str()),
                profile: active.path("Connection"),
                specific: active.path("SpecificObject"),
                name: active.get("Id"),
                state: active.get("State"),
                devices: active.paths("Devices"),
            })
        })
        // L'objet est sur le point de disparaître.
        .filter(|active| active.state != DEACTIVATED)
        .collect();
    let primary_devices: Vec<Id> = manager
        .path("PrimaryConnection")
        .and_then(|primary| actives.iter().find(|a| a.id == primary))
        .map(|active| active.devices.clone())
        .unwrap_or_default();

    let mut devices = Vec::new();
    let mut last_scan = 0;
    let mut access_points = Vec::new();
    for (path, interfaces) in objects {
        let device = Props::of(Some(interfaces), "Device");
        let device_type: u32 = device.get("DeviceType");
        // Boucle locale (32) et Wi-Fi Direct (30) ne sont pas des connexions à gérer.
        if !device.exists() || matches!(device_type, 30 | 32) {
            continue;
        }
        let id = Id::new(path.as_str());
        let wireless = Props::of(Some(interfaces), "Device.Wireless");
        let wired = Props::of(Some(interfaces), "Device.Wired");
        let state: u32 = device.get("State");
        let active = device.path("ActiveConnection");
        let connection = actives.iter().find(|a| Some(&a.id) == active.as_ref());
        let interface: String = device.get("Interface");
        let ip_interface: String = device.get("IpInterface");
        if wireless.exists() {
            last_scan = last_scan.max(wireless.get("LastScan"));
            access_points.push((
                id.clone(),
                interface.clone(),
                wireless.paths("AccessPoints"),
            ));
        }
        let config = |name: &str, suffix: &str| {
            device
                .path(name)
                .map_or_else(IpInfo::default, |path| ip(at(path.as_str()), suffix))
        };
        devices.push(Device {
            interface: if ip_interface.is_empty() {
                interface
            } else {
                ip_interface
            },
            kind: device_kind(device_type),
            managed: state > 10,
            available: state > 20,
            phase: device_phase(state),
            mac: device.get("HwAddress"),
            driver: device.get("Driver"),
            mtu: device.get("Mtu"),
            // `Speed` est en Mbit/s, `Bitrate` en kbit/s.
            bitrate: wireless
                .get::<u32>("Bitrate")
                .max(wired.get::<u32>("Speed").saturating_mul(1000)),
            connection: connection.map_or_else(String::new, |a| a.name.clone()),
            active: connection.map(|a| a.id.clone()),
            ip4: config("Ip4Config", "IP4Config"),
            ip6: config("Ip6Config", "IP6Config"),
            primary: primary_devices.contains(&id),
            id: Some(id),
        });
    }

    let phase_of = |active: &Active| match active.state {
        ACTIVATED => Phase::Active,
        3 => Phase::Deactivating,
        // L'appareil décrit plus finement l'étape en cours.
        _ => active
            .devices
            .iter()
            .find_map(|id| devices.iter().find(|d| d.id.as_ref() == Some(id)))
            .map(|device| device.phase)
            .filter(|phase| phase.is_transient())
            .unwrap_or(Phase::Preparing),
    };

    let mut snapshot = Snapshot {
        version: manager.get("Version"),
        hostname: settings_manager.get("Hostname"),
        networking: manager.get("NetworkingEnabled"),
        wifi_enabled: manager.get("WirelessEnabled"),
        wifi_hardware: manager.get("WirelessHardwareEnabled"),
        connectivity: match manager.get::<u32>("Connectivity") {
            1 => Connectivity::None,
            2 => Connectivity::Portal,
            3 => Connectivity::Limited,
            4 => Connectivity::Full,
            _ => Connectivity::Unknown,
        },
        last_scan,
        ..Snapshot::default()
    };
    for (id, settings) in profiles {
        let connection_type = text(settings, "connection", "type");
        if connection_type == "loopback" {
            continue;
        }
        let active = actives.iter().find(|a| a.profile.as_ref() == Some(id));
        let kind = settings::kind(&connection_type);
        snapshot.profiles.push(Profile {
            id: Some(id.clone()),
            uuid: text(settings, "connection", "uuid"),
            name: text(settings, "connection", "id"),
            kind,
            interface: text(settings, "connection", "interface-name"),
            ssid: (kind == Kind::Wifi).then(|| settings::ssid(settings)),
            autoconnect: get(settings, "connection", "autoconnect").unwrap_or(true),
            timestamp: get(settings, "connection", "timestamp").unwrap_or(0),
            active: active.map(|a| a.id.clone()),
            phase: active.map_or(Phase::Idle, phase_of),
            devices: active.map_or_else(Vec::new, |a| {
                devices
                    .iter()
                    .filter(|d| d.id.as_ref().is_some_and(|id| a.devices.contains(id)))
                    .map(|d| d.interface.clone())
                    .collect()
            }),
        });
    }
    // Un point d'accès local (partage) n'est pas un réseau à rejoindre.
    let joinable: HashSet<&Id> = profiles
        .iter()
        .filter(|(_, s)| {
            matches!(
                text(s, settings::WIFI, "mode").as_str(),
                "" | "infrastructure"
            )
        })
        .map(|(id, _)| id)
        .collect();
    for (device, interface, paths) in access_points {
        let mut networks: Vec<(Network, Vec<Id>)> = Vec::new();
        for path in paths {
            let props = Props::of(at(path.as_str()), "AccessPoint");
            if props.exists() {
                merge_access_point(&mut networks, &device, &interface, path, props);
            }
        }
        for (mut network, members) in networks {
            let profile = snapshot
                .profiles
                .iter()
                .filter(|p| p.ssid.as_ref() == Some(&network.ssid))
                .filter(|p| p.id.as_ref().is_some_and(|id| joinable.contains(id)))
                .filter(|p| p.interface.is_empty() || p.interface == interface)
                // Le profil actif d'abord, sinon le plus récemment utilisé.
                .max_by_key(|p| (p.devices.contains(&interface), p.timestamp));
            network.profile = profile.and_then(|p| p.id.clone());
            let active = actives.iter().find(|a| {
                a.devices.contains(&device)
                    && (a.specific.as_ref().is_some_and(|ap| members.contains(ap))
                        || (a.profile.is_some() && a.profile == network.profile))
            });
            network.active = active.map(|a| a.id.clone());
            network.phase = active.map_or(Phase::Idle, phase_of);
            snapshot.networks.push(network);
        }
    }
    snapshot.devices = devices;
    snapshot.sort();
    snapshot
}

/// Regroupe les bornes d'un même réseau ; la plus puissante le représente.
fn merge_access_point(
    networks: &mut Vec<(Network, Vec<Id>)>,
    device: &Id,
    interface: &str,
    path: Id,
    props: Props<'_>,
) {
    let ssid = Ssid(props.get("Ssid"));
    if ssid.is_hidden() {
        return;
    }
    let candidate = Network {
        ssid,
        device: Some(device.clone()),
        interface: interface.into(),
        access_point: Some(path.clone()),
        bssid: props.get("HwAddress"),
        access_points: 1,
        strength: props.get::<u8>("Strength").min(100),
        frequency: props.get("Frequency"),
        max_bitrate: props.get("MaxBitrate"),
        security: security(
            props.get("Flags"),
            props.get("WpaFlags"),
            props.get("RsnFlags"),
        ),
        ..Network::default()
    };
    match networks.iter_mut().find(|(n, _)| n.ssid == candidate.ssid) {
        Some((network, members)) => {
            members.push(path);
            let count = members.len();
            // À puissance égale, l'ordre des adresses évite d'osciller entre deux bornes.
            let better =
                (candidate.strength, &network.bssid) > (network.strength, &candidate.bssid);
            if better {
                *network = candidate;
            }
            network.access_points = count;
        }
        None => networks.push((candidate, vec![path])),
    }
}

/// Protection déduite des indicateurs `NM80211ApFlags` et `NM80211ApSecurityFlags`.
fn security(flags: u32, wpa: u32, rsn: u32) -> Security {
    const PRIVACY: u32 = 0x1;
    const PSK: u32 = 0x100;
    const ENTERPRISE: u32 = 0x200 | 0x2000;
    const SAE: u32 = 0x400;
    const OWE: u32 = 0x800;
    let all = wpa | rsn;
    if all & SAE != 0 && all & PSK != 0 {
        Security::PskSae
    } else if all & SAE != 0 {
        Security::Sae
    } else if all & PSK != 0 {
        Security::Psk
    } else if all & ENTERPRISE != 0 {
        Security::Enterprise
    } else if all & OWE != 0 {
        Security::Owe
    } else if flags & PRIVACY != 0 {
        Security::Wep
    } else {
        // Le mode de transition OWE (0x1000) s'annonce sur un réseau ouvert.
        Security::Open
    }
}

fn device_kind(device_type: u32) -> Kind {
    match device_type {
        1 | 20 => Kind::Ethernet,
        2 => Kind::Wifi,
        5 => Kind::Bluetooth,
        8 => Kind::Modem,
        10 | 15 => Kind::Bond,
        11 => Kind::Vlan,
        13 => Kind::Bridge,
        16 | 17 => Kind::Tun,
        29 => Kind::WireGuard,
        _ => Kind::Other,
    }
}

fn device_phase(state: u32) -> Phase {
    match state {
        40 => Phase::Preparing,
        50 => Phase::Configuring,
        60 => Phase::Authenticating,
        70 => Phase::Addressing,
        80 | 90 => Phase::Checking,
        100 => Phase::Active,
        110 => Phase::Deactivating,
        _ => Phase::Idle,
    }
}

fn ip(interfaces: Option<&Interfaces>, suffix: &str) -> IpInfo {
    let config = Props::of(interfaces, suffix);
    let dict_text = |dict: &HashMap<String, OwnedVariant>, key: &str| {
        dict.get(key)
            .and_then(|value| String::try_from(value.clone()).ok())
    };
    let addresses: Vec<HashMap<String, OwnedVariant>> = config.get("AddressData");
    let mut dns: Vec<String> = config
        .get::<Vec<HashMap<String, OwnedVariant>>>("NameserverData")
        .iter()
        .filter_map(|entry| dict_text(entry, "address"))
        .collect();
    if dns.is_empty() && suffix == "IP6Config" {
        dns = config
            .get::<Vec<Vec<u8>>>("Nameservers")
            .into_iter()
            .filter_map(|bytes| <[u8; 16]>::try_from(bytes).ok())
            .map(|bytes| Ipv6Addr::from(bytes).to_string())
            .collect();
    }
    IpInfo {
        addresses: addresses
            .iter()
            .filter_map(|entry| {
                let prefix = u32::try_from(entry.get("prefix")?.clone()).ok()?;
                Some(format!("{}/{prefix}", dict_text(entry, "address")?))
            })
            .collect(),
        gateway: config.get("Gateway"),
        dns,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protections() {
        assert_eq!(security(0, 0, 0), Security::Open);
        assert_eq!(security(1, 0, 0), Security::Wep);
        assert_eq!(security(1, 0, 0x188), Security::Psk);
        assert_eq!(security(1, 0, 0x588), Security::PskSae);
        assert_eq!(security(1, 0, 0x488), Security::Sae);
        assert_eq!(security(1, 0, 0x288), Security::Enterprise);
        assert_eq!(security(1, 0, 0x888), Security::Owe);
        assert_eq!(security(0, 0, 0x1000), Security::Open);
    }

    #[test]
    fn arbre_vide_tolere() {
        let snapshot = build(&ManagedObjects::new(), &HashMap::new());
        assert_eq!(snapshot, Snapshot::default());
    }
}
