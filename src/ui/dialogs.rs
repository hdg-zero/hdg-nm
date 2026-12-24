//! Rendu des fenêtres modales.

use ratatui::{
    layout::{Constraint, Flex, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Padding, Paragraph, Wrap},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use super::{Painter, scroll_offset};
use crate::{
    app::{
        Target,
        dialog::{Confirm, Dialog, Editor, Menu, Prompt, Share},
        keymap::{BINDINGS, DIALOG_KEYS},
    },
    draft::Input,
    format::fit,
    input::TextInput,
    share::Matrix,
};

const FORM_LABEL: u16 = 20;

pub(super) fn render(painter: &mut Painter<'_, '_>, area: Rect) {
    let app = painter.app;
    let Some(dialog) = &app.dialog else {
        return;
    };
    // Le fond s'efface derrière la fenêtre, sans disparaître.
    painter.frame.buffer_mut().set_style(
        area,
        Style::new()
            .fg(painter.theme.faint)
            .remove_modifier(Modifier::BOLD | Modifier::UNDERLINED),
    );
    // Un clic hors de la fenêtre reste sans effet : le fond n'est plus cliquable.
    painter.drawn.hits.clear();
    match dialog {
        Dialog::Help { scroll } => help(painter, area, *scroll),
        Dialog::Confirm(dialog) => confirm(painter, area, dialog),
        Dialog::Menu(dialog) => menu(painter, area, dialog),
        Dialog::Prompt(dialog) => prompt(painter, area, dialog),
        Dialog::Editor(dialog) => editor(painter, area, dialog),
        Dialog::Share(dialog) => share(painter, area, dialog),
    }
}

/// Ouvre une fenêtre centrée et renvoie sa zone utile.
fn window(
    painter: &mut Painter<'_, '_>,
    area: Rect,
    (width, height): (u16, u16),
    title: &str,
    border: Color,
) -> Rect {
    let [area] = Layout::horizontal([Constraint::Length(width.min(area.width))])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::vertical([Constraint::Length(height.min(area.height))])
        .flex(Flex::Center)
        .areas(area);
    let title = fit(title, usize::from(area.width.saturating_sub(6)));
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border))
        .title(Line::styled(format!(" {title} "), painter.theme.strong()))
        .padding(Padding::new(2, 2, 1, 0));
    let inner = block.inner(area);
    painter.frame.render_widget(Clear, area);
    painter.frame.render_widget(block, area);
    inner
}

/// Lignes nécessaires à un texte une fois replié.
fn wrapped_height(text: &str, width: u16) -> u16 {
    let width = usize::from(width).max(1);
    let mut lines = 1;
    let mut used = 0;
    for word in text.split_whitespace() {
        let next = word.width();
        if used > 0 && used + 1 + next > width {
            lines += 1;
            used = next;
        } else {
            used += next + usize::from(used > 0);
        }
    }
    lines
}

