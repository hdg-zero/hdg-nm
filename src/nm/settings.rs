//! Traduction entre un [`Draft`] et les réglages `NetworkManager`.
//!
//! Règle d'or : `Update` remplace tout le profil. On repart donc toujours des réglages
//! existants, secrets compris, et on n'écrit que ce que l'utilisateur a changé.

use std::collections::HashMap;

use zbus::{OwnedVariant, Variant};

use super::proxies::Settings;
use crate::{
    draft::{
        Draft, Eap, Family, IpDraft, IpMethod, Metered, Phase2, SecurityMode, parse_addresses,
        parse_dns, parse_routes, split_list,
    },
    model::{Kind, Network, Secret, Security, Ssid},
    wireguard::Tunnel,
};

pub(super) const WIFI: &str = "802-11-wireless";
pub(super) const WIFI_SECURITY: &str = "802-11-wireless-security";
const ENTERPRISE: &str = "802-1x";
const ETHERNET: &str = "802-3-ethernet";

/// Sections qui peuvent contenir des secrets, à relire avant toute mise à jour.
pub(super) const SECRET_SECTIONS: [&str; 9] = [
    WIFI_SECURITY,
    ENTERPRISE,
    "vpn",
    "wireguard",
    "gsm",
    "cdma",
    "pppoe",
    "macsec",
    "adsl",
];

type Dict = HashMap<String, OwnedVariant>;

// --- Lecture -------------------------------------------------------------------------------

pub(super) fn get<T: TryFrom<OwnedVariant>>(
    settings: &Settings,
    section: &str,
    key: &str,
) -> Option<T> {
    T::try_from(settings.get(section)?.get(key)?.clone()).ok()
}

pub(super) fn text(settings: &Settings, section: &str, key: &str) -> String {
    get(settings, section, key).unwrap_or_default()
}

fn list(settings: &Settings, section: &str, key: &str) -> Vec<String> {
    get(settings, section, key).unwrap_or_default()
}

pub(super) fn kind(connection_type: &str) -> Kind {
    match connection_type {
        WIFI => Kind::Wifi,
        ETHERNET | "pppoe" => Kind::Ethernet,
        "wireguard" => Kind::WireGuard,
        "vpn" => Kind::Vpn,
        "vlan" => Kind::Vlan,
        "bridge" => Kind::Bridge,
        "bond" | "team" => Kind::Bond,
        "gsm" | "cdma" => Kind::Modem,
        "bluetooth" => Kind::Bluetooth,
        "tun" | "ip-tunnel" => Kind::Tun,
        _ => Kind::Other,
    }
}

pub(super) fn ssid(settings: &Settings) -> Ssid {
    Ssid(get(settings, WIFI, "ssid").unwrap_or_default())
}

fn read_security(settings: &Settings) -> SecurityMode {
    if !settings.contains_key(WIFI_SECURITY) {
        return SecurityMode::Open;
    }
    match text(settings, WIFI_SECURITY, "key-mgmt").as_str() {
        "wpa-psk" => SecurityMode::Psk,
        "sae" => SecurityMode::Sae,
        "owe" => SecurityMode::Owe,
        "wpa-eap" if read_enterprise(settings).is_some() => SecurityMode::Enterprise,
        _ => SecurityMode::Other,
    }
}

/// Méthodes EAP que l'éditeur sait représenter fidèlement ; `None` pour les autres.
fn read_enterprise(settings: &Settings) -> Option<(Eap, Phase2)> {
    let eap = match list(settings, ENTERPRISE, "eap").as_slice() {
        [only] if only == "peap" => Eap::Peap,
        [only] if only == "ttls" => Eap::Ttls,
        _ => return None,
    };
    let phase2 = match text(settings, ENTERPRISE, "phase2-auth").as_str() {
        "mschapv2" => Phase2::Mschapv2,
        "pap" => Phase2::Pap,
        "gtc" => Phase2::Gtc,
        _ => return None,
    };
    Some((eap, phase2))
}

