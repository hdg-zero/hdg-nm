//! Agent de secrets : répond à `NetworkManager` quand un mot de passe manque ou est refusé.
//!
//! L'agent ne conserve rien. `NetworkManager` enregistre lui-même les secrets dont il est
//! propriétaire ; les autres sont redemandés à chaque connexion.

// `#[interface]` relit les paramètres inutilisés que son protocole impose.
#![allow(clippy::used_underscore_binding)]

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

use tokio::sync::{mpsc::UnboundedSender, oneshot};
use zbus::{DBusError, OwnedObjectPath, OwnedVariant, Variant, interface, message::Header};

use super::{
    proxies::{SERVICE, Settings},
    settings::{WIFI_SECURITY, text},
};
use crate::{
    message::{Event, SecretField, SecretRequest},
    model::Secret,
};

pub(super) const PATH: &str = "/org/freedesktop/NetworkManager/SecretAgent";
pub(super) const IDENTIFIER: &str = "io.github.hdg-zero.hdg-nm";

/// Drapeaux `NMSecretAgentGetSecretsFlags`.
const ALLOW_INTERACTION: u32 = 0x1;
const REQUEST_NEW: u32 = 0x2;

/// Délai pendant lequel un échec est attribué à l'annulation qui le précède.
const CANCEL_WINDOW: Duration = Duration::from_secs(5);

type Answer = Option<Vec<(String, Secret)>>;

struct Pending {
    path: String,
    setting: String,
    reply: oneshot::Sender<Answer>,
}

#[derive(Default)]
struct State {
    next: u64,
    pending: HashMap<u64, Pending>,
    /// L'utilisateur vient d'annuler : l'échec qui suit n'est pas une erreur à signaler.
    cancelled: Option<Instant>,
}

/// Demandes en attente, partagées entre l'agent D-Bus et la boucle de commandes.
#[derive(Clone, Default)]
pub(super) struct Requests(Arc<Mutex<State>>);

impl Requests {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn answer(&self, id: u64, answer: Answer) {
        let mut state = self.state();
        if let Some(pending) = state.pending.remove(&id) {
            state.cancelled = answer.is_none().then(Instant::now);
            // Le demandeur a pu renoncer entre-temps : la réponse est alors sans objet.
            let _ = pending.reply.send(answer);
        }
    }

    /// Lit et efface le marqueur d'annulation.
    pub(super) fn take_cancelled(&self) -> bool {
        let cancelled = self.state().cancelled.take();
        cancelled.is_some_and(|instant| instant.elapsed() < CANCEL_WINDOW)
    }

    /// Abandonne toutes les demandes : le service qui les a faites n'existe plus.
    pub(super) fn clear(&self) {
        let mut state = self.state();
        state.pending.clear();
        state.cancelled = None;
    }

    fn open(&self, path: &str, setting: &str) -> (u64, oneshot::Receiver<Answer>) {
        let (reply, receiver) = oneshot::channel();
        let mut state = self.state();
        state.next += 1;
        let id = state.next;
        state.pending.insert(
            id,
            Pending {
                path: path.into(),
                setting: setting.into(),
                reply,
            },
        );
        (id, receiver)
    }

    /// Retire les demandes d'un profil et renvoie leurs identifiants.
    fn withdraw(&self, path: &str, setting: &str) -> Vec<u64> {
        let mut state = self.state();
        let ids: Vec<u64> = state
            .pending
            .iter()
            .filter(|(_, p)| p.path == path && p.setting == setting)
            .map(|(id, _)| *id)
            .collect();
        for id in &ids {
            state.pending.remove(id);
        }
        ids
    }
}

#[derive(Debug, DBusError)]
#[zbus(prefix = "org.freedesktop.NetworkManager.SecretAgent")]
pub(super) enum AgentError {
    #[zbus(error)]
    ZBus(zbus::Error),
    UserCanceled(String),
    NoSecrets(String),
    NotAuthorized(String),
}

pub(super) struct Agent {
    requests: Requests,
    events: UnboundedSender<Event>,
}

impl Agent {
    pub(super) fn new(requests: Requests, events: UnboundedSender<Event>) -> Self {
        Self { requests, events }
    }
}

/// Seul le service `NetworkManager` peut déclencher une saisie de mot de passe : tout autre
/// processus pourrait sinon afficher une fausse demande.
async fn authorize(header: &Header<'_>, connection: &zbus::Connection) -> Result<(), AgentError> {
    let refused = || AgentError::NotAuthorized("réservé à NetworkManager".into());
    let sender = header.sender().ok_or_else(refused)?;
    let service = zbus::names::BusName::try_from(SERVICE)?;
    let owner = zbus::fdo::DBusProxy::new(connection)
        .await?
        .get_name_owner(service)
        .await
        .map_err(|_| refused())?;
    if owner.as_str() == sender.as_str() {
        Ok(())
    } else {
        Err(refused())
    }
}

