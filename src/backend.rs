//! Source des événements, commune à la fenêtre et au mode texte : le système ou sa simulation.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    time::sleep,
};

use crate::{
    demo::Demo,
    message::{Command, Event},
    nm,
};

pub(crate) enum Backend {
    System {
        commands: UnboundedSender<Command>,
        events: UnboundedReceiver<Event>,
        client: tokio::task::JoinHandle<()>,
    },
    Demo(Box<Demo>),
}

impl Backend {
    pub(crate) fn start(demo: bool) -> Self {
        if demo {
            return Self::Demo(Box::new(Demo::new(now())));
        }
        let (commands, inbox) = unbounded_channel();
        let (outbox, events) = unbounded_channel();
        let client = tokio::spawn(nm::run(nm::Bus::System, inbox, outbox));
        Self::System {
            commands,
            events,
            client,
        }
    }

    pub(crate) fn send(&mut self, command: Command) {
        match self {
            // Le client ne s'arrête qu'avec l'interface : l'envoi ne peut pas échouer avant.
            Self::System { commands, .. } => {
                let _ = commands.send(command);
            }
            Self::Demo(demo) => demo.send(command, now()),
        }
    }

    /// Attend au moins un événement, puis renvoie tous ceux déjà disponibles.
    pub(crate) async fn next(&mut self) -> Vec<Event> {
        match self {
            Self::System { events, .. } => {
                let mut batch = Vec::new();
                if events.recv_many(&mut batch, 64).await == 0 {
                    std::future::pending::<()>().await;
                }
                batch
            }
            Self::Demo(demo) => {
                match demo.next_due() {
                    Some(due) => {
                        sleep(Duration::from_millis(due.saturating_sub(now()))).await;
                    }
                    None => std::future::pending().await,
                }
                demo.poll(now())
            }
        }
    }

    /// Laisse aux commandes déjà émises le temps d'atteindre le bus.
    pub(crate) async fn stop(self) {
        if let Self::System {
            commands, client, ..
        } = self
        {
            drop(commands);
            let _ = tokio::time::timeout(Duration::from_millis(300), client).await;
        }
    }
}

/// Horloge en millisecondes Unix.
pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}