fn read_ip(settings: &Settings, section: &str) -> IpDraft {
    let method = match text(settings, section, "method").as_str() {
        "manual" => IpMethod::Manual,
        "dhcp" => IpMethod::Dhcp,
        "link-local" => IpMethod::LinkLocal,
        "shared" => IpMethod::Shared,
        "disabled" => IpMethod::Disabled,
        "ignore" => IpMethod::Ignore,
        _ => IpMethod::Auto,
    };
    let addresses: Vec<Dict> = get(settings, section, "address-data").unwrap_or_default();
    let addresses: Vec<_> = addresses
        .iter()
        .filter_map(|entry| {
            Some(format!(
                "{}/{}",
                dict_text(entry, "address")?,
                dict_u32(entry, "prefix")?
            ))
        })
        .collect();
    let routes: Vec<Dict> = get(settings, section, "route-data").unwrap_or_default();
    let routes: Vec<_> = routes
        .iter()
        .filter_map(|entry| {
            let mut route = format!(
                "{}/{}",
                dict_text(entry, "dest")?,
                dict_u32(entry, "prefix")?
            );
            if let Some(hop) = dict_text(entry, "next-hop") {
                route.push(' ');
                route.push_str(&hop);
            }
            if let Some(metric) = dict_u32(entry, "metric") {
                route.push(' ');
                route.push_str(&metric.to_string());
            }
            Some(route)
        })
        .collect();
    IpDraft {
        method,
        addresses: addresses.join(", "),
        gateway: text(settings, section, "gateway"),
        dns: list(settings, section, "dns-data").join(", "),
        search: list(settings, section, "dns-search").join(", "),
        routes: routes.join(", "),
        ignore_auto_dns: get(settings, section, "ignore-auto-dns").unwrap_or(false),
        never_default: get(settings, section, "never-default").unwrap_or(false),
    }
}

fn dict_text(dict: &Dict, key: &str) -> Option<String> {
    String::try_from(dict.get(key)?.clone()).ok()
}

fn dict_u32(dict: &Dict, key: &str) -> Option<u32> {
    u32::try_from(dict.get(key)?.clone()).ok()
}

/// Construit le brouillon d'un profil existant. Aucun secret n'est lu.
pub(super) fn read(id: crate::model::Id, settings: &Settings) -> Draft {
    let kind = kind(&text(settings, "connection", "type"));
    let hardware = if kind == Kind::Wifi { WIFI } else { ETHERNET };
    let number = |value: u32| {
        if value == 0 {
            String::new()
        } else {
            value.to_string()
        }
    };
    let (eap, phase2) = read_enterprise(settings).unwrap_or_default();
    let certificate: Vec<u8> = get(settings, ENTERPRISE, "ca-cert").unwrap_or_default();
    let certificate = String::from_utf8_lossy(&certificate)
        .strip_prefix("file://")
        .map(|path| path.trim_end_matches('\0').to_owned())
        .unwrap_or_default();
    Draft {
        id: Some(id),
        kind,
        name: text(settings, "connection", "id"),
        interface: text(settings, "connection", "interface-name"),
        autoconnect: get(settings, "connection", "autoconnect").unwrap_or(true),
        priority: match get::<i32>(settings, "connection", "autoconnect-priority") {
            None | Some(0) => String::new(),
            Some(priority) => priority.to_string(),
        },
        metered: match get::<i32>(settings, "connection", "metered") {
            Some(1) => Metered::Yes,
            Some(2) => Metered::No,
            _ => Metered::Auto,
        },
        ssid: ssid(settings).to_string(),
        hidden: get(settings, WIFI, "hidden").unwrap_or(false),
        security: read_security(settings),
        password: Secret::default(),
        eap,
        identity: text(settings, ENTERPRISE, "identity"),
        anonymous_identity: text(settings, ENTERPRISE, "anonymous-identity"),
        phase2,
        ca_certificate: certificate,
        server_domain: text(settings, ENTERPRISE, "domain-suffix-match"),
        mac: text(settings, hardware, "assigned-mac-address"),
        mtu: number(get(settings, hardware, "mtu").unwrap_or(0)),
        vlan_parent: text(settings, "vlan", "parent"),
        vlan_id: get::<u32>(settings, "vlan", "id").map_or_else(String::new, |id| id.to_string()),
        ip4: read_ip(settings, "ipv4"),
        ip6: read_ip(settings, "ipv6"),
    }
}

// --- Écriture ------------------------------------------------------------------------------

/// Convertit une valeur en variante D-Bus. Seuls les descripteurs de fichiers peuvent
/// échouer à la copie, et aucun réglage n'en contient.
fn variant<T: Into<Variant<'static>>>(value: T) -> OwnedVariant {
    value
        .into()
        .try_into_owned()
        .unwrap_or_else(|_| OwnedVariant::from(false))
}