// Les signatures sont imposées par l'interface D-Bus.
#[allow(clippy::too_many_arguments)]
#[interface(name = "org.freedesktop.NetworkManager.SecretAgent")]
impl Agent {
    async fn get_secrets(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &zbus::Connection,
        connection: Settings,
        connection_path: OwnedObjectPath,
        setting_name: String,
        hints: Vec<String>,
        flags: u32,
    ) -> Result<Settings, AgentError> {
        authorize(&header, bus).await?;
        let none = || AgentError::NoSecrets("aucun secret disponible".into());
        if flags & ALLOW_INTERACTION == 0 {
            return Err(none());
        }
        let (fields, message) = fields(&connection, &setting_name, &hints).ok_or_else(none)?;
        let (id, answer) = self.requests.open(connection_path.as_str(), &setting_name);
        let request = SecretRequest {
            id,
            connection: text(&connection, "connection", "id"),
            fields,
            retry: flags & REQUEST_NEW != 0,
            message,
        };
        self.events
            .send(Event::SecretsRequested(request))
            .map_err(|_| none())?;
        match answer.await {
            Ok(Some(values)) => Ok(reply(&setting_name, values)),
            _ => Err(AgentError::UserCanceled("saisie annulée".into())),
        }
    }

    async fn cancel_get_secrets(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] bus: &zbus::Connection,
        connection_path: OwnedObjectPath,
        setting_name: String,
    ) -> Result<(), AgentError> {
        authorize(&header, bus).await?;
        for id in self
            .requests
            .withdraw(connection_path.as_str(), &setting_name)
        {
            let _ = self.events.send(Event::SecretsCancelled(id));
        }
        Ok(())
    }

    /// Rien à enregistrer : voir la documentation du module.
    #[allow(clippy::unused_self)]
    fn save_secrets(&self, _connection: Settings, _connection_path: OwnedObjectPath) {}

    #[allow(clippy::unused_self)]
    fn delete_secrets(&self, _connection: Settings, _connection_path: OwnedObjectPath) {}
}

/// Champs à demander pour une section, et consigne éventuelle du greffon VPN.
fn fields(
    connection: &Settings,
    setting: &str,
    hints: &[String],
) -> Option<(Vec<SecretField>, Option<String>)> {
    let field = |key: &str, label: &str, masked: bool| SecretField {
        key: key.into(),
        label: label.into(),
        masked,
    };
    let password = |key: &str| field(key, "Mot de passe", true);
    let fields = match setting {
        WIFI_SECURITY => match text(connection, WIFI_SECURITY, "key-mgmt").as_str() {
            "wpa-psk" | "sae" => vec![password("psk")],
            _ => return None,
        },
        "802-1x" => {
            let methods: Vec<String> =
                super::settings::get(connection, "802-1x", "eap").unwrap_or_default();
            if methods.iter().any(|method| method == "tls") {
                vec![field("private-key-password", "Clé privée", true)]
            } else {
                let mut fields = Vec::new();
                if text(connection, "802-1x", "identity").is_empty() {
                    fields.push(field("identity", "Identifiant", false));
                }
                fields.push(password("password"));
                fields
            }
        }
        "vpn" => {
            let message = hints
                .iter()
                .find_map(|hint| hint.strip_prefix("x-vpn-message:"))
                .map(|text| text.chars().filter(|c| !c.is_control()).collect());
            let mut fields: Vec<_> = hints
                .iter()
                .filter(|hint| !hint.starts_with("x-"))
                .map(|hint| field(hint, vpn_label(hint), true))
                .collect();
            if fields.is_empty() {
                fields.push(password("password"));
            }
            return Some((fields, message));
        }
        "gsm" if hints.iter().any(|hint| hint == "pin") => vec![field("pin", "Code PIN", true)],
        "pppoe" | "adsl" | "gsm" | "cdma" => vec![password("password")],
        _ => return None,
    };
    Some((fields, None))
}

fn vpn_label(key: &str) -> &str {
    match key {
        "password" | "Xauth password" => "Mot de passe",
        "IPSec secret" => "Secret de groupe",
        "cert-pass" => "Clé du certificat",
        "http-proxy-password" => "Mandataire HTTP",
        "challenge-response" | "otp" => "Code à usage unique",
        other => other,
    }
}

fn reply(setting: &str, values: Vec<(String, Secret)>) -> Settings {
    let owned = |value: Variant<'static>| {
        value
            .try_into_owned()
            .unwrap_or_else(|_| OwnedVariant::from(false))
    };
    let section = if setting == "vpn" {
        let secrets: HashMap<String, String> = values
            .into_iter()
            .map(|(key, value)| (key, value.expose().to_owned()))
            .collect();
        HashMap::from([("secrets".to_owned(), owned(secrets.into()))])
    } else {
        values
            .into_iter()
            .map(|(key, value)| (key, owned(value.expose().to_owned().into())))
            .collect()
    };
    HashMap::from([(setting.to_owned(), section)])
}
