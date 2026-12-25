//! Lecture d'un fichier de configuration `wg-quick`.

use std::net::IpAddr;

use crate::{draft::check_interface, model::Secret};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tunnel {
    /// Nom de l'interface, tiré du nom de fichier.
    pub interface: String,
    pub private_key: Secret,
    pub addresses: Vec<(IpAddr, u8)>,
    pub dns: Vec<IpAddr>,
    pub search: Vec<String>,
    pub listen_port: Option<u16>,
    pub mtu: Option<u32>,
    pub fwmark: Option<u32>,
    /// `Table = off` : ne pas créer les routes des pairs.
    pub routes: bool,
    pub peers: Vec<Peer>,
    /// Directives reconnues mais sans équivalent, comme `PostUp`.
    pub ignored: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Peer {
    pub public_key: String,
    pub preshared_key: Secret,
    pub endpoint: String,
    pub allowed_ips: Vec<(IpAddr, u8)>,
    pub keepalive: Option<u16>,
}

impl Tunnel {
    /// Vrai si le tunnel capte tout le trafic d'une famille, d'un bloc ou en deux moitiés
    /// (`0.0.0.0/1, 128.0.0.0/1`).
    pub fn is_full(&self) -> bool {
        self.routes
            && self
                .peers
                .iter()
                .any(|peer| peer.allowed_ips.iter().any(|(_, prefix)| *prefix <= 1))
    }
}

enum Section {
    None,
    Interface,
    Peer,
}

/// Analyse un fichier. Les erreurs citent la ligne, jamais une clé.
pub fn parse(file_stem: &str, text: &str) -> Result<Tunnel, String> {
    check_interface(file_stem)
        .map_err(|reason| format!("{reason} Renommer le fichier (15 caractères au plus)."))?;
    let mut tunnel = Tunnel {
        interface: file_stem.into(),
        routes: true,
        ..Tunnel::default()
    };
    let mut section = Section::None;
    // Certains éditeurs ajoutent une marque d'ordre des octets.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let at = |reason: String| format!("Ligne {} : {reason}", index + 1);
        if line.eq_ignore_ascii_case("[interface]") {
            section = Section::Interface;
        } else if line.eq_ignore_ascii_case("[peer]") {
            section = Section::Peer;
            tunnel.peers.push(Peer::default());
        } else {
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| at("attendu « Clé = valeur ».".into()))?;
            let (key, value) = (key.trim(), value.trim());
            match section {
                Section::Interface => interface_key(&mut tunnel, key, value).map_err(at)?,
                Section::Peer => {
                    if let Some(peer) = tunnel.peers.last_mut() {
                        peer_key(peer, key, value).map_err(at)?;
                    }
                }
                Section::None => return Err(at("section [Interface] attendue.".into())),
            }
        }
    }
    if tunnel.private_key.is_empty() {
        return Err("La clé privée (PrivateKey) est absente.".into());
    }
    if tunnel.peers.is_empty() {
        return Err("Aucun pair ([Peer]) n'est défini.".into());
    }
    if tunnel.peers.iter().any(|peer| peer.public_key.is_empty()) {
        return Err("Un pair n'a pas de clé publique (PublicKey).".into());
    }
    Ok(tunnel)
}

fn interface_key(tunnel: &mut Tunnel, key: &str, value: &str) -> Result<(), String> {
    match key.to_ascii_lowercase().as_str() {
        "privatekey" => tunnel.private_key = Secret::new(check_key(key, value)?),
        "address" => tunnel.addresses.extend(networks(value)?),
        "dns" => {
            for item in items(value) {
                match item.parse() {
                    Ok(address) => tunnel.dns.push(address),
                    Err(_) => tunnel.search.push(item.into()),
                }
            }
        }
        "listenport" => tunnel.listen_port = Some(number(key, value)?),
        "mtu" => tunnel.mtu = Some(number(key, value)?),
        "fwmark" => {
            tunnel.fwmark = match value.strip_prefix("0x") {
                _ if value.eq_ignore_ascii_case("off") => None,
                Some(hex) => {
                    Some(u32::from_str_radix(hex, 16).map_err(|_| format!("{key} est invalide."))?)
                }
                None => Some(number(key, value)?),
            }
        }
        "table" if value.eq_ignore_ascii_case("off") => tunnel.routes = false,
        "table" if value.eq_ignore_ascii_case("auto") => {}
        "table" | "preup" | "postup" | "predown" | "postdown" | "saveconfig" => {
            if !tunnel.ignored.iter().any(|known| known == key) {
                tunnel.ignored.push(key.into());
            }
        }
        _ => return Err(format!("directive inconnue « {key} ».")),
    }
    Ok(())
}