struct Writer {
    settings: Settings,
}

impl Writer {
    fn set<T: Into<Variant<'static>>>(&mut self, section: &str, key: &str, value: T) {
        self.settings
            .entry(section.into())
            .or_default()
            .insert(key.into(), variant(value));
    }

    fn unset(&mut self, section: &str, key: &str) {
        if let Some(section) = self.settings.get_mut(section) {
            section.remove(key);
        }
    }

    /// Une valeur vide efface la clé et rend la main au réglage par défaut.
    fn set_text(&mut self, section: &str, key: &str, value: &str) {
        let value = value.trim();
        if value.is_empty() {
            self.unset(section, key);
        } else {
            self.set(section, key, value.to_owned());
        }
    }

    fn set_list(&mut self, section: &str, key: &str, values: Vec<String>) {
        if values.is_empty() {
            self.unset(section, key);
        } else {
            self.set(section, key, values);
        }
    }

    fn set_flag(&mut self, section: &str, key: &str, value: bool) {
        if value {
            self.set(section, key, true);
        } else {
            self.unset(section, key);
        }
    }
}

/// Applique un brouillon validé à des réglages existants (vides pour une création).
pub(super) fn write(draft: &Draft, base: Settings) -> Result<Settings, String> {
    draft.validate().map_err(|(_, reason)| reason)?;
    let created = draft.id.is_none();
    // Référence : ce que l'éditeur affichait à l'ouverture. Pour une création, un brouillon
    // vide, de sorte que chaque valeur saisie compte comme un changement.
    let before = match &draft.id {
        Some(id) => read(id.clone(), &base),
        None => Draft {
            autoconnect: true,
            ..Draft::default()
        },
    };
    let mut w = Writer { settings: base };

    if created {
        let kind = match draft.kind {
            Kind::Wifi => WIFI,
            Kind::Ethernet => ETHERNET,
            Kind::Vlan => "vlan",
            other => return Err(format!("Création impossible pour {}.", other.label())),
        };
        w.set("connection", "type", kind.to_owned());
        w.settings.entry(kind.into()).or_default();
    }
    if draft.name != before.name {
        w.set("connection", "id", draft.name.trim().to_owned());
    }
    if draft.interface != before.interface {
        w.set_text("connection", "interface-name", &draft.interface);
    }
    if draft.autoconnect != before.autoconnect {
        w.set("connection", "autoconnect", draft.autoconnect);
    }
    if draft.priority != before.priority {
        let priority: i32 = draft.priority.trim().parse().unwrap_or(0);
        w.set("connection", "autoconnect-priority", priority);
    }
    if draft.metered != before.metered {
        let metered = match draft.metered {
            Metered::Auto => 0,
            Metered::Yes => 1,
            Metered::No => 2,
        };
        w.set("connection", "metered", metered);
    }

    if matches!(draft.kind, Kind::Wifi | Kind::Ethernet) {
        let section = if draft.kind == Kind::Wifi {
            WIFI
        } else {
            ETHERNET
        };
        if draft.mac != before.mac {
            // La forme binaire historique l'emporterait sur la nouvelle.
            w.unset(section, "cloned-mac-address");
            w.set_text(section, "assigned-mac-address", &draft.mac);
        }
        if draft.mtu != before.mtu {
            w.set(section, "mtu", draft.mtu.trim().parse::<u32>().unwrap_or(0));
        }
    }
    if draft.kind == Kind::Wifi {
        write_wifi(&mut w, draft, &before);
    }
    if draft.kind == Kind::Vlan {
        if draft.vlan_parent != before.vlan_parent {
            w.set_text("vlan", "parent", &draft.vlan_parent);
        }
        if draft.vlan_id != before.vlan_id {
            w.set(
                "vlan",
                "id",
                draft.vlan_id.trim().parse::<u32>().unwrap_or(0),
            );
        }
    }
    write_ip(&mut w, "ipv4", Family::V4, &draft.ip4, &before.ip4, created)?;
    write_ip(&mut w, "ipv6", Family::V6, &draft.ip6, &before.ip6, created)?;
    strip_legacy(&mut w.settings);
    Ok(w.settings)
}

