//! Rendu : fonction pure de l'état vers une grille de cellules.

// Toutes les largeurs et hauteurs viennent de l'écran ou de textes courts : elles tiennent
// dans un u16.
#![allow(clippy::cast_possible_truncation)]
// `Line` se construit sur place à chaque appel : la passer par valeur allège les appels.
#![allow(clippy::needless_pass_by_value)]

mod details;
mod dialogs;
mod format;
pub mod theme;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, BorderType, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
    },
};
use unicode_width::UnicodeWidthStr;

use crate::{
    app::{
        App, Drawn, Hit, Row, Target, View,
        keymap::{Action, BINDINGS},
    },
    message::Level,
    model::{Connectivity, Device, Kind, Network, Phase, Profile},
};
use format::fit;
use theme::Theme;

/// Largeur à partir de laquelle le détail passe à droite de la liste.
const WIDE: u16 = 96;
const MIN_WIDTH: u16 = 40;
const MIN_HEIGHT: u16 = 10;

/// Contexte de dessin : accumule les zones cliquables.
struct Painter<'a, 'f> {
    frame: &'a mut Frame<'f>,
    app: &'a App,
    theme: &'a Theme,
    drawn: Drawn,
}

/// Dessine l'interface et renvoie ce que l'état doit en retenir.
pub fn render(frame: &mut Frame<'_>, app: &App, theme: &Theme) -> Drawn {
    let area = frame.area();
    let mut painter = Painter {
        frame,
        app,
        theme,
        drawn: Drawn::default(),
    };
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let text = format!("Fenêtre trop petite\n({MIN_WIDTH} × {MIN_HEIGHT} au moins)");
        painter
            .frame
            .render_widget(Paragraph::new(text).centered().style(theme.muted()), area);
        return Drawn::default();
    }
    painter.screen(area);
    painter.drawn
}

impl Painter<'_, '_> {
    fn hit(&mut self, area: Rect, target: Target) {
        self.drawn.hits.push(Hit { area, target });
    }

    fn line(&mut self, area: Rect, line: Line<'_>) {
        if area.height > 0 {
            self.frame
                .buffer_mut()
                .set_line(area.x, area.y, &line, area.width);
        }
    }

