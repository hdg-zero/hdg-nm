//! Propriétés d'une ligne, communes à la fenêtre et au mode texte.

use super::App;
use crate::{
    format::{ago, count, link},
    model::{Connectivity, Device, IpInfo, Kind, Network, Phase, Profile},
};

/// Sujet d'une propriété : la fenêtre s'en sert pour les regrouper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Topic {
    State,
    Address,
    Radio,
    Profile,
    Hardware,
    /// Réglage que la fenêtre présente autrement.
    Setting,
}

pub(crate) type Fact = (Topic, &'static str, String);

fn ip_facts(device: &Device) -> Vec<Fact> {
    let list = |values: &[String]| values.join(", ");
    let IpInfo {
        addresses,
        gateway,
        dns,
    } = &device.ip4;
    let mut servers = dns.clone();
    servers.extend(device.ip6.dns.iter().cloned());
    vec![
        (Topic::Address, "IPv4", list(addresses)),
        (Topic::Address, "Passerelle", gateway.clone()),
        (Topic::Address, "IPv6", list(&device.ip6.addresses)),
        (Topic::Address, "Passerelle 6", device.ip6.gateway.clone()),
        (Topic::Address, "DNS", list(&servers)),
    ]
}

pub(crate) fn network_facts<'a>(
    app: &'a App,
    network: &Network,
) -> (Vec<Fact>, Option<&'a Device>) {
    let snapshot = app.snapshot.as_ref();
    let profile = snapshot.and_then(|s| s.profile(network.profile.as_ref()?));
    let device = snapshot
        .and_then(|s| s.devices.iter().find(|d| d.id == network.device))
        .filter(|_| network.phase == Phase::Active);
    let state = match (network.phase, snapshot.map(|s| s.connectivity)) {
        (Phase::Active, Some(Connectivity::Portal))
            if device.is_some_and(|device| device.primary) =>
        {
            "Connecté, portail captif à valider".into()
        }
        (Phase::Idle, _) if profile.is_some() => "Enregistré".into(),
        (Phase::Idle, _) => "Disponible".into(),
        (phase, _) => phase.label().to_owned(),
    };
    let mut facts = vec![(Topic::State, "État", state)];
    if let Some(device) = device {
        facts.extend(ip_facts(device));
        facts.push((Topic::Radio, "Débit", link(device.bitrate)));
    }
    let channel = network
        .channel()
        .map_or_else(String::new, |channel| format!(", canal {channel}"));
    facts.extend([
        (Topic::Radio, "Sécurité", network.security.label().into()),
        (Topic::Radio, "Signal", format!("{} %", network.strength)),
        (
            Topic::Radio,
            "Bande",
            format!("{}{channel}", network.band()),
        ),
    ]);
    if device.is_none() && network.max_bitrate > 0 {
        facts.push((Topic::Radio, "Débit max.", link(network.max_bitrate)));
    }
    facts.push((Topic::Radio, "BSSID", network.bssid.clone()));
    if network.access_points > 1 {
        facts.push((
            Topic::Radio,
            "Couverture",
            count(network.access_points, "borne"),
        ));
    }
    if let Some(profile) = profile {
        facts.push((Topic::Setting, "Automatique", yes_no(profile.autoconnect)));
        if network.phase == Phase::Idle {
            facts.push((Topic::Profile, "Utilisé", ago(app.now, profile.timestamp)));
        }
    }
    facts.push((Topic::Profile, "Interface", network.interface.clone()));
    (facts, device)
}

pub(crate) fn profile_facts<'a>(
    app: &'a App,
    profile: &Profile,
) -> (Vec<Fact>, Option<&'a Device>) {
    let device = app
        .snapshot
        .as_ref()
        .and_then(|s| {
            s.devices
                .iter()
                .find(|d| d.active.is_some() && d.active == profile.active)
        })
        .filter(|_| profile.phase == Phase::Active);
    let mut facts = vec![
        (Topic::State, "État", profile.phase.label().into()),
        (Topic::Profile, "Type", profile.kind.label().into()),
    ];
    if let Some(ssid) = &profile.ssid
        && ssid.to_string() != profile.name
    {
        facts.push((Topic::Profile, "Réseau", ssid.to_string()));
    }
    if let Some(device) = device {
        facts.extend(ip_facts(device));
    }
    let interface = if profile.devices.is_empty() {
        if profile.interface.is_empty() {
            "Toutes".into()
        } else {
            profile.interface.clone()
        }
    } else {
        profile.devices.join(", ")
    };
    facts.extend([
        (Topic::Profile, "Interface", interface),
        (Topic::Setting, "Automatique", yes_no(profile.autoconnect)),
        (Topic::Profile, "Utilisé", ago(app.now, profile.timestamp)),
        (Topic::Profile, "UUID", profile.uuid.clone()),
    ]);
    (facts, device)
}

pub(crate) fn device_facts(device: &Device) -> Vec<Fact> {
    let mut facts = vec![
        (Topic::State, "État", device.state().into()),
        (Topic::Profile, "Type", device.kind.label().into()),
        (Topic::Profile, "Profil", device.connection.clone()),
    ];
    facts.extend(ip_facts(device));
    if device.bitrate > 0 && matches!(device.kind, Kind::Wifi | Kind::Ethernet) {
        facts.push((Topic::Hardware, "Lien", link(device.bitrate)));
    }
    facts.push((Topic::Hardware, "MAC", device.mac.clone()));
    if device.mtu > 0 {
        facts.push((Topic::Hardware, "MTU", device.mtu.to_string()));
    }
    facts.push((Topic::Hardware, "Pilote", device.driver.clone()));
    if device.primary {
        facts.push((Topic::Hardware, "Route", "Par défaut".into()));
    }
    facts
}

fn yes_no(value: bool) -> String {
    if value { "Oui" } else { "Non" }.into()
}