fn write_wifi(w: &mut Writer, draft: &Draft, before: &Draft) {
    if draft.ssid != before.ssid {
        w.set(WIFI, "ssid", draft.ssid.clone().into_bytes());
    }
    if draft.hidden != before.hidden {
        w.set(WIFI, "hidden", draft.hidden);
    }
    if draft.security != before.security {
        let key_management = match draft.security {
            SecurityMode::Open | SecurityMode::Other => None,
            SecurityMode::Owe => Some("owe"),
            SecurityMode::Psk => Some("wpa-psk"),
            SecurityMode::Sae => Some("sae"),
            SecurityMode::Enterprise => Some("wpa-eap"),
        };
        // Passer de WPA2 à WPA3 garde la clé ; tout autre changement repart de zéro.
        let personal = |mode| matches!(mode, SecurityMode::Psk | SecurityMode::Sae);
        if !(personal(draft.security) && personal(before.security)) {
            w.settings.remove(WIFI_SECURITY);
        }
        if draft.security != SecurityMode::Enterprise {
            w.settings.remove(ENTERPRISE);
        }
        if let Some(value) = key_management {
            w.set(WIFI_SECURITY, "key-mgmt", value.to_owned());
        }
    }
    let personal = matches!(draft.security, SecurityMode::Psk | SecurityMode::Sae);
    if personal && !draft.password.is_empty() {
        w.set(WIFI_SECURITY, "psk", draft.password.expose().to_owned());
        // 0 : conservé par NetworkManager, lisible par root uniquement.
        w.set(WIFI_SECURITY, "psk-flags", 0_u32);
    }
    if draft.security != SecurityMode::Enterprise {
        return;
    }
    let switched = before.security != SecurityMode::Enterprise;
    if switched || draft.eap != before.eap {
        let eap = match draft.eap {
            Eap::Peap => "peap",
            Eap::Ttls => "ttls",
        };
        w.set(ENTERPRISE, "eap", vec![eap.to_owned()]);
    }
    if switched || draft.phase2 != before.phase2 {
        let phase2 = match draft.phase2 {
            Phase2::Mschapv2 => "mschapv2",
            Phase2::Pap => "pap",
            Phase2::Gtc => "gtc",
        };
        w.set(ENTERPRISE, "phase2-auth", phase2.to_owned());
    }
    if draft.identity != before.identity {
        w.set_text(ENTERPRISE, "identity", &draft.identity);
    }
    if draft.anonymous_identity != before.anonymous_identity {
        w.set_text(ENTERPRISE, "anonymous-identity", &draft.anonymous_identity);
    }
    if !draft.password.is_empty() {
        w.set(ENTERPRISE, "password", draft.password.expose().to_owned());
        w.set(ENTERPRISE, "password-flags", 0_u32);
    }
    if draft.ca_certificate != before.ca_certificate {
        let path = draft.ca_certificate.trim();
        if path.is_empty() {
            w.unset(ENTERPRISE, "ca-cert");
        } else {
            w.set(
                ENTERPRISE,
                "ca-cert",
                format!("file://{path}\0").into_bytes(),
            );
        }
    }
    if draft.server_domain != before.server_domain {
        w.set_text(ENTERPRISE, "domain-suffix-match", &draft.server_domain);
    }
    if draft.ca_certificate != before.ca_certificate || draft.server_domain != before.server_domain
    {
        // Vérifier le nom du serveur n'a de sens qu'avec une autorité de confiance.
        let has_ca = w
            .settings
            .get(ENTERPRISE)
            .is_some_and(|section| section.contains_key("ca-cert"));
        let use_system = !has_ca && !draft.server_domain.trim().is_empty();
        w.set_flag(ENTERPRISE, "system-ca-certs", use_system);
    }
}

