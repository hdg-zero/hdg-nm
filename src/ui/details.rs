//! Panneau de détail de la ligne sélectionnée.

use ratatui::{
    layout::{Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Sparkline,
};

use super::{
    Painter, device_state,
    format::{ago, count, fit, link, rate},
};
use crate::{
    app::{Row, Traffic},
    model::{Connectivity, Device, IpInfo, Kind, Network, Phase, Profile},
};

const LABEL: u16 = 14;

type Entry = (&'static str, String);

pub(super) fn render(painter: &mut Painter<'_, '_>, area: Rect) {
    let t = painter.theme;
    let app = painter.app;
    let selected = app.selected();
    let title = match selected {
        Some(Row::Network(n)) => n.ssid.to_string(),
        Some(Row::Profile(p)) => p.name.clone(),
        Some(Row::Device(d)) => d.interface.clone(),
        None => String::new(),
    };
    let title = if title.is_empty() {
        Line::default()
    } else {
        Line::styled(
            format!(
                " {} ",
                fit(&title, usize::from(area.width.saturating_sub(6)))
            ),
            t.strong(),
        )
    };
    let inner = painter.panel(area, title).inner(Margin::new(1, 0));
    let Some(row) = selected else {
        return;
    };
    let (entries, interface) = match row {
        Row::Network(network) => network_entries(painter, network),
        Row::Profile(profile) => profile_entries(painter, profile),
        Row::Device(device) => (
            device_entries(device),
            Some(device).filter(|d| d.phase == Phase::Active),
        ),
    };
    let traffic = interface.and_then(|device| app.traffic(&device.interface));

    // Sur une fenêtre basse et large, le débit passe à droite des propriétés.
    let beside = traffic.is_some() && inner.height < 14 && inner.width >= 64;
    let (list, graph) = if beside {
        let [list, _, graph] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(2),
            Constraint::Length(28),
        ])
        .areas(inner);
        (list, Some(graph))
    } else if traffic.is_some() && inner.height >= 14 {
        let [list, graph] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(6)]).areas(inner);
        (list, Some(graph))
    } else {
        (inner, None)
    };
    for (index, (label, value)) in entries
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .take(usize::from(list.height))
        .enumerate()
    {
        let line = Rect {
            y: list.y + index as u16,
            height: 1,
            ..list
        };
        painter.line(line, Line::styled(label, t.faint()));
        let value_area = Rect {
            x: line.x + LABEL,
            width: line.width.saturating_sub(LABEL),
            ..line
        };
        let style = if label == "État" {
            state_style(painter, row)
        } else {
            t.text()
        };
        let value = fit(&value, usize::from(value_area.width));
        painter.line(value_area, Line::styled(value, style));
    }
    if let (Some(traffic), Some(graph)) = (traffic, graph) {
        render_traffic(painter, graph, traffic);
    }
}

fn state_style(painter: &Painter<'_, '_>, row: Row<'_>) -> Style {
    let t = painter.theme;
    let phase = match row {
        Row::Network(n) => n.phase,
        Row::Profile(p) => p.phase,
        Row::Device(d) => d.phase,
    };
    match phase {
        Phase::Active => Style::new().fg(t.success),
        Phase::Idle => t.muted(),
        _ => Style::new().fg(t.warning),
    }
}

fn render_traffic(painter: &mut Painter<'_, '_>, area: Rect, traffic: &Traffic) {
    let t = painter.theme;
    let half = area.height / 2;
    for (index, (glyph, label, series, color)) in [
        (t.glyphs.down, "Réception", &traffic.received, t.accent),
        (t.glyphs.up, "Envoi", &traffic.sent, t.success),
    ]
    .into_iter()
    .enumerate()
    {
        let area = Rect {
            y: area.y + index as u16 * half,
            height: half,
            ..area
        };
        let current = rate(series.back().copied().unwrap_or(0));
        let title = Line::from(vec![
            Span::styled(format!("{glyph} "), Style::new().fg(color)),
            Span::styled(format!("{label} "), t.faint()),
            Span::styled(current, t.text().add_modifier(Modifier::BOLD)),
        ]);
        painter.line(area, title);
        let chart = Rect {
            y: area.y + 1,
            height: area.height.saturating_sub(1).min(2),
            ..area
        };
        // Les mesures les plus récentes, calées à droite.
        let width = usize::from(chart.width);
        let skip = series.len().saturating_sub(width);
        let padding = width.saturating_sub(series.len());
        let data: Vec<u64> = std::iter::repeat_n(0, padding)
            .chain(series.iter().skip(skip).copied())
            .collect();
        painter.frame.render_widget(
            Sparkline::default()
                .data(&data)
                .style(Style::new().fg(color)),
            chart,
        );
    }
}

