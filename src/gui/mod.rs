//! Fenêtre graphique : l'interface QML du dossier `ui`, affichée par Quickshell.
//!
//! La fenêtre lance `hdg-nm bridge`, lui écrit ses demandes et lit l'état complet à chaque
//! changement. Les deux processus vivent et s'arrêtent ensemble : aucun service ne reste.

mod protocol;
mod session;

use std::{
    io::{self, BufRead, Write},
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
};

use tokio::{
    signal::unix::{SignalKind, signal},
    sync::mpsc::unbounded_channel,
    time::sleep,
};

use crate::backend::{Backend, now};
pub use protocol::{Create, Request, State};
pub use session::Session;

/// Dossier installé par le paquet ; `HDG_NM_UI` le remplace pendant le développement.
const INSTALLED: &str = "/usr/share/hdg-nm/ui";

/// Ouvre la fenêtre, ou la ramène au premier plan. Avec `toggle`, ferme celle qui est ouverte.
pub fn open(toggle: bool, demo: bool) -> io::Result<()> {
    let folder = std::env::var_os("HDG_NM_UI").map_or_else(|| INSTALLED.into(), PathBuf::from);
    if !folder.join("shell.qml").exists() {
        return Err(io::Error::other(format!(
            "la fenêtre n'est pas installée dans {}. Le mode texte reste disponible avec « hdg-nm ».",
            folder.display()
        )));
    }
    let quickshell = || {
        let mut command = Command::new("quickshell");
        command.arg("--path").arg(&folder);
        command
    };
    let missing = |error: io::Error| match error.kind() {
        io::ErrorKind::NotFound => io::Error::other("quickshell est introuvable"),
        _ => error,
    };
    let running = quickshell()
        .args([
            "ipc",
            "call",
            "window",
            if toggle { "toggle" } else { "show" },
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(missing)?;
    if running.success() {
        return Ok(());
    }
    let mut command = quickshell();
    command
        .arg("--no-duplicate")
        .env("HDG_NM_PROGRAM", std::env::current_exe()?);
    if demo {
        command.env("HDG_NM_DEMO", "1");
    }
    // Ne revient qu'en cas d'échec.
    Err(missing(command.exec()))
}

/// Relie la fenêtre à `NetworkManager` par l'entrée et la sortie standard.
pub fn serve(demo: bool) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(exchange(demo))
}

async fn exchange(demo: bool) -> io::Result<()> {
    let (lines, mut requests) = unbounded_channel();
    // La lecture bloque : elle a son propre fil, que la fin du processus interrompt.
    std::thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if lines.send(line).is_err() {
                break;
            }
        }
    });
    let mut backend = Backend::start(demo);
    let mut session = Session::new(now());
    let mut terminate = signal(SignalKind::terminate())?;
    let mut shown = String::new();
    loop {
        session.on_tick(now());
        let mut state = serde_json::to_string(&session.state())?;
        state.push('\n');
        if state != shown {
            // Une fenêtre fermée n'a plus rien à lire.
            if io::stdout().write_all(state.as_bytes()).is_err() {
                break;
            }
            shown = state;
        }
        let deadline = session.deadline();
        tokio::select! {
            line = requests.recv() => {
                let Some(line) = line else { break };
                session.on_tick(now());
                match serde_json::from_str(&line) {
                    Ok(request) => for command in session.on_request(request) {
                        backend.send(command);
                    },
                    // Le contenu peut être un mot de passe : seule la cause est écrite.
                    Err(error) => eprintln!("hdg-nm : demande invalide ({:?})", error.classify()),
                }
            }
            events = backend.next() => {
                session.on_tick(now());
                for event in events {
                    session.on_event(event);
                }
            }
            () = sleep(deadline.unwrap_or_default()), if deadline.is_some() => {}
            _ = terminate.recv() => break,
        }
    }
    backend.stop().await;
    Ok(())
}