fn write_ip(
    w: &mut Writer,
    section: &str,
    family: Family,
    draft: &IpDraft,
    before: &IpDraft,
    created: bool,
) -> Result<(), String> {
    let mut draft = draft.clone();
    if draft.method != before.method || created {
        w.set(section, "method", method_name(draft.method).to_owned());
        // NetworkManager refuse les réglages sans objet pour la nouvelle méthode.
        let configurable = matches!(
            draft.method,
            IpMethod::Auto | IpMethod::Dhcp | IpMethod::Manual
        );
        if !configurable {
            let addresses = if draft.method == IpMethod::Shared {
                std::mem::take(&mut draft.addresses)
            } else {
                String::new()
            };
            draft = IpDraft {
                method: draft.method,
                addresses,
                ..IpDraft::default()
            };
        }
        if draft.method != IpMethod::Manual {
            draft.gateway.clear();
        }
    }
    let addresses = parse_addresses(family, &draft.addresses)?;
    // Sans adresse, une passerelle rendrait le profil invalide.
    if addresses.is_empty() {
        draft.gateway.clear();
    }
    if draft.addresses != before.addresses {
        let data: Vec<_> = addresses
            .into_iter()
            .map(|(address, prefix)| {
                HashMap::from([
                    ("address".to_owned(), Variant::from(address.to_string())),
                    ("prefix".to_owned(), Variant::from(u32::from(prefix))),
                ])
            })
            .collect();
        w.set(section, "address-data", data);
    }
    if draft.gateway != before.gateway {
        w.set_text(section, "gateway", &draft.gateway);
    }
    if draft.dns != before.dns {
        w.set_list(section, "dns-data", parse_dns(family, &draft.dns)?);
        // La forme binaire historique l'emporterait sur la nouvelle.
        w.unset(section, "dns");
    }
    if draft.search != before.search {
        let domains = split_list(&draft.search).map(str::to_owned).collect();
        w.set_list(section, "dns-search", domains);
    }
    if draft.routes != before.routes {
        let data: Vec<_> = parse_routes(family, &draft.routes)?
            .into_iter()
            .map(|route| {
                let mut entry = HashMap::from([
                    (
                        "dest".to_owned(),
                        Variant::from(route.destination.to_string()),
                    ),
                    ("prefix".to_owned(), Variant::from(u32::from(route.prefix))),
                ]);
                if let Some(hop) = route.next_hop {
                    entry.insert("next-hop".into(), hop.to_string().into());
                }
                if let Some(metric) = route.metric {
                    entry.insert("metric".into(), metric.into());
                }
                entry
            })
            .collect();
        w.set(section, "route-data", data);
    }
    if draft.ignore_auto_dns != before.ignore_auto_dns {
        w.set_flag(section, "ignore-auto-dns", draft.ignore_auto_dns);
    }
    if draft.never_default != before.never_default {
        w.set_flag(section, "never-default", draft.never_default);
    }
    Ok(())
}

fn method_name(method: IpMethod) -> &'static str {
    match method {
        IpMethod::Auto => "auto",
        IpMethod::Dhcp => "dhcp",
        IpMethod::Manual => "manual",
        IpMethod::LinkLocal => "link-local",
        IpMethod::Shared => "shared",
        IpMethod::Disabled => "disabled",
        IpMethod::Ignore => "ignore",
    }
}

/// `GetSettings` renvoie chaque adresse, route et DNS sous deux formes. Si l'ancienne est
/// renvoyée, `NetworkManager` ignore la nouvelle : elle est donc toujours retirée.
pub(super) fn strip_legacy(settings: &mut Settings) {
    for section in ["ipv4", "ipv6"] {
        if let Some(section) = settings.get_mut(section) {
            for (legacy, current) in [
                ("addresses", "address-data"),
                ("routes", "route-data"),
                ("dns", "dns-data"),
            ] {
                if section.contains_key(current) {
                    section.remove(legacy);
                }
            }
        }
    }
}

/// Ajoute aux réglages les secrets lus à part.
pub(super) fn merge_secrets(settings: &mut Settings, secrets: Settings) {
    for (section, mut values) in secrets {
        // Pour WireGuard, `GetSecrets` ne renvoie de chaque pair que sa clé : remplacer la
        // liste effacerait les adresses et les serveurs.
        if section == "wireguard"
            && let Some(partial) = values.remove("peers")
            && let Ok(partial) = Vec::<Dict>::try_from(partial)
        {
            let mut peers: Vec<Dict> = get(settings, "wireguard", "peers").unwrap_or_default();
            for secret in partial {
                let key = dict_text(&secret, "public-key");
                if let Some(peer) = peers
                    .iter_mut()
                    .find(|peer| key.is_some() && dict_text(peer, "public-key") == key)
                {
                    peer.extend(secret);
                }
            }
            if !peers.is_empty() {
                values.insert(
                    "peers".into(),
                    variant(
                        peers
                            .into_iter()
                            .map(|peer| {
                                peer.into_iter()
                                    .map(|(key, value)| (key, Variant::from(value)))
                                    .collect::<HashMap<_, _>>()
                            })
                            .collect::<Vec<_>>(),
                    ),
                );
            }
        }
        settings.entry(section).or_default().extend(values);
    }
}

