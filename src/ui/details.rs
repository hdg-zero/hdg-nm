//! Panneau de détail de la ligne sélectionnée.

use ratatui::{
    layout::{Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Sparkline,
};

use super::Painter;
use crate::{
    app::{
        Row, Traffic,
        facts::{self, Topic},
    },
    format::{fit, rate},
    model::Phase,
};

const LABEL: u16 = 14;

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
        Row::Network(network) => facts::network_facts(app, network),
        Row::Profile(profile) => facts::profile_facts(app, profile),
        Row::Device(device) => (
            facts::device_facts(device),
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
    for (index, (topic, label, value)) in entries
        .into_iter()
        .filter(|(_, _, value)| !value.is_empty())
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
        let style = if topic == Topic::State {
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