fn ip_entries(device: &Device) -> Vec<Entry> {
    let list = |values: &[String]| values.join(", ");
    let IpInfo {
        addresses,
        gateway,
        dns,
    } = &device.ip4;
    let mut servers = dns.clone();
    servers.extend(device.ip6.dns.iter().cloned());
    vec![
        ("IPv4", list(addresses)),
        ("Passerelle", gateway.clone()),
        ("IPv6", list(&device.ip6.addresses)),
        ("Passerelle 6", device.ip6.gateway.clone()),
        ("DNS", list(&servers)),
    ]
}

fn network_entries<'a>(
    painter: &Painter<'a, '_>,
    network: &Network,
) -> (Vec<Entry>, Option<&'a Device>) {
    let app = painter.app;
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
    let mut entries = vec![("État", state)];
    if let Some(device) = device {
        entries.extend(ip_entries(device));
        entries.push(("Débit", link(device.bitrate)));
    }
    let channel = network
        .channel()
        .map_or_else(String::new, |channel| format!(", canal {channel}"));
    entries.extend([
        ("Sécurité", network.security.label().into()),
        ("Signal", format!("{} %", network.strength)),
        ("Bande", format!("{}{channel}", network.band())),
    ]);
    if device.is_none() && network.max_bitrate > 0 {
        entries.push(("Débit max.", link(network.max_bitrate)));
    }
    entries.push(("BSSID", network.bssid.clone()));
    if network.access_points > 1 {
        entries.push(("Couverture", count(network.access_points, "borne")));
    }
    if let Some(profile) = profile {
        entries.push(("Automatique", yes_no(profile.autoconnect)));
        if network.phase == Phase::Idle {
            entries.push(("Utilisé", ago(app.now, profile.timestamp)));
        }
    }
    entries.push(("Interface", network.interface.clone()));
    (entries, device)
}

fn profile_entries<'a>(
    painter: &Painter<'a, '_>,
    profile: &Profile,
) -> (Vec<Entry>, Option<&'a Device>) {
    let app = painter.app;
    let device = app
        .snapshot
        .as_ref()
        .and_then(|s| {
            s.devices
                .iter()
                .find(|d| d.active.is_some() && d.active == profile.active)
        })
        .filter(|_| profile.phase == Phase::Active);
    let mut entries = vec![
        ("État", profile.phase.label().into()),
        ("Type", profile.kind.label().into()),
    ];
    if let Some(ssid) = &profile.ssid
        && ssid.to_string() != profile.name
    {
        entries.push(("Réseau", ssid.to_string()));
    }
    if let Some(device) = device {
        entries.extend(ip_entries(device));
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
    entries.extend([
        ("Interface", interface),
        ("Automatique", yes_no(profile.autoconnect)),
        ("Utilisé", ago(app.now, profile.timestamp)),
        ("UUID", profile.uuid.clone()),
    ]);
    (entries, device)
}

fn device_entries(device: &Device) -> Vec<Entry> {
    let state = if device.phase == Phase::Idle {
        device_state(device)
    } else {
        device.phase.label()
    };
    let mut entries = vec![
        ("État", state.into()),
        ("Type", device.kind.label().into()),
        ("Profil", device.connection.clone()),
    ];
    entries.extend(ip_entries(device));
    if device.bitrate > 0 && matches!(device.kind, Kind::Wifi | Kind::Ethernet) {
        entries.push(("Lien", link(device.bitrate)));
    }
    entries.push(("MAC", device.mac.clone()));
    if device.mtu > 0 {
        entries.push(("MTU", device.mtu.to_string()));
    }
    entries.push(("Pilote", device.driver.clone()));
    if device.primary {
        entries.push(("Route", "Par défaut".into()));
    }
    entries
}

fn yes_no(value: bool) -> String {
    if value { "Oui" } else { "Non" }.into()
}
