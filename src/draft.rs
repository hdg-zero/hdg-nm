//! Brouillon d'un profil en cours d'édition : champs, valeurs et validation.
//!
//! Le brouillon ne contient que ce que l'éditeur sait présenter. La traduction vers les
//! réglages `NetworkManager` (`nm::settings`) n'écrit que les champs modifiés : tout ce que
//! l'éditeur ignore est conservé tel quel.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::model::{Id, Kind, Secret};

/// Champ de l'éditeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Name,
    Interface,
    Autoconnect,
    Priority,
    Metered,
    Ssid,
    Hidden,
    Security,
    Password,
    Eap,
    Identity,
    AnonymousIdentity,
    Phase2,
    CaCertificate,
    ServerDomain,
    Mac,
    Mtu,
    VlanParent,
    VlanId,
    Ip(Family, IpField),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    V4,
    V6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IpField {
    Method,
    Addresses,
    Gateway,
    Dns,
    Search,
    Routes,
    IgnoreAutoDns,
    NeverDefault,
}

/// Façon de saisir un champ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Text,
    Secret,
    Choice,
    Toggle,
}

macro_rules! choices {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident => $label:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub enum $name { $($(#[$vmeta])* $variant),+ }

        impl $name {
            const ALL: &[Self] = &[$(Self::$variant),+];

            pub fn label(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }
        }
    };
}

choices!(Metered {
    #[default]
    Auto => "Automatique",
    Yes => "Oui",
    No => "Non",
});

choices!(
    /// Protection d'un profil Wi-Fi.
    SecurityMode {
        #[default]
        Open => "Aucune",
        Owe => "OWE (chiffrée sans mot de passe)",
        Psk => "WPA2/WPA3 personnel",
        Sae => "WPA3 personnel uniquement",
        Enterprise => "WPA entreprise (802.1X)",
        /// Réglage que l'éditeur ne sait pas modifier, conservé tel quel.
        Other => "Spécifique (conservée)",
    }
);

choices!(Eap {
    #[default]
    Peap => "PEAP",
    Ttls => "TTLS",
});

choices!(Phase2 {
    #[default]
    Mschapv2 => "MSCHAPv2",
    Pap => "PAP",
    Gtc => "GTC",
});

choices!(IpMethod {
    #[default]
    Auto => "Automatique",
    Dhcp => "DHCP uniquement",
    Manual => "Manuelle",
    LinkLocal => "Lien local",
    Shared => "Partagée avec d'autres machines",
    Disabled => "Désactivée",
    Ignore => "Laissée au noyau",
});

impl SecurityMode {
    /// « Spécifique » n'est jamais proposée : on ne peut que la quitter.
    fn offered() -> Vec<Self> {
        let all = Self::ALL.iter().copied();
        all.filter(|mode| *mode != Self::Other).collect()
    }
}

impl IpMethod {
    fn available(family: Family) -> Vec<Self> {
        let hidden: &[Self] = match family {
            Family::V4 => &[Self::Dhcp, Self::Ignore],
            Family::V6 => &[],
        };
        Self::ALL
            .iter()
            .copied()
            .filter(|method| !hidden.contains(method))
            .collect()
    }
}

/// Réglages d'une famille d'adresses. Les listes sont séparées par des virgules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IpDraft {
    pub method: IpMethod,
    pub addresses: String,
    pub gateway: String,
    pub dns: String,
    pub search: String,
    pub routes: String,
    pub ignore_auto_dns: bool,
    pub never_default: bool,
}

/// Route statique saisie sous la forme `destination/préfixe [passerelle] [métrique]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub destination: IpAddr,
    pub prefix: u8,
    pub next_hop: Option<IpAddr>,
    pub metric: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    /// Profil modifié, ou `None` pour une création.
    pub id: Option<Id>,
    pub kind: Kind,
    pub name: String,
    pub interface: String,
    pub autoconnect: bool,
    pub priority: String,
    pub metered: Metered,
    pub ssid: String,
    pub hidden: bool,
    pub security: SecurityMode,
    /// Vide : mot de passe inchangé, ou demandé à la connexion.
    pub password: Secret,
    pub eap: Eap,
    pub identity: String,
    pub anonymous_identity: String,
    pub phase2: Phase2,
    pub ca_certificate: String,
    pub server_domain: String,
    pub mac: String,
    pub mtu: String,
    pub vlan_parent: String,
    pub vlan_id: String,
    pub ip4: IpDraft,
    pub ip6: IpDraft,
}