    fn screen(&mut self, area: Rect) {
        let notice = self.notice_height(area.width);
        let [header, body, status, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(notice),
            Constraint::Length(1),
        ])
        .areas(area);
        self.header(header);
        self.body(body);
        self.notice(status);
        self.footer(footer);
        dialogs::render(self, area);
    }

    // --- En-tête -----------------------------------------------------------------------

    fn header(&mut self, area: Rect) {
        let t = self.theme;
        let mut x = area.x + 1;
        if area.width >= 70 {
            let brand = format!("{} hdg-nm", t.glyphs.brand);
            let width = brand.width() as u16;
            self.line(
                Rect { x, ..area },
                Line::styled(brand, t.accent().add_modifier(Modifier::BOLD)),
            );
            x += width + 3;
        }
        for (index, view) in View::ALL.into_iter().enumerate() {
            let active = view == self.app.view;
            let line = Line::from(vec![
                Span::styled(
                    format!("{} ", index + 1),
                    if active { t.accent() } else { t.faint() },
                ),
                Span::styled(
                    view.label(),
                    if active {
                        t.strong().add_modifier(Modifier::UNDERLINED)
                    } else {
                        t.muted()
                    },
                ),
            ]);
            let tab = Rect {
                x,
                width: line.width() as u16,
                ..area
            };
            self.line(tab, line);
            self.hit(tab, Target::View(view));
            x += tab.width + 3;
        }
        let status = self.connectivity();
        let width = status.width() as u16 + 1;
        // Le statut cède la place aux onglets sur une fenêtre étroite.
        if x + width <= area.right() {
            self.line(
                Rect {
                    x: area.right() - width,
                    width,
                    ..area
                },
                status,
            );
        }
    }

    fn connectivity(&self) -> Line<'static> {
        let t = self.theme;
        let Some(snapshot) = &self.app.snapshot else {
            return Line::default();
        };
        if !snapshot.networking {
            return Line::styled(format!("{} Réseau désactivé", t.glyphs.offline), t.muted());
        }
        let (glyph, color) = match snapshot.connectivity {
            Connectivity::Full => (t.glyphs.online, t.success),
            Connectivity::Portal | Connectivity::Limited => (t.glyphs.warning, t.warning),
            Connectivity::None => (t.glyphs.offline, t.danger),
            Connectivity::Unknown => (t.glyphs.offline, t.faint),
        };
        let mut spans = vec![
            Span::styled(format!("{glyph} "), Style::new().fg(color)),
            Span::styled(snapshot.connectivity.label(), t.muted()),
        ];
        if let Some(device) = snapshot.primary().filter(|_| self.frame.area().width >= 80) {
            spans.push(Span::styled(
                format!("  {}", fit(&device.connection, 24)),
                t.text(),
            ));
        }
        Line::from(spans)
    }

    // --- Corps -------------------------------------------------------------------------

    fn body(&mut self, area: Rect) {
        let wide = area.width >= WIDE;
        let (list, details) = if wide {
            let [list, details] =
                Layout::horizontal([Constraint::Fill(1), Constraint::Length(40)]).areas(area);
            (list, Some(details))
        } else if area.height >= 20 {
            let [list, details] =
                Layout::vertical([Constraint::Fill(1), Constraint::Length(11)]).areas(area);
            (list, Some(details))
        } else {
            (area, None)
        };
        self.list(list);
        if let Some(area) = details {
            details::render(self, area);
        }
    }

    fn panel(&mut self, area: Rect, title: Line<'static>) -> Rect {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(self.theme.rim))
            .title(title);
        let inner = block.inner(area);
        self.frame.render_widget(block, area);
        inner
    }

    fn list(&mut self, area: Rect) {
        let t = self.theme;
        let app = self.app;
        let rows = app.rows();
        let total = app.snapshot.as_ref().map_or(0, |s| match app.view {
            View::Wifi => s.networks.len(),
            View::Connections => s.profiles.len(),
            View::Devices => s.devices.len(),
        });
        let mut title = vec![Span::styled(
            format!(" {} ", app.view.label()),
            t.accent().add_modifier(Modifier::BOLD),
        )];
        if app.filtering || !app.filter.is_empty() {
            title.push(Span::styled(format!("/{}", app.filter.text()), t.strong()));
            if app.filtering {
                title.push(Span::styled("▏", t.accent()));
            }
            title.push(Span::styled(format!(" {}/{total} ", rows.len()), t.faint()));
        } else if total > 0 {
            title.push(Span::styled(format!("{total} "), t.faint()));
        }
        if app.scanning && app.view == View::Wifi {
            title.push(Span::styled(
                format!("{} recherche ", self.spinner()),
                t.muted(),
            ));
        }
        let inner = self.panel(area, Line::from(title));
        if rows.is_empty() {
            self.empty(inner, total);
            return;
        }
        let selected = app.selected_index();
        let height = usize::from(inner.height);
        let offset = scroll_offset(selected, rows.len(), height);
        for (line, (index, row)) in rows
            .iter()
            .enumerate()
            .skip(offset)
            .take(height)
            .enumerate()
        {
            let area = Rect {
                y: inner.y + line as u16,
                height: 1,
                ..inner
            };
            let focused = index == selected;
            if focused {
                self.frame.buffer_mut().set_style(area, t.lens());
                self.line(area, Line::styled("▌", t.accent()));
            }
            let content = area.inner(Margin::new(1, 0));
            match row {
                Row::Network(network) => self.network(content, network, focused),
                Row::Profile(profile) => self.profile(content, profile, focused),
                Row::Device(device) => self.device(content, device, focused),
            }
            self.hit(area, Target::Row(index));
        }
        self.scrollbar(area, rows.len(), height, offset);
    }

    /// Barre de défilement posée sur le bord droit d'un cadre.
    fn scrollbar(&mut self, frame: Rect, total: usize, height: usize, offset: usize) {
        if total <= height {
            return;
        }
        let mut state = ScrollbarState::new(total - height + 1)
            .viewport_content_length(height)
            .position(offset);
        self.frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(None)
                .end_symbol(None)
                .track_symbol(None)
                .thumb_symbol("┃")
                .thumb_style(self.theme.faint()),
            frame.inner(Margin::new(0, 1)),
            &mut state,
        );
    }

    fn empty(&mut self, area: Rect, total: usize) {
        let app = self.app;
        let (title, hint) = match &app.snapshot {
            None => match &app.unavailable {
                Some(reason) => (
                    "NetworkManager est injoignable".to_owned(),
                    format!("{reason}\n\nReprise automatique dès que le service répond."),
                ),
                None => ("Lecture de l'état du réseau…".into(), String::new()),
            },
            Some(_) if total > 0 => (
                "Aucun résultat".into(),
                "Échap efface le filtre.".to_owned(),
            ),
            Some(s) if app.view == View::Wifi => {
                if !s.has_wifi() {
                    ("Aucune carte Wi-Fi".into(), String::new())
                } else if !s.wifi_hardware {
                    (
                        "Wi-Fi coupé par le matériel".into(),
                        "Vérifier l'interrupteur ou le mode avion.".into(),
                    )
                } else if !s.wifi_enabled {
                    ("Wi-Fi éteint".into(), "Presser w pour l'allumer.".into())
                } else {
                    (
                        "Aucun réseau à portée".into(),
                        "Presser r pour relancer la recherche.".into(),
                    )
                }
            }
            Some(_) if app.view == View::Connections => (
                "Aucun profil enregistré".into(),
                "Presser n pour en créer un.".into(),
            ),
            Some(_) => ("Aucun appareil réseau".into(), String::new()),
        };
        let mut lines = vec![Line::styled(title, self.theme.text())];
        lines.extend(
            hint.lines()
                .map(|line| Line::styled(line.to_owned(), self.theme.muted())),
        );
        let height = (lines.len() as u16 + 1).min(area.height);
        let area = Rect {
            y: area.y + (area.height - height) / 3,
            height,
            ..area
        }
        .inner(Margin::new(2, 0));
        self.frame.render_widget(
            Paragraph::new(lines).centered().wrap(Wrap { trim: true }),
            area,
        );
    }

    fn spinner(&self) -> &'static str {
        let frames = self.theme.glyphs.spinner;
        frames[(self.app.now / 120) as usize % frames.len()]
    }

    /// Colonne d'état commune : animation, coche ou rien.
    fn phase(&self, phase: Phase) -> Span<'static> {
        let t = self.theme;
        match phase {
            Phase::Idle => Span::raw(""),
            Phase::Active => Span::styled(
                format!("{} {}", t.glyphs.active, phase.label()),
                Style::new().fg(t.success),
            ),
            _ => Span::styled(
                format!("{} {}", self.spinner(), phase.label()),
                Style::new().fg(t.warning),
            ),
        }
    }

    fn name_style(&self, phase: Phase, focused: bool) -> Style {
        if phase == Phase::Active || focused {
            self.theme.strong()
        } else {
            self.theme.text()
        }
    }

    fn network(&mut self, area: Rect, network: &Network, focused: bool) {
        let t = self.theme;
        let narrow = area.width < 58;
        let [icon, name, state, security, band, signal] = Layout::horizontal([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(if narrow { 2 } else { 17 }),
            Constraint::Length(9),
            Constraint::Length(if narrow { 0 } else { 8 }),
            Constraint::Length(6),
        ])
        .areas(area);
        let color = if network.phase == Phase::Active {
            t.success
        } else {
            signal_color(t, network.strength)
        };
        self.line(
            icon,
            Line::styled(
                t.glyphs.signal[usize::from(network.bars())],
                Style::new().fg(color),
            ),
        );
        let ssid = network.ssid.to_string();
        self.line(
            name,
            Line::styled(
                fit(&ssid, usize::from(name.width.saturating_sub(1))),
                self.name_style(network.phase, focused),
            ),
        );
        let span = if network.phase == Phase::Idle {
            match &network.profile {
                Some(_) if narrow => Span::styled(t.glyphs.saved, t.accent()),
                Some(_) => Span::styled(format!("{} Enregistré", t.glyphs.saved), t.accent()),
                None => Span::raw(""),
            }
        } else {
            self.phase(network.phase)
        };
        self.line(
            Rect {
                width: state.width.saturating_sub(1),
                ..state
            },
            Line::from(span),
        );
        let open = !network.security.needs_password()
            && network.security != crate::model::Security::Enterprise;
        let lock = if open { " " } else { t.glyphs.locked };
        self.line(
            security,
            Line::styled(format!("{lock} {}", network.security.label()), t.muted()),
        );
        self.line(band, Line::styled(network.band(), t.muted()));
        self.line(
            signal,
            Line::styled(
                format!("{:>3} %", network.strength),
                Style::new().fg(signal_color(t, network.strength)),
            ),
        );
    }

    fn kind_glyph(&self, kind: Kind) -> &'static str {
        let g = &self.theme.glyphs;
        match kind {
            Kind::Wifi => g.signal[4],
            Kind::Ethernet => g.ethernet,
            Kind::Vpn | Kind::WireGuard => g.vpn,
            _ => g.other,
        }
    }

    fn profile(&mut self, area: Rect, profile: &Profile, focused: bool) {
        let t = self.theme;
        let narrow = area.width < 58;
        let [icon, name, state, kind, auto] = Layout::horizontal([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(if narrow { 2 } else { 17 }),
            Constraint::Length(11),
            Constraint::Length(if narrow { 0 } else { 6 }),
        ])
        .areas(area);
        let color = if profile.phase == Phase::Active {
            t.success
        } else {
            t.muted
        };
        self.line(
            icon,
            Line::styled(self.kind_glyph(profile.kind), Style::new().fg(color)),
        );
        self.line(
            name,
            Line::styled(
                fit(&profile.name, usize::from(name.width.saturating_sub(1))),
                self.name_style(profile.phase, focused),
            ),
        );
        self.line(
            Rect {
                width: state.width.saturating_sub(1),
                ..state
            },
            Line::from(self.phase(profile.phase)),
        );
        self.line(kind, Line::styled(profile.kind.label(), t.muted()));
        if !profile.autoconnect {
            self.line(auto, Line::styled("Manuel", t.faint()));
        }
    }

    fn device(&mut self, area: Rect, device: &Device, focused: bool) {
        let t = self.theme;
        let narrow = area.width < 58;
        let [icon, name, state, connection] = Layout::horizontal([
            Constraint::Length(3),
            Constraint::Length(17),
            Constraint::Length(if narrow { 2 } else { 17 }),
            Constraint::Fill(1),
        ])
        .areas(area);
        let color = match device.phase {
            Phase::Active => t.success,
            _ if device.managed => t.muted,
            _ => t.faint,
        };
        self.line(
            icon,
            Line::styled(self.kind_glyph(device.kind), Style::new().fg(color)),
        );
        let style = if device.managed {
            self.name_style(device.phase, focused)
        } else {
            t.faint()
        };
        self.line(name, Line::styled(device.interface.clone(), style));
        let state_line = if device.phase == Phase::Idle {
            Line::styled(if narrow { "" } else { device_state(device) }, t.faint())
        } else {
            Line::from(self.phase(device.phase))
        };
        self.line(
            Rect {
                width: state.width.saturating_sub(1),
                ..state
            },
            state_line,
        );
        self.line(
            connection,
            Line::styled(
                fit(&device.connection, usize::from(connection.width)),
                t.muted(),
            ),
        );
    }

    // --- Bas d'écran -------------------------------------------------------------------

    fn notice_height(&self, width: u16) -> u16 {
        self.app.notice.as_ref().map_or(0, |notice| {
            let columns = usize::from(width.saturating_sub(4)).max(1);
            notice.text.width().div_ceil(columns).clamp(1, 3) as u16
        })
    }

    fn notice(&mut self, area: Rect) {
        let t = self.theme;
        let Some(notice) = &self.app.notice else {
            return;
        };
        let (glyph, color) = match notice.level {
            Level::Info => (t.glyphs.brand, t.accent),
            Level::Success => (t.glyphs.active, t.success),
            Level::Error => (t.glyphs.warning, t.danger),
        };
        let area = area.inner(Margin::new(1, 0));
        self.line(area, Line::styled(glyph, Style::new().fg(color)));
        self.frame.render_widget(
            Paragraph::new(notice.text.as_str())
                .style(Style::new().fg(if notice.level == Level::Error {
                    t.danger
                } else {
                    t.text
                }))
                .wrap(Wrap { trim: true }),
            Rect {
                x: area.x + 2,
                width: area.width.saturating_sub(2),
                ..area
            },
        );
    }

    fn footer(&mut self, area: Rect) {
        if self.app.filtering {
            let hints = [("⏎", "Valider"), ("Échap", "Effacer"), ("↓ ↑", "Parcourir")];
            self.hints(area, &hints.map(|(k, l)| (k, l, None)));
            return;
        }
        let up = match self.app.selected() {
            Some(Row::Network(n)) => n.phase.is_up(),
            Some(Row::Profile(p)) => p.phase.is_up(),
            Some(Row::Device(d)) => d.phase.is_up(),
            None => false,
        };
        let known = match self.app.selected() {
            Some(Row::Network(n)) => n.profile.is_some(),
            _ => true,
        };
        let hints: Vec<_> = BINDINGS
            .iter()
            .filter(|b| !b.short.is_empty() && b.applies_to(self.app.view))
            .filter(|b| known || !matches!(b.action, Action::Edit | Action::Delete | Action::Share))
            .map(|b| {
                let label = match b.action {
                    Action::Activate if up => "Déconnecter",
                    Action::Delete if self.app.view == View::Connections => "Supprimer",
                    _ => b.short,
                };
                (b.shown, label, Some(Target::Action(b.action)))
            })
            .collect();
        // L'aide et la sortie restent visibles : les autres rappels cèdent la place.
        let width = |hints: &[(&str, &str, Option<Target>)]| {
            hints
                .iter()
                .map(|(key, label, _)| key.width() + label.width() + 3)
                .sum::<usize>()
        };
        let mut shown = hints;
        while width(&shown) > usize::from(area.width) && shown.len() > 3 {
            shown.remove(shown.len() - 3);
        }
        self.hints(area, &shown);
    }

    fn hints(&mut self, area: Rect, hints: &[(&str, &str, Option<Target>)]) {
        let t = self.theme;
        let mut x = area.x + 1;
        for (key, label, target) in hints {
            let line = Line::from(vec![
                Span::styled((*key).to_owned(), t.accent().add_modifier(Modifier::BOLD)),
                Span::styled(format!(" {label}"), t.muted()),
            ]);
            let width = line.width() as u16;
            if x + width > area.right() {
                break;
            }
            let zone = Rect { x, width, ..area };
            self.line(zone, line);
            if let Some(target) = target {
                self.hit(zone, *target);
            }
            x += width + 2;
        }
    }
}

fn device_state(device: &Device) -> &'static str {
    if !device.managed {
        "Non géré"
    } else if !device.available {
        match device.kind {
            Kind::Ethernet => "Câble débranché",
            _ => "Indisponible",
        }
    } else {
        "Déconnecté"
    }
}

fn signal_color(theme: &Theme, strength: u8) -> Color {
    match strength {
        0..=39 => theme.danger,
        40..=59 => theme.warning,
        _ => theme.muted,
    }
}

/// Décalage qui garde la sélection visible, avec deux lignes de contexte.
fn scroll_offset(selected: usize, total: usize, height: usize) -> usize {
    let context = 2.min(height.saturating_sub(1) / 2);
    (selected + context + 1)
        .saturating_sub(height)
        .min(total.saturating_sub(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defilement_garde_la_selection_visible() {
        for total in [1, 5, 10, 50] {
            for height in [1, 3, 10] {
                for selected in 0..total {
                    let offset = scroll_offset(selected, total, height);
                    assert!(
                        (offset..offset + height).contains(&selected),
                        "{selected} hors de {offset}+{height} sur {total}"
                    );
                }
            }
        }
    }
}