fn peer_key(peer: &mut Peer, key: &str, value: &str) -> Result<(), String> {
    match key.to_ascii_lowercase().as_str() {
        "publickey" => peer.public_key = check_key(key, value)?,
        "presharedkey" => peer.preshared_key = Secret::new(check_key(key, value)?),
        "allowedips" => peer.allowed_ips.extend(networks(value)?),
        "endpoint" => {
            let valid = value
                .rsplit_once(':')
                .is_some_and(|(host, port)| !host.is_empty() && port.parse::<u16>().is_ok());
            if !valid {
                return Err("Endpoint attend « hôte:port ».".into());
            }
            peer.endpoint = value.into();
        }
        "persistentkeepalive" => {
            peer.keepalive = if value.eq_ignore_ascii_case("off") {
                None
            } else {
                Some(number(key, value)?)
            }
        }
        _ => return Err(format!("directive inconnue « {key} ».")),
    }
    Ok(())
}

fn items(value: &str) -> impl Iterator<Item = &str> {
    value.split(',').map(str::trim).filter(|v| !v.is_empty())
}

fn number<T: std::str::FromStr>(key: &str, value: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("{key} est invalide."))
}

/// Une adresse sans préfixe désigne un hôte seul, comme avec `wg-quick`.
fn networks(value: &str) -> Result<Vec<(IpAddr, u8)>, String> {
    items(value)
        .map(|item| {
            let (address, prefix) = match item.split_once('/') {
                Some((address, prefix)) => (address, Some(prefix)),
                None => (item, None),
            };
            let invalid = || format!("adresse invalide « {item} ».");
            let address: IpAddr = address.parse().map_err(|_| invalid())?;
            let max = if address.is_ipv4() { 32 } else { 128 };
            let prefix = match prefix {
                Some(prefix) => prefix.parse().map_err(|_| invalid())?,
                None => max,
            };
            if prefix > max {
                return Err(invalid());
            }
            Ok((address, prefix))
        })
        .collect()
}

/// Vérifie la forme d'une clé (32 octets en base64) sans jamais la citer.
fn check_key(name: &str, value: &str) -> Result<String, String> {
    let body = value.strip_suffix('=').unwrap_or_default();
    let valid = body.len() == 43
        && body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/');
    if valid {
        Ok(value.into())
    } else {
        Err(format!("{name} n'est pas une clé WireGuard."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

    fn sample() -> String {
        format!(
            "# exemple\n[Interface]\nPrivateKey = {KEY}\nAddress = 10.8.0.2/24, fd00::2\nDNS = 10.8.0.1, lan.example\nPostUp = true\nMTU=1420\n\n\
             [Peer]\nPublicKey = {KEY}\nAllowedIPs = 0.0.0.0/0, ::/0\nEndpoint = [2001:db8::1]:51820\nPersistentKeepalive = 25 # commentaire\n"
        )
    }

    #[test]
    fn fichier_complet() {
        let tunnel = parse("wg0", &sample()).expect("fichier valide");
        assert_eq!(tunnel.addresses.len(), 2);
        assert_eq!(tunnel.addresses[1].1, 128);
        assert_eq!(tunnel.search, ["lan.example"]);
        assert_eq!(tunnel.ignored, ["PostUp"]);
        assert_eq!(tunnel.mtu, Some(1420));
        assert_eq!(tunnel.peers[0].keepalive, Some(25));
        assert_eq!(tunnel.peers[0].endpoint, "[2001:db8::1]:51820");
        assert!(tunnel.is_full());
        let halves = sample().replace("0.0.0.0/0, ::/0", "0.0.0.0/1, 128.0.0.0/1");
        let tunnel = parse("wg0", &format!("\u{feff}{halves}")).expect("fichier valide");
        assert!(tunnel.is_full());
    }

    #[test]
    fn table_off_desactive_les_routes() {
        let text = sample().replace("PostUp = true", "Table = off");
        let tunnel = parse("wg0", &text).expect("fichier valide");
        assert!(!tunnel.routes && !tunnel.is_full());
    }

    #[test]
    fn erreurs_localisees_sans_fuite_de_cle() {
        let error = parse("wg0", "[Interface]\nPrivateKey = secret").expect_err("clé invalide");
        assert_eq!(error, "Ligne 2 : PrivateKey n'est pas une clé WireGuard.");
        assert!(parse("un-nom-beaucoup-trop-long", &sample()).is_err());
        assert!(parse("wg0", "PrivateKey = x").is_err());
        assert!(parse("wg0", &format!("[Interface]\nPrivateKey = {KEY}")).is_err());
        assert!(parse("wg0", "[Interface]\nAdress = 1.1.1.1").is_err());
    }
}