impl Draft {
    /// Nouveau profil avec des valeurs sûres pour sa famille.
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            autoconnect: true,
            security: if kind == Kind::Wifi {
                SecurityMode::Psk
            } else {
                SecurityMode::Open
            },
            ..Self::default()
        }
    }

    pub fn ip(&self, family: Family) -> &IpDraft {
        match family {
            Family::V4 => &self.ip4,
            Family::V6 => &self.ip6,
        }
    }

    fn ip_mut(&mut self, family: Family) -> &mut IpDraft {
        match family {
            Family::V4 => &mut self.ip4,
            Family::V6 => &mut self.ip6,
        }
    }

    /// Sections et champs visibles, selon la famille et les choix en cours.
    pub fn sections(&self) -> Vec<(&'static str, Vec<Field>)> {
        let mut sections = Vec::new();
        match self.kind {
            Kind::Wifi => {
                let mut fields = vec![Field::Ssid, Field::Hidden, Field::Security];
                match self.security {
                    SecurityMode::Psk | SecurityMode::Sae => fields.push(Field::Password),
                    SecurityMode::Enterprise => fields.extend([
                        Field::Eap,
                        Field::Phase2,
                        Field::Identity,
                        Field::Password,
                        Field::AnonymousIdentity,
                        Field::ServerDomain,
                        Field::CaCertificate,
                    ]),
                    SecurityMode::Open | SecurityMode::Owe | SecurityMode::Other => {}
                }
                sections.push(("Wi-Fi", fields));
            }
            Kind::Vlan => sections.push(("VLAN", vec![Field::VlanParent, Field::VlanId])),
            _ => {}
        }
        sections.push((
            "Général",
            vec![
                Field::Name,
                Field::Interface,
                Field::Autoconnect,
                Field::Priority,
                Field::Metered,
            ],
        ));
        for (title, family) in [("IPv4", Family::V4), ("IPv6", Family::V6)] {
            let mut fields = vec![IpField::Method];
            match self.ip(family).method {
                IpMethod::Manual => fields.extend([
                    IpField::Addresses,
                    IpField::Gateway,
                    IpField::Dns,
                    IpField::Search,
                    IpField::Routes,
                    IpField::NeverDefault,
                ]),
                IpMethod::Auto | IpMethod::Dhcp => fields.extend([
                    IpField::Addresses,
                    IpField::Dns,
                    IpField::IgnoreAutoDns,
                    IpField::Search,
                    IpField::Routes,
                    IpField::NeverDefault,
                ]),
                IpMethod::Shared => fields.push(IpField::Addresses),
                IpMethod::LinkLocal | IpMethod::Disabled | IpMethod::Ignore => {}
            }
            let fields = fields.into_iter().map(|f| Field::Ip(family, f)).collect();
            sections.push((title, fields));
        }
        if matches!(self.kind, Kind::Wifi | Kind::Ethernet) {
            sections.push(("Avancé", vec![Field::Mac, Field::Mtu]));
        }
        sections
    }

    pub fn fields(&self) -> Vec<Field> {
        self.sections().into_iter().flat_map(|(_, f)| f).collect()
    }

    /// Valeur affichée d'un champ.
    pub fn value(&self, field: Field) -> String {
        match field {
            Field::Metered => self.metered.label().into(),
            Field::Security => self.security.label().into(),
            Field::Eap => self.eap.label().into(),
            Field::Phase2 => self.phase2.label().into(),
            Field::Password => self.password.expose().into(),
            Field::Ip(family, IpField::Method) => self.ip(family).method.label().into(),
            _ => match self.toggle(field) {
                Some(true) => "Oui".into(),
                Some(false) => "Non".into(),
                None => self.text(field).cloned().unwrap_or_default(),
            },
        }
    }

    fn text(&self, field: Field) -> Option<&String> {
        // Une seule table associe champs et texte ; la lecture passe par une copie
        // immuable de la même correspondance.
        Some(match field {
            Field::Name => &self.name,
            Field::Interface => &self.interface,
            Field::Priority => &self.priority,
            Field::Ssid => &self.ssid,
            Field::Identity => &self.identity,
            Field::AnonymousIdentity => &self.anonymous_identity,
            Field::CaCertificate => &self.ca_certificate,
            Field::ServerDomain => &self.server_domain,
            Field::Mac => &self.mac,
            Field::Mtu => &self.mtu,
            Field::VlanParent => &self.vlan_parent,
            Field::VlanId => &self.vlan_id,
            Field::Ip(family, field) => {
                let ip = self.ip(family);
                match field {
                    IpField::Addresses => &ip.addresses,
                    IpField::Gateway => &ip.gateway,
                    IpField::Dns => &ip.dns,
                    IpField::Search => &ip.search,
                    IpField::Routes => &ip.routes,
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    pub fn toggle(&self, field: Field) -> Option<bool> {
        match field {
            Field::Autoconnect => Some(self.autoconnect),
            Field::Hidden => Some(self.hidden),
            Field::Ip(family, IpField::IgnoreAutoDns) => Some(self.ip(family).ignore_auto_dns),
            Field::Ip(family, IpField::NeverDefault) => Some(self.ip(family).never_default),
            _ => None,
        }
    }

    pub fn set_text(&mut self, field: Field, value: &str) {
        let value = value.to_owned();
        match field {
            Field::Password => self.password = Secret::new(value),
            Field::Name => self.name = value,
            Field::Interface => self.interface = value,
            Field::Priority => self.priority = value,
            Field::Ssid => self.ssid = value,
            Field::Identity => self.identity = value,
            Field::AnonymousIdentity => self.anonymous_identity = value,
            Field::CaCertificate => self.ca_certificate = value,
            Field::ServerDomain => self.server_domain = value,
            Field::Mac => self.mac = value,
            Field::Mtu => self.mtu = value,
            Field::VlanParent => self.vlan_parent = value,
            Field::VlanId => self.vlan_id = value,
            Field::Ip(family, field) => {
                let ip = self.ip_mut(family);
                match field {
                    IpField::Addresses => ip.addresses = value,
                    IpField::Gateway => ip.gateway = value,
                    IpField::Dns => ip.dns = value,
                    IpField::Search => ip.search = value,
                    IpField::Routes => ip.routes = value,
                    IpField::Method | IpField::IgnoreAutoDns | IpField::NeverDefault => {}
                }
            }
            _ => {}
        }
    }

    /// Choix proposés pour un champ, dans l'ordre d'affichage ; vide s'il n'en a pas.
    pub fn options(&self, field: Field) -> Vec<&'static str> {
        fn labels<T: Copy>(all: &[T], label: fn(T) -> &'static str) -> Vec<&'static str> {
            all.iter().map(|item| label(*item)).collect()
        }
        match field {
            Field::Metered => labels(Metered::ALL, Metered::label),
            Field::Security => labels(&SecurityMode::offered(), SecurityMode::label),
            Field::Eap => labels(Eap::ALL, Eap::label),
            Field::Phase2 => labels(Phase2::ALL, Phase2::label),
            Field::Ip(family, IpField::Method) => {
                labels(&IpMethod::available(family), IpMethod::label)
            }
            _ => Vec::new(),
        }
    }

    /// Retient un choix par son rang dans [`Self::options`]. Un rang inconnu est ignoré.
    pub fn choose(&mut self, field: Field, index: usize) {
        fn pick<T: Copy>(all: &[T], index: usize, current: &mut T) {
            if let Some(item) = all.get(index) {
                *current = *item;
            }
        }
        match field {
            Field::Metered => pick(Metered::ALL, index, &mut self.metered),
            Field::Security => pick(&SecurityMode::offered(), index, &mut self.security),
            Field::Eap => pick(Eap::ALL, index, &mut self.eap),
            Field::Phase2 => pick(Phase2::ALL, index, &mut self.phase2),
            Field::Ip(family, IpField::Method) => {
                let methods = IpMethod::available(family);
                pick(&methods, index, &mut self.ip_mut(family).method);
            }
            _ => {}
        }
    }

    /// Passe au choix suivant ou précédent, ou inverse un interrupteur.
    pub fn cycle(&mut self, field: Field, forward: bool) {
        match field {
            Field::Metered => self.metered = step(Metered::ALL, self.metered, forward),
            Field::Security => {
                self.security = step(&SecurityMode::offered(), self.security, forward);
            }
            Field::Eap => self.eap = step(Eap::ALL, self.eap, forward),
            Field::Phase2 => self.phase2 = step(Phase2::ALL, self.phase2, forward),
            Field::Autoconnect => self.autoconnect ^= true,
            Field::Hidden => self.hidden ^= true,
            Field::Ip(family, field) => {
                let ip = self.ip_mut(family);
                match field {
                    IpField::Method => {
                        ip.method = step(&IpMethod::available(family), ip.method, forward);
                    }
                    IpField::IgnoreAutoDns => ip.ignore_auto_dns ^= true,
                    IpField::NeverDefault => ip.never_default ^= true,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Vérifie les champs visibles ; renvoie le premier fautif et la raison.
    pub fn validate(&self) -> Result<(), (Field, String)> {
        for field in self.fields() {
            self.check(field).map_err(|reason| (field, reason))?;
        }
        Ok(())
    }

    fn check(&self, field: Field) -> Result<(), String> {
        let value = self.value(field);
        let value = value.trim();
        match field {
            Field::Name if value.is_empty() => Err("Un nom est requis.".into()),
            Field::Ssid if value.is_empty() => Err("Le nom du réseau est requis.".into()),
            // La longueur compte telle que saisie : un SSID peut finir par une espace.
            Field::Ssid if self.ssid.len() > 32 => {
                Err("Un nom de réseau ne dépasse pas 32 octets.".into())
            }
            Field::Interface | Field::VlanParent if !value.is_empty() => check_interface(value),
            Field::VlanParent => Err("L'interface parente est requise.".into()),
            Field::VlanId => match value.parse::<u16>() {
                Ok(1..=4094) => Ok(()),
                _ => Err("L'identifiant va de 1 à 4094.".into()),
            },
            Field::Priority if !value.is_empty() => match value.parse::<i32>() {
                Ok(-999..=999) => Ok(()),
                _ => Err("La priorité va de −999 à 999.".into()),
            },
            Field::Mtu if !value.is_empty() => match value.parse::<u32>() {
                Ok(0 | 576..=65_535) => Ok(()),
                _ => Err("La MTU va de 576 à 65535.".into()),
            },
            Field::Mac if !value.is_empty() => check_mac(value),
            Field::Password if !value.is_empty() => {
                if self.security == SecurityMode::Psk {
                    check_psk(self.password.expose())
                } else {
                    Ok(())
                }
            }
            Field::CaCertificate if !value.is_empty() && !value.starts_with('/') => {
                Err("Indiquer un chemin absolu.".into())
            }
            Field::Ip(family, field) => self.check_ip(family, field),
            _ => Ok(()),
        }
    }

    fn check_ip(&self, family: Family, field: IpField) -> Result<(), String> {
        let ip = self.ip(family);
        match field {
            IpField::Addresses => {
                let addresses = parse_addresses(family, &ip.addresses)?;
                if ip.method == IpMethod::Manual && addresses.is_empty() {
                    return Err("Une adresse est requise en mode manuel.".into());
                }
                if ip.method == IpMethod::Shared && addresses.len() > 1 {
                    return Err("Une seule adresse est possible en mode partagé.".into());
                }
                Ok(())
            }
            IpField::Gateway if !ip.gateway.trim().is_empty() => {
                parse_ip(family, ip.gateway.trim()).map(drop)
            }
            IpField::Dns => parse_dns(family, &ip.dns).map(drop),
            IpField::Routes => parse_routes(family, &ip.routes).map(drop),
            _ => Ok(()),
        }
    }
}

fn step<T: Copy + PartialEq>(all: &[T], current: T, forward: bool) -> T {
    let len = all.len();
    match all.iter().position(|item| *item == current) {
        Some(index) if forward => all[(index + 1) % len],
        Some(index) => all[(index + len - 1) % len],
        None => all[0],
    }
}

impl Field {
    pub fn input(self) -> Input {
        match self {
            Self::Password => Input::Secret,
            Self::Metered
            | Self::Security
            | Self::Eap
            | Self::Phase2
            | Self::Ip(_, IpField::Method) => Input::Choice,
            Self::Autoconnect
            | Self::Hidden
            | Self::Ip(_, IpField::IgnoreAutoDns | IpField::NeverDefault) => Input::Toggle,
            _ => Input::Text,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Nom du profil",
            Self::Interface => "Interface",
            Self::Autoconnect => "Connexion auto",
            Self::Priority => "Priorité",
            Self::Metered => "Connexion limitée",
            Self::Ssid => "Réseau (SSID)",
            Self::Hidden => "Réseau masqué",
            Self::Security => "Sécurité",
            Self::Password => "Mot de passe",
            Self::Eap => "Méthode EAP",
            Self::Identity => "Identifiant",
            Self::AnonymousIdentity => "Identité anonyme",
            Self::Phase2 => "Authentification",
            Self::CaCertificate => "Certificat CA",
            Self::ServerDomain => "Domaine du serveur",
            Self::Mac => "Adresse MAC",
            Self::Mtu => "MTU",
            Self::VlanParent => "Interface parente",
            Self::VlanId => "Identifiant VLAN",
            Self::Ip(_, IpField::Method) => "Configuration",
            Self::Ip(_, IpField::Addresses) => "Adresses",
            Self::Ip(_, IpField::Gateway) => "Passerelle",
            Self::Ip(_, IpField::Dns) => "Serveurs DNS",
            Self::Ip(_, IpField::Search) => "Domaines DNS",
            Self::Ip(_, IpField::Routes) => "Routes",
            Self::Ip(_, IpField::IgnoreAutoDns) => "Ignorer DNS reçus",
            Self::Ip(_, IpField::NeverDefault) => "Jamais par défaut",
        }
    }

    /// Aide affichée quand le champ est sélectionné.
    pub fn hint(self) -> &'static str {
        match self {
            Self::Name => "Nom affiché dans la liste des connexions.",
            Self::Interface => {
                "Limite le profil à une interface, par exemple wlan0. Vide : toutes."
            }
            Self::Autoconnect => "Active le profil dès que le réseau est disponible.",
            Self::Priority => "De −999 à 999 ; le profil le plus élevé est choisi en premier.",
            Self::Metered => "Signale aux applications un accès facturé au volume.",
            Self::Ssid => "Respecter la casse.",
            Self::Hidden => "À activer si le réseau ne diffuse pas son nom.",
            Self::Security => "Le mode WPA2/WPA3 convient à la plupart des box.",
            Self::Password => "Vide : inchangé, ou demandé à la connexion.",
            Self::Eap => "Méthode indiquée par l'établissement.",
            Self::Identity => "Par exemple prenom.nom@etablissement.fr.",
            Self::AnonymousIdentity => "Identité visible hors du tunnel chiffré. Facultatif.",
            Self::Phase2 => "Méthode utilisée à l'intérieur du tunnel.",
            Self::CaCertificate => "Chemin absolu du certificat qui signe le serveur.",
            Self::ServerDomain => {
                "Nom attendu du serveur, vérifié avec les autorités du système si aucun certificat n'est donné."
            }
            Self::Mac => "Adresse fixe, ou random, stable, permanent, preserve. Vide : par défaut.",
            Self::Mtu => "Vide : automatique.",
            Self::VlanParent => "Interface physique qui porte le VLAN, par exemple enp3s0.",
            Self::VlanId => "De 1 à 4094.",
            Self::Ip(_, IpField::Method) => "Automatique : adresse fournie par le réseau.",
            Self::Ip(Family::V4, IpField::Addresses) => {
                "Par exemple 192.168.1.10/24, séparées par des virgules."
            }
            Self::Ip(Family::V6, IpField::Addresses) => {
                "Par exemple 2001:db8::10/64, séparées par des virgules."
            }
            Self::Ip(_, IpField::Gateway) => "Laisser vide si le réseau n'a pas de sortie.",
            Self::Ip(Family::V4, IpField::Dns) => "Par exemple 9.9.9.9, 149.112.112.112.",
            Self::Ip(Family::V6, IpField::Dns) => "Par exemple 2620:fe::fe, 2620:fe::9.",
            Self::Ip(_, IpField::Search) => {
                "Domaines complétés automatiquement, séparés par des virgules."
            }
            Self::Ip(_, IpField::Routes) => {
                "destination/préfixe [passerelle] [métrique], séparées par des virgules."
            }
            Self::Ip(_, IpField::IgnoreAutoDns) => "N'utilise que les serveurs saisis ci-dessus.",
            Self::Ip(_, IpField::NeverDefault) => {
                "Réserve la connexion à ses propres destinations."
            }
        }
    }
}

/// Découpe une liste séparée par des virgules ou des points-virgules.
pub fn split_list(text: &str) -> impl Iterator<Item = &str> {
    text.split([',', ';'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
}

pub fn parse_ip(family: Family, text: &str) -> Result<IpAddr, String> {
    let parsed = match family {
        Family::V4 => text.parse::<Ipv4Addr>().map(IpAddr::V4).ok(),
        Family::V6 => text.parse::<Ipv6Addr>().map(IpAddr::V6).ok(),
    };
    parsed.ok_or_else(|| {
        let name = match family {
            Family::V4 => "IPv4",
            Family::V6 => "IPv6",
        };
        format!("« {text} » n'est pas une adresse {name}.")
    })
}

fn parse_network(family: Family, text: &str) -> Result<(IpAddr, u8), String> {
    let (address, prefix) = text
        .split_once('/')
        .ok_or_else(|| format!("Préfixe manquant : « {text}/24 » par exemple."))?;
    let address = parse_ip(family, address.trim())?;
    let max = if address.is_ipv4() { 32 } else { 128 };
    match prefix.trim().parse::<u8>() {
        Ok(prefix) if prefix <= max => Ok((address, prefix)),
        _ => Err(format!("Le préfixe de « {text} » va de 0 à {max}.")),
    }
}

pub fn parse_addresses(family: Family, text: &str) -> Result<Vec<(IpAddr, u8)>, String> {
    split_list(text)
        .map(|item| match parse_network(family, item)? {
            (_, 0) => Err(format!("Le préfixe de « {item} » ne peut pas être nul.")),
            network => Ok(network),
        })
        .collect()
}

/// Valide les serveurs DNS. Les formes `dns+tls://adresse` et `adresse#nom` de
/// `NetworkManager` (DNS sur TLS) sont acceptées.
pub fn parse_dns(family: Family, text: &str) -> Result<Vec<String>, String> {
    split_list(text)
        .map(|item| {
            let bare = item
                .strip_prefix("dns+tls://")
                .or_else(|| item.strip_prefix("dns+udp://"))
                .unwrap_or(item);
            let address = bare.split_once('#').map_or(bare, |(address, _)| address);
            // `[2001:db8::1]:853` ou `192.0.2.1:853` dans la forme URI.
            let address = if let Some(rest) = address.strip_prefix('[') {
                rest.split_once(']').map_or(rest, |(address, _)| address)
            } else if family == Family::V4 {
                address.split_once(':').map_or(address, |(a, _)| a)
            } else {
                address
            };
            parse_ip(family, address).map(|_| item.to_owned())
        })
        .collect()
}

pub fn parse_routes(family: Family, text: &str) -> Result<Vec<Route>, String> {
    split_list(text)
        .map(|item| {
            let mut parts = item.split_whitespace();
            let (destination, prefix) = parse_network(family, parts.next().unwrap_or_default())?;
            let mut route = Route {
                destination,
                prefix,
                next_hop: None,
                metric: None,
            };
            for part in parts {
                if let (Ok(metric), None) = (part.parse(), route.metric) {
                    route.metric = Some(metric);
                } else if route.next_hop.is_none() && route.metric.is_none() {
                    route.next_hop = Some(parse_ip(family, part)?);
                } else {
                    return Err(format!("Route incomprise : « {item} »."));
                }
            }
            Ok(route)
        })
        .collect()
}

/// Règles du noyau pour un nom d'interface.
pub fn check_interface(name: &str) -> Result<(), String> {
    let valid = (1..=15).contains(&name.len())
        && name != "."
        && name != ".."
        && !name
            .chars()
            .any(|c| c == '/' || c == ':' || c.is_whitespace() || c.is_control());
    if valid {
        Ok(())
    } else {
        Err(format!("« {name} » n'est pas un nom d'interface valide."))
    }
}

fn check_mac(value: &str) -> Result<(), String> {
    const KEYWORDS: [&str; 5] = ["preserve", "permanent", "random", "stable", "stable-ssid"];
    let bytes: Vec<_> = value.split(':').collect();
    let literal = bytes.len() == 6
        && bytes
            .iter()
            .all(|b| b.len() == 2 && b.chars().all(|c| c.is_ascii_hexdigit()));
    if literal || KEYWORDS.contains(&value) {
        Ok(())
    } else {
        Err("Attendu : 02:00:00:00:00:01, random, stable, permanent ou preserve.".into())
    }
}

/// Clé WPA : 8 à 63 octets, ou 64 chiffres hexadécimaux.
pub fn check_psk(password: &str) -> Result<(), String> {
    match password.len() {
        8..=63 => Ok(()),
        64 if password.bytes().all(|b| b.is_ascii_hexdigit()) => Ok(()),
        _ => Err("Une clé WPA compte de 8 à 63 caractères.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adresses() {
        assert_eq!(
            parse_addresses(Family::V4, "192.168.1.10/24, 10.0.0.1/8").map(|a| a.len()),
            Ok(2)
        );
        for invalid in [
            "192.168.1.10",
            "192.168.1.10/33",
            "192.168.1/24",
            "::1/64",
            "1.1.1.1/0",
        ] {
            assert!(parse_addresses(Family::V4, invalid).is_err(), "{invalid}");
        }
        assert!(parse_addresses(Family::V6, "2001:db8::1/64").is_ok());
        assert!(parse_addresses(Family::V6, "2001:db8::1/129").is_err());
    }

    #[test]
    fn dns_simples_et_chiffres() {
        for valid in [
            "9.9.9.9",
            "9.9.9.9#dns.quad9.net",
            "dns+tls://9.9.9.9",
            "dns+tls://9.9.9.9:853#dns.quad9.net",
        ] {
            assert!(parse_dns(Family::V4, valid).is_ok(), "{valid}");
        }
        for valid in ["2620:fe::fe", "dns+tls://[2620:fe::fe]:853"] {
            assert!(parse_dns(Family::V6, valid).is_ok(), "{valid}");
        }
        assert!(parse_dns(Family::V4, "dns.quad9.net").is_err());
    }

    #[test]
    fn routes() {
        let routes = parse_routes(
            Family::V4,
            "10.0.0.0/8 192.168.1.1 100, 172.16.0.0/12, 0.0.0.0/0 50",
        )
        .expect("routes valides");
        assert_eq!(routes[0].next_hop, Some(IpAddr::from([192, 168, 1, 1])));
        assert_eq!(routes[0].metric, Some(100));
        assert_eq!((routes[1].next_hop, routes[1].metric), (None, None));
        assert_eq!((routes[2].next_hop, routes[2].metric), (None, Some(50)));
        assert!(parse_routes(Family::V4, "10.0.0.0/8 1 2").is_err());
        assert!(parse_routes(Family::V4, "10.0.0.0/8 1.1.1.1 2.2.2.2").is_err());
    }

    #[test]
    fn champs_selon_les_choix() {
        let mut draft = Draft::new(Kind::Wifi);
        assert!(draft.fields().contains(&Field::Password));
        assert!(!draft.fields().contains(&Field::Identity));
        draft.security = SecurityMode::Enterprise;
        assert!(draft.fields().contains(&Field::Identity));
        let gateway = Field::Ip(Family::V4, IpField::Gateway);
        assert!(!draft.fields().contains(&gateway));
        draft.ip4.method = IpMethod::Manual;
        assert!(draft.fields().contains(&gateway));
    }

    #[test]
    fn validation_situe_l_erreur() {
        let mut draft = Draft::new(Kind::Wifi);
        draft.ssid = "Maison".into();
        draft.name = "Maison".into();
        assert_eq!(draft.validate(), Ok(()));
        draft.password = Secret::new("court");
        assert_eq!(draft.validate().map_err(|(f, _)| f), Err(Field::Password));
        draft.password = Secret::new("assez long");
        draft.ip4.method = IpMethod::Manual;
        assert_eq!(
            draft.validate().map_err(|(f, _)| f),
            Err(Field::Ip(Family::V4, IpField::Addresses))
        );
    }

    #[test]
    fn securite_specifique_jamais_proposee() {
        let mut draft = Draft::new(Kind::Wifi);
        for _ in 0..12 {
            draft.cycle(Field::Security, true);
            assert_ne!(draft.security, SecurityMode::Other);
        }
    }

    #[test]
    fn ipv4_sans_methode_reservee_a_ipv6() {
        let mut draft = Draft::new(Kind::Ethernet);
        for _ in 0..12 {
            draft.cycle(Field::Ip(Family::V4, IpField::Method), false);
            assert!(!matches!(
                draft.ip4.method,
                IpMethod::Dhcp | IpMethod::Ignore
            ));
        }
    }

    #[test]
    fn chaque_choix_propose_se_retient() {
        let mut draft = Draft::new(Kind::Wifi);
        draft.security = SecurityMode::Enterprise;
        for field in draft.fields() {
            let options = draft.options(field);
            assert_eq!(options.is_empty(), field.input() != Input::Choice);
            for (index, label) in options.into_iter().enumerate() {
                let mut draft = draft.clone();
                draft.choose(field, index);
                assert_eq!(draft.value(field), label);
            }
            let before = draft.clone();
            draft.choose(field, 99);
            assert_eq!(draft, before);
        }
    }

    #[test]
    fn chaque_champ_texte_se_relit() {
        let mut draft = Draft::new(Kind::Wifi);
        draft.security = SecurityMode::Enterprise;
        draft.ip4.method = IpMethod::Manual;
        for field in draft.fields() {
            if matches!(field.input(), Input::Text | Input::Secret) {
                draft.set_text(field, "x");
                assert_eq!(draft.value(field), "x", "{field:?}");
            }
        }
    }
}
