//! Boucle du terminal : relie les entrées, l'état, le rendu et le système.

use std::io;

use crossterm::{
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
    },
    execute,
};
use futures_util::StreamExt;
use ratatui::DefaultTerminal;
use tokio::{
    signal::unix::{SignalKind, signal},
    time::sleep,
};

use crate::{
    app::App,
    backend::{Backend, now},
    cli::Cli,
    input::{Key, Mouse},
    message::Command,
    ui::{self, theme::Theme},
};

/// Choisit la palette et les glyphes selon les capacités annoncées par le terminal.
fn theme(simple: bool) -> Theme {
    let variable = |name| std::env::var(name).unwrap_or_default();
    let truecolor = matches!(variable("COLORTERM").as_str(), "truecolor" | "24bit");
    let theme = if truecolor {
        Theme::TRUECOLOR
    } else {
        Theme::ANSI
    };
    // La console Linux n'a ni icônes Nerd Font ni couleurs 24 bits.
    if simple || variable("TERM") == "linux" {
        theme.plain()
    } else {
        theme
    }
}

/// Lance l'interface et rend le terminal dans son état initial, même en cas de panique.
pub fn run(cli: &Cli) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let mut terminal = ratatui::try_init()?;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = release();
        hook(info);
    }));
    let result = execute!(io::stdout(), EnableMouseCapture, EnableBracketedPaste)
        .and_then(|()| runtime.block_on(event_loop(&mut terminal, cli)));
    // Chaque étape est tentée, même si la précédente échoue.
    let released = release();
    ratatui::try_restore()?;
    result.and(released)
}

fn release() -> io::Result<()> {
    execute!(io::stdout(), DisableMouseCapture, DisableBracketedPaste)
}

async fn event_loop(terminal: &mut DefaultTerminal, cli: &Cli) -> io::Result<()> {
    let theme = theme(cli.simple);
    let mut app = App::new(now(), cli.vue.into());
    let mut backend = Backend::start(cli.demo);
    let mut input = EventStream::new();
    let mut terminate = signal(SignalKind::terminate())?;
    let mut hangup = signal(SignalKind::hangup())?;

    while !app.quit {
        app.on_tick(now());
        let mut drawn = None;
        terminal.draw(|frame| drawn = Some(ui::render(frame, &app, &theme)))?;
        app.set_drawn(drawn.unwrap_or_default());

        let tick = app.next_tick();
        let commands = tokio::select! {
            event = input.next() => match event {
                Some(Ok(event)) => {
                    app.on_tick(now());
                    on_input(&mut app, event)
                }
                Some(Err(error)) => return Err(error),
                // Terminal fermé.
                None => break,
            },
            events = backend.next() => {
                app.on_tick(now());
                for event in events {
                    app.on_event(event);
                }
                Vec::new()
            },
            () = sleep(tick.unwrap_or_default()), if tick.is_some() => Vec::new(),
            _ = terminate.recv() => break,
            _ = hangup.recv() => break,
        };
        for command in commands {
            backend.send(command);
        }
    }
    backend.stop().await;
    Ok(())
}

fn on_input(app: &mut App, event: event::Event) -> Vec<Command> {
    match event {
        event::Event::Key(key) if key.kind != KeyEventKind::Release => {
            translate_key(key).map_or_else(Vec::new, |key| app.on_key(key))
        }
        event::Event::Mouse(mouse) => match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => app.on_mouse(Mouse::Click {
                column: mouse.column,
                row: mouse.row,
            }),
            MouseEventKind::ScrollUp => app.on_mouse(Mouse::ScrollUp),
            MouseEventKind::ScrollDown => app.on_mouse(Mouse::ScrollDown),
            _ => Vec::new(),
        },
        event::Event::Paste(text) => {
            app.on_paste(&text);
            Vec::new()
        }
        _ => Vec::new(),
    }
}

fn translate_key(key: KeyEvent) -> Option<Key> {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    Some(match key.code {
        // AltGr est transmis comme Ctrl+Alt par certains terminaux : le caractère prime.
        KeyCode::Char(c) if control && !alt => Key::Ctrl(c.to_ascii_lowercase()),
        KeyCode::Char(c) if control == alt => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Delete => Key::Delete,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touches_modifiees() {
        let key = |code, modifiers| translate_key(KeyEvent::new(code, modifiers));
        assert_eq!(
            key(KeyCode::Char('S'), KeyModifiers::CONTROL),
            Some(Key::Ctrl('s'))
        );
        assert_eq!(
            key(
                KeyCode::Char('@'),
                KeyModifiers::CONTROL | KeyModifiers::ALT
            ),
            Some(Key::Char('@'))
        );
        assert_eq!(key(KeyCode::Char('x'), KeyModifiers::ALT), None);
        assert_eq!(key(KeyCode::F(5), KeyModifiers::NONE), None);
    }
}