/// Réglages minimaux pour rejoindre un réseau visible ; `NetworkManager` complète le reste
/// à partir du point d'accès.
pub(super) fn join(network: &Network, password: &Secret) -> Settings {
    let mut w = Writer {
        settings: Settings::new(),
    };
    w.set("connection", "id", network.ssid.to_string());
    w.set("connection", "type", WIFI.to_owned());
    w.set(WIFI, "ssid", network.ssid.0.clone());
    let key_management = match network.security {
        Security::Sae => Some("sae"),
        Security::Owe => Some("owe"),
        Security::Psk | Security::PskSae => Some("wpa-psk"),
        Security::Open | Security::Wep | Security::Enterprise => None,
    };
    if let Some(value) = key_management {
        w.set(WIFI_SECURITY, "key-mgmt", value.to_owned());
    }
    if !password.is_empty() {
        w.set(WIFI_SECURITY, "psk", password.expose().to_owned());
    }
    w.settings
}

/// Profil équivalent à un fichier `wg-quick`. La connexion automatique reste coupée : un
/// tunnel ne doit pas s'activer sans avoir été demandé.
pub(super) fn wireguard(tunnel: &Tunnel) -> Settings {
    let mut w = Writer {
        settings: Settings::new(),
    };
    w.set("connection", "id", tunnel.interface.clone());
    w.set("connection", "type", "wireguard".to_owned());
    w.set("connection", "interface-name", tunnel.interface.clone());
    w.set("connection", "autoconnect", false);

    w.set(
        "wireguard",
        "private-key",
        tunnel.private_key.expose().to_owned(),
    );
    if let Some(port) = tunnel.listen_port {
        w.set("wireguard", "listen-port", u32::from(port));
    }
    if let Some(mtu) = tunnel.mtu {
        w.set("wireguard", "mtu", mtu);
    }
    if let Some(mark) = tunnel.fwmark {
        w.set("wireguard", "fwmark", mark);
    }
    if !tunnel.routes {
        w.set("wireguard", "peer-routes", false);
    }
    let peers: Vec<HashMap<String, Variant<'static>>> = tunnel
        .peers
        .iter()
        .map(|peer| {
            let allowed: Vec<String> = peer
                .allowed_ips
                .iter()
                .map(|(address, prefix)| format!("{address}/{prefix}"))
                .collect();
            let mut entry = HashMap::from([
                ("public-key".to_owned(), peer.public_key.clone().into()),
                ("allowed-ips".to_owned(), allowed.into()),
            ]);
            if !peer.endpoint.is_empty() {
                entry.insert("endpoint".into(), peer.endpoint.clone().into());
            }
            if !peer.preshared_key.is_empty() {
                entry.insert(
                    "preshared-key".into(),
                    peer.preshared_key.expose().to_owned().into(),
                );
                entry.insert("preshared-key-flags".into(), 0_u32.into());
            }
            if let Some(keepalive) = peer.keepalive {
                entry.insert("persistent-keepalive".into(), u32::from(keepalive).into());
            }
            entry
        })
        .collect();
    w.set("wireguard", "peers", peers);

    for (section, v4) in [("ipv4", true), ("ipv6", false)] {
        let addresses: Vec<_> = tunnel
            .addresses
            .iter()
            .filter(|(address, _)| address.is_ipv4() == v4)
            .map(|(address, prefix)| {
                HashMap::from([
                    ("address".to_owned(), Variant::from(address.to_string())),
                    ("prefix".to_owned(), Variant::from(u32::from(*prefix))),
                ])
            })
            .collect();
        if addresses.is_empty() {
            w.set(section, "method", "disabled".to_owned());
            continue;
        }
        w.set(section, "method", "manual".to_owned());
        w.set(section, "address-data", addresses);
        let dns: Vec<_> = tunnel
            .dns
            .iter()
            .filter(|address| address.is_ipv4() == v4)
            .map(ToString::to_string)
            .collect();
        if dns.is_empty() {
            continue;
        }
        w.set(section, "dns-data", dns);
        let mut search = tunnel.search.clone();
        if tunnel.is_full() {
            // Comme wg-quick : un tunnel complet est seul à résoudre les noms, sinon les
            // requêtes DNS sortiraient hors du tunnel.
            search.push("~".into());
            w.set(section, "dns-priority", -50);
        }
        w.set_list(section, "dns-search", search);
    }
    w.settings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        draft::{Field, IpField},
        model::Id,
    };

    fn id() -> Id {
        Id::new("/org/freedesktop/NetworkManager/Settings/1")
    }

    fn wifi() -> Settings {
        let draft = Draft {
            name: "Maison".into(),
            ssid: "Maison".into(),
            password: Secret::new("motdepasse"),
            ..Draft::new(Kind::Wifi)
        };
        write(&draft, Settings::new()).expect("brouillon valide")
    }

    #[test]
    fn creation_puis_relecture() {
        let mut draft = Draft {
            name: "Bureau".into(),
            interface: "enp3s0".into(),
            priority: "10".into(),
            mtu: "9000".into(),
            mac: "random".into(),
            ..Draft::new(Kind::Ethernet)
        };
        draft.ip4 = IpDraft {
            method: IpMethod::Manual,
            addresses: "192.168.1.10/24, 10.0.0.2/8".into(),
            gateway: "192.168.1.1".into(),
            dns: "9.9.9.9, 1.1.1.1#one.one.one.one".into(),
            search: "lan.example".into(),
            routes: "172.16.0.0/12 192.168.1.2 50, 172.32.0.0/16".into(),
            never_default: true,
            ..IpDraft::default()
        };
        let settings = write(&draft, Settings::new()).expect("brouillon valide");
        draft.id = Some(id());
        assert_eq!(read(id(), &settings), draft);
    }

    #[test]
    fn sauvegarde_sans_changement_identique() {
        let mut base = wifi();
        // Réglages inconnus de l'éditeur.
        base.entry("proxy".into())
            .or_default()
            .insert("method".into(), variant(1_i32));
        base.entry(WIFI.into())
            .or_default()
            .insert("powersave".into(), variant(2_u32));
        let draft = read(id(), &base);
        assert_eq!(write(&draft, base.clone()).as_ref(), Ok(&base));
    }

    #[test]
    fn routes_avancees_preservees_si_inchangees() {
        let mut base = wifi();
        let route = HashMap::from([
            ("dest".to_owned(), Variant::from("10.0.0.0")),
            ("prefix".to_owned(), Variant::from(8_u32)),
            ("table".to_owned(), Variant::from(42_u32)),
        ]);
        base.entry("ipv4".into())
            .or_default()
            .insert("route-data".into(), variant(vec![route]));
        let mut draft = read(id(), &base);
        draft.name = "Autre".into();
        let saved = write(&draft, base.clone()).expect("brouillon valide");
        assert_eq!(saved["ipv4"]["route-data"], base["ipv4"]["route-data"]);
    }

    #[test]
    fn mot_de_passe_garde_puis_remplace() {
        let mut draft = read(id(), &wifi());
        draft.name = "Autre".into();
        let saved = write(&draft, wifi()).expect("brouillon valide");
        assert_eq!(text(&saved, WIFI_SECURITY, "psk"), "motdepasse");
        // WPA2 vers WPA3 : la clé suit.
        draft.security = SecurityMode::Sae;
        let saved = write(&draft, wifi()).expect("brouillon valide");
        assert_eq!(text(&saved, WIFI_SECURITY, "key-mgmt"), "sae");
        assert_eq!(text(&saved, WIFI_SECURITY, "psk"), "motdepasse");
        // Réseau ouvert : la clé ne traîne pas dans le profil.
        draft.security = SecurityMode::Open;
        let saved = write(&draft, wifi()).expect("brouillon valide");
        assert!(!saved.contains_key(WIFI_SECURITY));
    }

    #[test]
    fn entreprise_verifie_le_serveur() {
        let mut draft = Draft {
            name: "eduroam".into(),
            ssid: "eduroam".into(),
            security: SecurityMode::Enterprise,
            identity: "etudiant@universite.example".into(),
            server_domain: "radius.universite.example".into(),
            ..Draft::new(Kind::Wifi)
        };
        let settings = write(&draft, Settings::new()).expect("brouillon valide");
        assert_eq!(
            get::<bool>(&settings, ENTERPRISE, "system-ca-certs"),
            Some(true)
        );
        draft.id = Some(id());
        assert_eq!(read(id(), &settings), draft);
        draft.ca_certificate = "/etc/ssl/radius.pem".into();
        let settings = write(&draft, settings).expect("brouillon valide");
        assert_eq!(get::<bool>(&settings, ENTERPRISE, "system-ca-certs"), None);
        assert_eq!(read(id(), &settings), draft);
    }

    #[test]
    fn eap_tls_reste_specifique() {
        let mut base = wifi();
        base.insert(
            WIFI_SECURITY.into(),
            HashMap::from([("key-mgmt".into(), variant("wpa-eap"))]),
        );
        base.insert(
            ENTERPRISE.into(),
            HashMap::from([("eap".into(), variant(vec!["tls".to_owned()]))]),
        );
        let mut draft = read(id(), &base);
        assert_eq!(draft.security, SecurityMode::Other);
        draft.name = "Autre".into();
        let saved = write(&draft, base.clone()).expect("brouillon valide");
        assert_eq!(saved[ENTERPRISE], base[ENTERPRISE]);
        assert_eq!(saved[WIFI_SECURITY], base[WIFI_SECURITY]);
    }

    #[test]
    fn desactiver_ipv4_retire_les_reglages_sans_objet() {
        let mut draft = Draft {
            name: "Bureau".into(),
            ..Draft::new(Kind::Ethernet)
        };
        draft.ip4.method = IpMethod::Manual;
        draft.set_text(Field::Ip(Family::V4, IpField::Addresses), "10.0.0.2/8");
        draft.set_text(Field::Ip(Family::V4, IpField::Gateway), "10.0.0.1");
        draft.set_text(Field::Ip(Family::V4, IpField::Dns), "9.9.9.9");
        let base = write(&draft, Settings::new()).expect("brouillon valide");
        let mut draft = read(id(), &base);
        draft.ip4.method = IpMethod::Disabled;
        let saved = write(&draft, base).expect("brouillon valide");
        let after = read(id(), &saved);
        assert_eq!(
            after.ip4,
            IpDraft {
                method: IpMethod::Disabled,
                ..IpDraft::default()
            }
        );
    }

    #[test]
    fn formes_historiques_retirees() {
        let mut base = wifi();
        let ip = base.entry("ipv4".into()).or_default();
        ip.insert(
            "address-data".into(),
            variant(Vec::<HashMap<String, Variant<'static>>>::new()),
        );
        ip.insert("addresses".into(), variant(Vec::<Vec<u32>>::new()));
        strip_legacy(&mut base);
        assert!(!base["ipv4"].contains_key("addresses"));
        assert!(base["ipv4"].contains_key("address-data"));
    }

    #[test]
    fn secrets_des_pairs_fusionnes() {
        let entry = |values: &[(&str, &str)]| -> HashMap<String, Variant<'static>> {
            values
                .iter()
                .map(|(key, value)| ((*key).to_owned(), Variant::from((*value).to_owned())))
                .collect()
        };
        let section = |peers: Vec<HashMap<String, Variant<'static>>>| {
            Settings::from([(
                "wireguard".to_owned(),
                HashMap::from([("peers".to_owned(), variant(peers))]),
            )])
        };
        let mut settings = section(vec![
            entry(&[("public-key", "A"), ("endpoint", "a.example:1")]),
            entry(&[("public-key", "B"), ("endpoint", "b.example:2")]),
        ]);
        let secrets = section(vec![entry(&[("public-key", "B"), ("preshared-key", "S")])]);
        merge_secrets(&mut settings, secrets);
        let peers: Vec<Dict> = get(&settings, "wireguard", "peers").expect("pairs conservés");
        assert_eq!(peers.len(), 2);
        assert_eq!(
            dict_text(&peers[0], "endpoint").as_deref(),
            Some("a.example:1")
        );
        assert_eq!(
            dict_text(&peers[1], "endpoint").as_deref(),
            Some("b.example:2")
        );
        assert_eq!(dict_text(&peers[1], "preshared-key").as_deref(), Some("S"));
    }

    #[test]
    fn tunnel_complet_sans_fuite_dns() {
        let key = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        let file = format!(
            "[Interface]\nPrivateKey={key}\nAddress=10.8.0.2/24\nDNS=10.8.0.1\n[Peer]\nPublicKey={key}\nAllowedIPs=0.0.0.0/0\n"
        );
        let tunnel = crate::wireguard::parse("wg0", &file).expect("fichier valide");
        let settings = wireguard(&tunnel);
        assert_eq!(get::<i32>(&settings, "ipv4", "dns-priority"), Some(-50));
        assert_eq!(list(&settings, "ipv4", "dns-search"), ["~"]);
        assert_eq!(text(&settings, "ipv6", "method"), "disabled");
        assert_eq!(
            get::<bool>(&settings, "connection", "autoconnect"),
            Some(false)
        );
    }
}