fn text(painter: &mut Painter<'_, '_>, area: Rect, content: &str, style: Style) {
    painter.frame.render_widget(
        Paragraph::new(content.to_owned())
            .style(style)
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn last_line(area: Rect) -> Rect {
    Rect {
        y: area.bottom().saturating_sub(1),
        height: 1.min(area.height),
        ..area
    }
}

/// Champ de saisie avec défilement horizontal ; place le curseur du terminal si actif.
fn input(painter: &mut Painter<'_, '_>, area: Rect, input: &TextInput, mask: bool, focused: bool) {
    let t = painter.theme;
    let width = usize::from(area.width.saturating_sub(1));
    let graphemes: Vec<&str> = if mask {
        input.text().graphemes(true).map(|_| "•").collect()
    } else {
        input.text().graphemes(true).collect()
    };
    let mut start = 0;
    if focused {
        // Avance le début jusqu'à ce que le curseur tienne dans la largeur.
        let mut before: usize = graphemes[..input.cursor()].iter().map(|g| g.width()).sum();
        while before > width {
            before -= graphemes[start].width();
            start += 1;
        }
        painter
            .frame
            .set_cursor_position((area.x + before as u16, area.y));
    }
    let visible: String = graphemes[start..].concat();
    let style = if focused { t.strong() } else { t.text() };
    painter.line(area, Line::styled(visible, style));
}

fn confirm(painter: &mut Painter<'_, '_>, area: Rect, dialog: &Confirm) {
    let t = painter.theme;
    let color = if dialog.danger { t.danger } else { t.accent };
    let width = 58.min(area.width);
    let lines = wrapped_height(&dialog.text, width.saturating_sub(6));
    let inner = window(painter, area, (width, lines + 5), &dialog.title, color);
    text(painter, inner, &dialog.text, t.text());
    painter.hints(
        last_line(inner),
        &[
            ("⏎", dialog.accept, Some(Target::Accept)),
            ("Échap", "Annuler", Some(Target::Cancel)),
        ],
    );
}

fn menu(painter: &mut Painter<'_, '_>, area: Rect, dialog: &Menu) {
    let t = painter.theme;
    let height = Menu::ITEMS.len() as u16 * 2 + 5;
    let inner = window(painter, area, (56, height), "Nouveau profil", t.accent);
    for (index, (label, help)) in Menu::ITEMS.into_iter().enumerate() {
        let zone = Rect {
            y: inner.y + index as u16 * 2,
            height: 2,
            ..inner
        }
        .intersection(inner);
        let focused = index == dialog.cursor;
        if focused {
            painter.frame.buffer_mut().set_style(zone, t.lens());
            for row in zone.rows() {
                painter.line(row, Line::styled("▌", t.accent()));
            }
        }
        for (row, (content, style)) in zone.rows().zip([
            (label, if focused { t.strong() } else { t.text() }),
            (help, t.muted()),
        ]) {
            painter.line(
                Rect {
                    x: row.x + 2,
                    width: row.width.saturating_sub(2),
                    ..row
                },
                Line::styled(content, style),
            );
        }
        painter.hit(zone, Target::Item(index));
    }
    painter.hints(
        last_line(inner),
        &[
            ("⏎", "Choisir", None),
            ("Échap", "Annuler", Some(Target::Cancel)),
        ],
    );
}

fn prompt(painter: &mut Painter<'_, '_>, area: Rect, dialog: &Prompt) {
    let t = painter.theme;
    let width = 62.min(area.width);
    let text_height = if dialog.text.is_empty() {
        0
    } else {
        wrapped_height(&dialog.text, width.saturating_sub(6)) + 1
    };
    let fields = dialog.fields.len() as u16;
    let height = text_height + fields + 6;
    let inner = window(painter, area, (width, height), &dialog.title, t.accent);
    if text_height > 0 {
        text(
            painter,
            Rect {
                height: text_height.min(inner.height),
                ..inner
            },
            &dialog.text,
            t.muted(),
        );
    }
    let label_width = dialog
        .fields
        .iter()
        .map(|field| field.label.width() as u16 + 2)
        .max()
        .unwrap_or(0)
        .min(inner.width / 2);
    for (index, field) in dialog.fields.iter().enumerate() {
        let row = Rect {
            y: inner.y + text_height + index as u16,
            height: 1,
            ..inner
        }
        .intersection(inner);
        if row.is_empty() {
            break;
        }
        let focused = index == dialog.focus;
        let label = fit(&field.label, usize::from(label_width.saturating_sub(1)));
        painter.line(
            row,
            Line::styled(label, if focused { t.accent() } else { t.muted() }),
        );
        let zone = Rect {
            x: row.x + label_width,
            width: row.width - label_width,
            ..row
        };
        painter.frame.buffer_mut().set_style(zone, t.lens());
        let masked = field.masked && !dialog.reveal;
        input(painter, zone, &field.input, masked, focused);
        painter.hit(row, Target::Item(index));
    }
    if let Some(error) = &dialog.error {
        let y = inner.y + text_height + fields + 1;
        if y + 1 < inner.bottom() {
            painter.line(
                Rect {
                    y,
                    height: 1,
                    ..inner
                },
                Line::styled(error.clone(), Style::new().fg(t.danger)),
            );
        }
    }
    let mut hints = vec![("⏎", dialog.accept, Some(Target::Accept))];
    if dialog.has_masked() {
        hints.push((
            "Ctrl+R",
            if dialog.reveal { "Masquer" } else { "Afficher" },
            None,
        ));
    }
    hints.push(("Échap", "Annuler", Some(Target::Cancel)));
    painter.hints(last_line(inner), &hints);
}

fn editor(painter: &mut Painter<'_, '_>, area: Rect, dialog: &Editor) {
    enum Entry {
        Blank,
        Section(&'static str),
        Field(usize, crate::draft::Field),
        Save,
    }

    let t = painter.theme;
    let mut entries = Vec::new();
    let mut index = 0;
    for (title, fields) in dialog.draft.sections() {
        if !entries.is_empty() {
            entries.push(Entry::Blank);
        }
        entries.push(Entry::Section(title));
        for field in fields {
            entries.push(Entry::Field(index, field));
            index += 1;
        }
    }
    entries.extend([Entry::Blank, Entry::Save]);
    let save = index;

    let title = match (&dialog.draft.id, dialog.draft.name.as_str()) {
        (Some(_), name) => format!("Modifier « {name} »"),
        (None, _) => format!("Nouveau profil {}", dialog.draft.kind.label()),
    };
    // Cadre, marge haute, séparation, deux lignes d'aide et rappels.
    let height = (entries.len() as u16 + 7).min(area.height.saturating_sub(2).max(12));
    let inner = window(painter, area, (78, height), &title, t.accent);
    let [form, _, help, keys] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(2),
        Constraint::Length(1),
    ])
    .areas(inner);

    let focused_line = entries
        .iter()
        .position(|entry| match entry {
            Entry::Field(index, _) => *index == dialog.focus,
            Entry::Save => dialog.focus == save,
            _ => false,
        })
        .unwrap_or(0);
    let visible = usize::from(form.height);
    let offset = scroll_offset(focused_line, entries.len(), visible);
    for (line, entry) in entries.iter().skip(offset).take(visible).enumerate() {
        let row = Rect {
            y: form.y + line as u16,
            height: 1,
            ..form
        };
        match entry {
            Entry::Blank => {}
            Entry::Section(title) => {
                painter.line(
                    row,
                    Line::styled(*title, t.accent().add_modifier(Modifier::BOLD)),
                );
            }
            Entry::Field(index, field) => {
                let focused = *index == dialog.focus;
                if focused {
                    painter.frame.buffer_mut().set_style(row, t.lens());
                    painter.line(row, Line::styled("▌", t.accent()));
                }
                let content = row.inner(Margin::new(2, 0));
                let faulty = dialog.error.as_ref().is_some_and(|(f, _)| f == field);
                let label_style = match (faulty, focused) {
                    (true, _) => Style::new().fg(t.danger),
                    (_, true) => t.text(),
                    _ => t.muted(),
                };
                painter.line(content, Line::styled(field.label(), label_style));
                let zone = Rect {
                    x: content.x + FORM_LABEL,
                    width: content.width.saturating_sub(FORM_LABEL),
                    ..content
                };
                let value = dialog.draft.value(*field);
                match field.input() {
                    Input::Choice | Input::Toggle if focused => {
                        painter.line(
                            zone,
                            Line::from(vec![
                                Span::styled("‹ ", t.accent()),
                                Span::styled(value, t.strong()),
                                Span::styled(" ›", t.accent()),
                            ]),
                        );
                    }
                    Input::Choice => painter.line(zone, Line::styled(value, t.text())),
                    Input::Toggle => {
                        let on = dialog.draft.toggle(*field) == Some(true);
                        let style = if on { t.text() } else { t.muted() };
                        painter.line(zone, Line::styled(value, style));
                    }
                    kind => {
                        let masked = kind == Input::Secret && !dialog.reveal;
                        if focused {
                            input(painter, zone, &dialog.input, masked, true);
                        } else if value.is_empty() {
                            painter.line(zone, Line::styled("–", t.faint()));
                        } else {
                            input(painter, zone, &TextInput::new(value), masked, false);
                        }
                    }
                }
                painter.hit(row, Target::Item(*index));
            }
            Entry::Save => {
                let focused = dialog.focus == save;
                let style = if focused {
                    Style::new()
                        .fg(t.accent)
                        .add_modifier(Modifier::BOLD | Modifier::REVERSED)
                } else {
                    t.accent()
                };
                let button = Line::styled("  Enregistrer  ", style);
                let zone = Rect {
                    width: button.width() as u16,
                    ..row
                };
                painter.line(zone, button);
                painter.hit(zone, Target::Accept);
            }
        }
    }
    let frame = Rect {
        x: inner.x,
        y: form.y.saturating_sub(1),
        width: inner.width + 3,
        height: form.height + 2,
    };
    painter.scrollbar(frame, entries.len(), visible, offset);

    let (message, style) = if dialog.leaving {
        (
            "Modifications non enregistrées. Échap à nouveau pour les abandonner.",
            Style::new().fg(t.warning),
        )
    } else if let Some((_, reason)) = &dialog.error {
        (reason.as_str(), Style::new().fg(t.danger))
    } else {
        (dialog.field().map_or("", |f| f.hint()), t.muted())
    };
    text(painter, help, message, style);
    let mut hints = vec![
        ("Ctrl+S", "Enregistrer", Some(Target::Accept)),
        ("Tab", "Champ suivant", None),
    ];
    match dialog.field().map(crate::draft::Field::input) {
        Some(Input::Choice | Input::Toggle) => hints.push(("← →", "Changer", None)),
        Some(Input::Secret) => hints.push((
            "Ctrl+R",
            if dialog.reveal { "Masquer" } else { "Afficher" },
            None,
        )),
        _ => {}
    }
    hints.push(("Échap", "Annuler", Some(Target::Cancel)));
    painter.hints(keys, &hints);
}

fn share(painter: &mut Painter<'_, '_>, area: Rect, dialog: &Share) {
    let t = painter.theme;
    let code = dialog.matrix.width as u16;
    let code_height = code.div_ceil(2);
    let password_line = u16::from(!dialog.password.is_empty());
    let size = (code.max(38) + 6, code_height + password_line + 6);
    let inner = window(painter, area, size, &dialog.ssid.to_string(), t.accent);
    if inner.width < code || inner.height < code_height + 2 {
        text(
            painter,
            inner,
            "Agrandir la fenêtre pour afficher le code QR.",
            Style::new().fg(t.warning),
        );
    } else {
        let zone = Rect {
            x: inner.x + (inner.width - code) / 2,
            width: code,
            height: code_height,
            ..inner
        };
        qr(painter, zone, &dialog.matrix);
        if password_line == 1 {
            let password = if dialog.reveal {
                dialog.password.expose().to_owned()
            } else {
                "••••••••".into()
            };
            painter.line(
                Rect {
                    y: zone.bottom() + 1,
                    height: 1,
                    ..inner
                },
                Line::from(vec![
                    Span::styled("Mot de passe  ", t.muted()),
                    Span::styled(fit(&password, usize::from(inner.width - 14)), t.text()),
                ]),
            );
        }
    }
    let mut hints = Vec::new();
    if password_line == 1 {
        hints.push((
            "r",
            if dialog.reveal { "Masquer" } else { "Afficher" },
            None,
        ));
    }
    hints.push(("Échap", "Fermer", Some(Target::Cancel)));
    painter.hints(last_line(inner), &hints);
}

/// Deux modules par cellule. Noir sur blanc quel que soit le thème : beaucoup de lecteurs
/// refusent un code inversé.
fn qr(painter: &mut Painter<'_, '_>, area: Rect, matrix: &Matrix) {
    let color = |dark: bool| {
        if dark {
            Color::Rgb(0, 0, 0)
        } else {
            Color::Rgb(255, 255, 255)
        }
    };
    let buffer = painter.frame.buffer_mut();
    for y in 0..area.height {
        for x in 0..area.width {
            let (column, line) = (usize::from(x), usize::from(y) * 2);
            if let Some(cell) = buffer.cell_mut((area.x + x, area.y + y)) {
                cell.set_symbol("▀").set_style(
                    Style::new()
                        .fg(color(matrix.is_dark(column, line)))
                        .bg(color(matrix.is_dark(column, line + 1))),
                );
            }
        }
    }
}

fn help(painter: &mut Painter<'_, '_>, area: Rect, scroll: u16) {
    let t = painter.theme;
    let key = |keys: &str, text: &str| {
        Line::from(vec![
            Span::styled(
                format!("{keys:<14}"),
                t.accent().add_modifier(Modifier::BOLD),
            ),
            Span::styled(text.to_owned(), t.text()),
        ])
    };
    let view = painter.app.view;
    let section = |title: String| Line::styled(title, t.strong());
    let mut lines = vec![section(format!("Vue {}", view.label()))];
    lines.extend(
        BINDINGS
            .iter()
            .filter(|b| b.applies_to(view))
            .map(|b| key(b.shown, b.help)),
    );
    lines.extend([Line::default(), section("Dialogues".into())]);
    lines.extend(DIALOG_KEYS.iter().map(|(keys, text)| key(keys, text)));
    lines.extend([
        Line::default(),
        section("Souris".into()),
        key("Clic", "Sélectionner, changer de vue, lancer un rappel"),
        key("Double-clic", "Connecter ou déconnecter"),
        key("Molette", "Parcourir la liste"),
    ]);
    let total = lines.len();
    let height = (total as u16 + 5).min(area.height.saturating_sub(2).max(8));
    let inner = window(painter, area, (70, height), "Raccourcis", t.accent);
    let content = Rect {
        height: inner.height.saturating_sub(2),
        ..inner
    };
    let visible = usize::from(content.height);
    let offset = usize::from(scroll).min(total.saturating_sub(visible));
    painter.drawn.scroll_max = total.saturating_sub(visible) as u16;
    painter
        .frame
        .render_widget(Paragraph::new(lines).scroll((offset as u16, 0)), content);
    let frame = Rect {
        y: content.y.saturating_sub(1),
        width: content.width + 3,
        height: content.height + 2,
        ..content
    };
    painter.scrollbar(frame, total, visible, offset);
    painter.hints(
        last_line(inner),
        &[
            ("↓ ↑", "Défiler", None),
            ("Échap", "Fermer", Some(Target::Cancel)),
        ],
    );
}
