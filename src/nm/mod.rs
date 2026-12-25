//! Client `NetworkManager` : exécute les commandes et publie l'état.
//!
//! Une seule tâche écoute les signaux. Ils ne sont pas interprétés un par un : ils déclenchent,
//! après un court délai de regroupement, une relecture complète de l'état.

mod agent;
mod errors;
mod proxies;
mod settings;
mod snapshot;

use std::{
    collections::{HashMap, HashSet},
    io::Read as _,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    time::Duration,
};

use futures_util::StreamExt;
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    task::JoinSet,
    time::{Instant, MissedTickBehavior, interval, sleep, sleep_until, timeout},
};
use zbus::{
    Connection, MatchRule, Message, MessageStream, Variant,
    fdo::{DBusProxy, ObjectManagerProxy},
    message::Type,
    wire::ObjectPath,
};

use crate::{
    message::{Command, Event, Notice},
    model::{Id, Phase, Snapshot},
    wireguard,
};
use agent::{Agent, Requests};
use proxies::{
    AgentManagerProxy, ManagerPropertiesProxy, ManagerProxy, SERVICE, Settings,
    SettingsConnectionProxy, SettingsManagerProxy, WirelessProxy,
};

/// Une rafale de signaux (connexion, recherche) ne provoque qu'une relecture.
const DEBOUNCE: Duration = Duration::from_millis(60);
const REFRESH_TIMEOUT: Duration = Duration::from_secs(10);
const RETRY: Duration = Duration::from_secs(3);
const ROOT: ObjectPath<'static> = ObjectPath::from_static_str_unchecked("/");
/// Un fichier `wg-quick` tient en quelques kilo-octets.
const MAX_IMPORT: u64 = 256 * 1024;

/// Bus à utiliser ; une adresse explicite sert aux tests.
#[derive(Clone, Debug, Default)]
pub enum Bus {
    #[default]
    System,
    Address(String),
}

/// Compte rendu d'une commande à la boucle principale.
enum Report {
    /// Profil créé pour une première connexion, à supprimer si elle échoue.
    Provisional { active: Id, profile: Id },
}

/// Fait vivre le client jusqu'à la fermeture du canal de commandes. Toute panne du bus ou
/// du service est signalée puis suivie d'une nouvelle tentative.
pub async fn run(
    bus: Bus,
    mut commands: UnboundedReceiver<Command>,
    events: UnboundedSender<Event>,
) {
    loop {
        match session(&bus, &mut commands, &events).await {
            Ok(()) => return,
            Err(error) => {
                let _ = events.send(Event::Unavailable(errors::describe(&error)));
            }
        }
        // Les commandes émises pendant la panne n'ont plus de cible : elles sont ignorées.
        let retry = sleep(RETRY);
        tokio::pin!(retry);
        loop {
            tokio::select! {
                () = &mut retry => break,
                command = commands.recv() => if command.is_none() { return },
            }
        }
    }
}

struct Session {
    bus: Connection,
    /// Nom unique du service sur le bus, absent s'il est arrêté.
    owner: Option<String>,
    events: UnboundedSender<Event>,
    /// Réglages déjà lus ; invalidés profil par profil.
    settings: HashMap<Id, Settings>,
    last: Snapshot,
    provisional: HashMap<Id, Id>,
}

async fn session(
    bus: &Bus,
    commands: &mut UnboundedReceiver<Command>,
    events: &UnboundedSender<Event>,
) -> zbus::Result<()> {
    let requests = Requests::default();
    let builder = match bus {
        Bus::System => zbus::connection::Builder::system(),
        Bus::Address(address) => zbus::connection::Builder::address(address.as_str()),
    };
    let connection = builder
        .serve_at(agent::PATH, Agent::new(requests.clone(), events.clone()))
        .build()
        .await?;

    // L'abonnement précède la première lecture : aucun changement ne peut se perdre.
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)
        .build()?;
    let mut signals =
        MessageStream::for_match_rule(rule, &connection, NonZeroUsize::new(512)).await?;
    let dbus = DBusProxy::new(&connection).await?;
    let mut owners = dbus
        .receive_name_owner_changed_with_args(&[(0, SERVICE)])
        .await?;
    let owner = match dbus.get_name_owner(SERVICE.try_into()?).await {
        Ok(owner) => Some(owner.to_string()),
        Err(zbus::fdo::Error::NameHasNoOwner(_)) => None,
        Err(error) => return Err(error.into()),
    };

    let mut session = Session {
        bus: connection,
        owner,
        events: events.clone(),
        settings: HashMap::new(),
        last: Snapshot::default(),
        provisional: HashMap::new(),
    };
    let (reports, mut inbox) = unbounded_channel();
    let mut workers = JoinSet::new();
    let mut refresh_at = None;
    if session.owner.is_some() {
        session.greet().await;
        refresh_at = Some(Instant::now());
    } else {
        session.stopped();
    }
    let mut counters = interval(Duration::from_secs(1));
    counters.set_missed_tick_behavior(MissedTickBehavior::Delay);

    loop {
        let measuring = session
            .last
            .devices
            .iter()
            .any(|d| d.phase == Phase::Active);
        tokio::select! {
            command = commands.recv() => match command {
                None => {
                    // Fermeture : les ordres déjà donnés partent avant de couper le bus.
                    while workers.join_next().await.is_some() {}
                    return Ok(());
                }
                Some(Command::AnswerSecrets { request, values }) => {
                    requests.answer(request, values);
                }
                Some(command) => {
                    let worker = Worker {
                        bus: session.bus.clone(),
                        events: events.clone(),
                        reports: reports.clone(),
                    };
                    // En tâche séparée : une boîte de dialogue polkit peut durer.
                    workers.spawn(worker.execute(command));
                }
            },
            // Libère les tâches terminées.
            Some(_) = workers.join_next() => {}
            Some(Report::Provisional { active, profile }) = inbox.recv() => {
                session.provisional.insert(active, profile);
                // L'activation a pu aboutir ou échouer avant ce compte rendu.
                refresh_at.get_or_insert_with(|| Instant::now() + DEBOUNCE);
            },
            signal = signals.next() => match signal {
                Some(Ok(message)) => {
                    if session.on_signal(&message, &requests) {
                        refresh_at.get_or_insert_with(|| Instant::now() + DEBOUNCE);
                    }
                }
                Some(Err(_)) => {}
                None => return Err(zbus::Error::Failure("La connexion au bus est perdue.".into())),
            },
            Some(change) = owners.next() => {
                session.settings.clear();
                session.provisional.clear();
                requests.clear();
                session.owner = change.args()?.new_owner().as_ref().map(ToString::to_string);
                if session.owner.is_some() {
                    session.greet().await;
                    refresh_at = Some(Instant::now() + DEBOUNCE);
                } else {
                    refresh_at = None;
                    session.stopped();
                }
            },
            () = async { sleep_until(refresh_at.unwrap_or_else(Instant::now)).await },
                if refresh_at.is_some() =>
            {
                refresh_at = None;
                match timeout(REFRESH_TIMEOUT, session.refresh()).await {
                    Ok(Ok(())) => {}
                    // Le service vient de s'arrêter : le changement de propriétaire suit.
                    Ok(Err(error)) if is_gone(&error) => {}
                    Ok(Err(error)) => return Err(error),
                    Err(_) => {
                        return Err(zbus::Error::Failure(
                            "NetworkManager n'a pas répondu à temps.".into(),
                        ));
                    }
                }
            },
            _ = counters.tick(), if measuring => session.count(),
        }
    }
}

fn is_gone(error: &zbus::Error) -> bool {
    matches!(error, zbus::Error::FDO(error) if matches!(
        **error,
        zbus::fdo::Error::ServiceUnknown(_)
            | zbus::fdo::Error::NameHasNoOwner(_)
            | zbus::fdo::Error::NoReply(_)
            | zbus::fdo::Error::UnknownObject(_)
            | zbus::fdo::Error::UnknownMethod(_)
    ))
}

impl Session {
    fn send(&self, event: Event) {
        let _ = self.events.send(event);
    }

    fn stopped(&mut self) {
        self.last = Snapshot::default();
        self.send(Event::Unavailable(
            "Le service est arrêté. Le démarrer avec « systemctl start NetworkManager ».".into(),
        ));
    }

    /// À chaque démarrage du service : déclare l'agent et lance une première recherche.
    async fn greet(&self) {
        let registered = async {
            AgentManagerProxy::new(&self.bus)
                .await?
                .register(agent::IDENTIFIER)
                .await
        };
        // Sans agent, tout fonctionne sauf la nouvelle demande d'un mot de passe refusé.
        if let Err(error) = registered.await {
            self.send(Event::Notice(Notice::error(format!(
                "Les mots de passe refusés ne pourront pas être redemandés. {}",
                errors::describe(&error)
            ))));
        }
        let bus = self.bus.clone();
        tokio::spawn(async move {
            // Trop fréquente ou Wi-Fi éteint : la liste connue de NetworkManager suffit.
            let _ = scan(&bus).await;
        });
    }

    async fn refresh(&mut self) -> zbus::Result<()> {
        let objects = managed_objects(&self.bus).await?;
        let paths: HashSet<Id> = snapshot::profile_paths(&objects).into_iter().collect();
        self.settings.retain(|id, _| paths.contains(id));
        for id in paths {
            if !self.settings.contains_key(&id) {
                // Un profil peut disparaître ou être réservé à un autre utilisateur.
                if let Ok(settings) = get_settings(&self.bus, &id).await {
                    self.settings.insert(id, settings);
                }
            }
        }
        for (_, profile) in self
            .provisional
            .extract_if(|active, _| snapshot::activation(&objects, active).is_none())
        {
            discard(&self.bus, profile);
        }
        self.provisional.retain(|active, _| {
            snapshot::activation(&objects, active) != Some(snapshot::ACTIVATED)
        });
        let mut snapshot = snapshot::build(&objects, &self.settings);
        if snapshot.hostname.is_empty() {
            snapshot.hostname = std::fs::read_to_string("/proc/sys/kernel/hostname")
                .map(|name| name.trim().to_owned())
                .unwrap_or_default();
        }
        if snapshot != self.last {
            self.last.clone_from(&snapshot);
            self.send(Event::Snapshot(Box::new(snapshot)));
        }
        Ok(())
    }

    /// Traite un signal ; renvoie vrai si l'état affiché a pu changer.
    fn on_signal(&mut self, message: &Message, requests: &Requests) -> bool {
        let header = message.header();
        let (Some(interface), Some(member), Some(path)) =
            (header.interface(), header.member(), header.path())
        else {
            return false;
        };
        // Un message adressé directement échappe au filtre du bus : tout processus de la
        // machine pourrait sinon annoncer un faux échec.
        if header.sender().map(zbus::names::UniqueName::as_str) != self.owner.as_deref() {
            return false;
        }
        let interface = interface
            .as_str()
            .strip_prefix("org.freedesktop.NetworkManager.")
            .unwrap_or(interface.as_str());
        match (interface, member.as_str()) {
            ("Settings.Connection", "Updated") => {
                self.settings.remove(&Id::new(path.as_str()));
            }
            ("Device", "StateChanged") => {
                let body = message.body().deserialize::<(u32, u32, u32)>();
                if let Ok((120, _, reason)) = body
                    && !requests.take_cancelled()
                {
                    let device = self
                        .last
                        .devices
                        .iter()
                        .find(|d| d.id.as_ref().is_some_and(|id| id.as_str() == path.as_str()));
                    let name = device
                        .map(|d| {
                            if d.connection.is_empty() {
                                d.interface.clone()
                            } else {
                                d.connection.clone()
                            }
                        })
                        .unwrap_or_default();
                    self.send(Event::Notice(Notice::error(format!(
                        "Échec de « {name} » : {}.",
                        errors::device_failure(reason)
                    ))));
                }
            }
            ("VPN.Connection", "VpnStateChanged") => {
                let body = message.body().deserialize::<(u32, u32)>();
                if let Ok((6, reason)) = body
                    && !requests.take_cancelled()
                {
                    self.send(Event::Notice(Notice::error(format!(
                        "Échec du VPN : {}.",
                        errors::vpn_failure(reason)
                    ))));
                }
            }
            ("Connection.Active", "StateChanged") => {
                let body = message.body().deserialize::<(u32, u32)>();
                let active = Id::new(path.as_str());
                match body {
                    // Première connexion réussie : le profil est conservé.
                    Ok((snapshot::ACTIVATED, _)) => {
                        self.provisional.remove(&active);
                    }
                    Ok((snapshot::DEACTIVATED, _)) => {
                        if let Some(profile) = self.provisional.remove(&active) {
                            discard(&self.bus, profile);
                        }
                    }
                    _ => {}
                }
            }
            ("org.freedesktop.DBus.Properties", "PropertiesChanged") => {
                // Des compteurs suivis par un autre client ne changent rien à l'affichage.
                let body = message.body();
                let changed = body.deserialize::<(&str, HashMap<&str, Variant<'_>>, Vec<&str>)>();
                if let Ok((interface, ..)) = changed {
                    return !interface.ends_with(".Device.Statistics");
                }
            }
            _ => {}
        }
        true
    }

    /// Lit les compteurs du noyau, sans solliciter `NetworkManager`.
    fn count(&self) {
        let read = |interface: &str, name: &str| -> Option<u64> {
            let path: PathBuf = ["/sys/class/net", interface, "statistics", name]
                .iter()
                .collect();
            std::fs::read_to_string(path).ok()?.trim().parse().ok()
        };
        let counters = self
            .last
            .devices
            .iter()
            .filter(|d| d.phase == Phase::Active)
            .filter_map(|d| {
                Some((
                    d.interface.clone(),
                    read(&d.interface, "rx_bytes")?,
                    read(&d.interface, "tx_bytes")?,
                ))
            })
            .collect();
        self.send(Event::Counters(counters));
    }
}

// --- Commandes -----------------------------------------------------------------------------

/// Exécute une commande dans sa propre tâche.
struct Worker {
    bus: Connection,
    events: UnboundedSender<Event>,
    reports: UnboundedSender<Report>,
}

/// Échec d'une commande, déjà rédigé.
struct Failure(String);

impl From<zbus::Error> for Failure {
    fn from(error: zbus::Error) -> Self {
        Self(errors::describe(&error))
    }
}

impl From<String> for Failure {
    fn from(reason: String) -> Self {
        Self(reason)
    }
}

impl Worker {
    fn send(&self, event: Event) {
        let _ = self.events.send(event);
    }

    fn success(&self, text: impl Into<String>) {
        self.send(Event::Notice(Notice::success(text)));
    }

    async fn execute(self, command: Command) {
        let saving = matches!(command, Command::SaveProfile(_));
        if let Err(Failure(reason)) = self.dispatch(command).await {
            self.send(if saving {
                Event::SaveFailed(reason)
            } else {
                Event::Notice(Notice::error(reason))
            });
        }
    }

    async fn dispatch(&self, command: Command) -> Result<(), Failure> {
        let bus = &self.bus;
        match command {
            Command::Scan => match scan(bus).await {
                // Une recherche est déjà en cours ou vient de finir.
                Err(error) if is_scan_refused(&error) => {}
                other => other?,
            },
            Command::ActivateProfile {
                profile,
                device,
                access_point,
            } => self.activate(&profile, device, access_point).await?,
            Command::ConnectNetwork { network, password } => {
                let (Some(device), Some(access_point)) = (&network.device, &network.access_point)
                else {
                    return Err(Failure("Ce réseau n'est plus à portée.".into()));
                };
                let (profile, active) = ManagerProxy::new(bus)
                    .await?
                    .add_and_activate_connection(
                        &settings::join(&network, &password),
                        &object(device)?,
                        &object(access_point)?,
                    )
                    .await?;
                let _ = self.reports.send(Report::Provisional {
                    active: Id::new(active.as_str()),
                    profile: Id::new(profile.as_str()),
                });
            }
            Command::Deactivate(active) => {
                ManagerProxy::new(bus)
                    .await?
                    .deactivate_connection(&object(&active)?)
                    .await?;
            }
            Command::SetWifi(enabled) => {
                ManagerPropertiesProxy::new(bus)
                    .await?
                    .set(SERVICE, "WirelessEnabled", &Variant::from(enabled))
                    .await?;
            }
            Command::LoadProfile(id) => {
                let settings = get_settings(bus, &id).await?;
                self.send(Event::ProfileLoaded(Box::new(settings::read(
                    id, &settings,
                ))));
            }
            Command::SaveProfile(draft) => self.save(*draft).await?,
            Command::DeleteProfile(id) => {
                delete(bus, &id).await?;
                self.success("Profil supprimé.");
            }
            Command::SetAutoconnect(id, enabled) => {
                let mut settings = complete_settings(bus, &id).await?;
                settings::strip_legacy(&mut settings);
                settings
                    .entry("connection".into())
                    .or_default()
                    .insert("autoconnect".into(), enabled.into());
                proxy(bus, &id).await?.update(&settings).await?;
            }
            Command::ShareProfile(id) => self.share(&id).await?,
            Command::SetHostname(name) => {
                SettingsManagerProxy::new(bus)
                    .await?
                    .save_hostname(&name)
                    .await?;
                self.success(format!("La machine s'appelle maintenant « {name} »."));
            }
            Command::ImportWireGuard(path) => self.import(&path).await?,
            // Traitée par la boucle principale.
            Command::AnswerSecrets { .. } => {}
        }
        Ok(())
    }

    async fn activate(
        &self,
        profile: &Id,
        device: Option<Id>,
        access_point: Option<Id>,
    ) -> Result<(), Failure> {
        fn optional(id: Option<&Id>) -> zbus::Result<ObjectPath<'_>> {
            id.map_or(Ok(ROOT), object)
        }
        ManagerProxy::new(&self.bus)
            .await?
            .activate_connection(
                &object(profile)?,
                &optional(device.as_ref())?,
                &optional(access_point.as_ref())?,
            )
            .await?;
        Ok(())
    }

    async fn save(&self, draft: crate::draft::Draft) -> Result<(), Failure> {
        let bus = &self.bus;
        let name = draft.name.trim().to_owned();
        let Some(id) = &draft.id else {
            let mut settings = settings::write(&draft, Settings::new())?;
            identify(&mut settings);
            let path = SettingsManagerProxy::new(bus)
                .await?
                .add_connection(&settings)
                .await?;
            let id = Id::new(path.as_str());
            self.send(Event::ProfileSaved {
                profile: id.clone(),
                name,
                active: false,
            });
            // Un réseau Wi-Fi est créé pour s'y connecter ; un échec ici n'annule pas
            // l'enregistrement, déjà annoncé.
            if draft.kind == crate::model::Kind::Wifi
                && let Err(Failure(reason)) = self.activate(&id, None, None).await
            {
                self.send(Event::Notice(Notice::error(format!(
                    "Profil enregistré, mais connexion impossible. {reason}"
                ))));
            }
            return Ok(());
        };
        let settings = settings::write(&draft, complete_settings(bus, id).await?)?;
        proxy(bus, id).await?.update(&settings).await?;
        let active = snapshot::is_active(&managed_objects(bus).await?, id);
        self.send(Event::ProfileSaved {
            profile: id.clone(),
            name,
            active,
        });
        Ok(())
    }

    async fn share(&self, id: &Id) -> Result<(), Failure> {
        let connection = proxy(&self.bus, id).await?;
        let base = connection.get_settings().await?;
        let key_management = settings::text(&base, settings::WIFI_SECURITY, "key-mgmt");
        let password = match key_management.as_str() {
            "" | "owe" => String::new(),
            "wpa-psk" | "sae" => {
                let secrets = connection.get_secrets(settings::WIFI_SECURITY).await?;
                let password = settings::text(&secrets, settings::WIFI_SECURITY, "psk");
                if password.is_empty() {
                    return Err(Failure(
                        "Le mot de passe de ce réseau n'est pas enregistré.".into(),
                    ));
                }
                password
            }
            _ => {
                return Err(Failure(
                    "Cette protection ne se partage pas par code QR.".into(),
                ));
            }
        };
        self.send(Event::Share {
            ssid: settings::ssid(&base),
            hidden: settings::get(&base, settings::WIFI, "hidden").unwrap_or(false),
            password: crate::model::Secret::new(password),
        });
        Ok(())
    }

    async fn import(&self, input: &str) -> Result<(), Failure> {
        let path = expand_home(input);
        let shown = path.display();
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| format!("« {shown} » n'est pas un fichier."))?;
        let readable = std::fs::metadata(&path)
            .map_err(|error| format!("Lecture de « {shown} » impossible : {}.", reason(&error)))?;
        // Exclut aussi les tubes et périphériques, qui bloqueraient la lecture.
        if !readable.is_file() || readable.len() > MAX_IMPORT {
            return Err(Failure(format!(
                "« {shown} » n'est pas un fichier de configuration WireGuard."
            )));
        }
        // La limite vaut aussi pour un fichier qui grandit entre les deux lectures.
        let mut text = String::new();
        std::fs::File::open(&path)
            .and_then(|file| file.take(MAX_IMPORT).read_to_string(&mut text))
            .map_err(|error| format!("Lecture de « {shown} » impossible : {}.", reason(&error)))?;
        let tunnel = wireguard::parse(stem, &text)?;
        let mut settings = settings::wireguard(&tunnel);
        identify(&mut settings);
        SettingsManagerProxy::new(&self.bus)
            .await?
            .add_connection(&settings)
            .await?;
        let mut message = format!("Tunnel « {} » importé.", tunnel.interface);
        if !tunnel.ignored.is_empty() {
            message.push_str(" Directives sans équivalent, ignorées : ");
            message.push_str(&tunnel.ignored.join(", "));
            message.push('.');
        }
        self.success(message);
        Ok(())
    }
}

fn reason(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::NotFound => "fichier introuvable",
        std::io::ErrorKind::PermissionDenied => "accès refusé",
        std::io::ErrorKind::InvalidData => "ce n'est pas du texte",
        _ => "erreur d'entrée-sortie",
    }
}

fn expand_home(input: &str) -> PathBuf {
    match (input.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ => input.into(),
    }
}

/// Attribue un UUID au profil créé, fourni par le noyau.
fn identify(settings: &mut Settings) {
    if let Ok(uuid) = std::fs::read_to_string("/proc/sys/kernel/random/uuid")
        && let Ok(value) = Variant::from(uuid.trim().to_owned()).try_into_owned()
    {
        settings
            .entry("connection".into())
            .or_default()
            .insert("uuid".into(), value);
    }
}

fn object(id: &Id) -> zbus::Result<ObjectPath<'_>> {
    ObjectPath::try_from(id.as_str())
}

async fn proxy<'a>(bus: &Connection, id: &'a Id) -> zbus::Result<SettingsConnectionProxy<'a>> {
    SettingsConnectionProxy::builder(bus)
        .path(id.as_str())
        .build()
        .await
}

async fn managed_objects(bus: &Connection) -> zbus::Result<zbus::fdo::ManagedObjects> {
    ObjectManagerProxy::builder(bus)
        .destination(SERVICE)
        .path("/org/freedesktop")
        .build()
        .await?
        .get_managed_objects()
        .await
        .map_err(Into::into)
}

async fn get_settings(bus: &Connection, id: &Id) -> zbus::Result<Settings> {
    proxy(bus, id).await?.get_settings().await
}

/// Réglages complétés de leurs secrets. `GetSettings` les omet : les renvoyer sans eux
/// effacerait les mots de passe du profil.
async fn complete_settings(bus: &Connection, id: &Id) -> zbus::Result<Settings> {
    let connection = proxy(bus, id).await?;
    let mut settings = connection.get_settings().await?;
    for section in settings::SECRET_SECTIONS {
        if !settings.contains_key(section) {
            continue;
        }
        match connection.get_secrets(section).await {
            Ok(secrets) => settings::merge_secrets(&mut settings, secrets),
            Err(error) if has_no_secrets(&error) => {}
            // Mieux vaut refuser d'enregistrer que perdre un secret sans le dire.
            Err(error) => return Err(error),
        }
    }
    Ok(settings)
}

fn has_no_secrets(error: &zbus::Error) -> bool {
    matches!(error, zbus::Error::MethodError(name, ..)
        if name.ends_with(".NoSecrets") || name.ends_with(".SettingNotFound"))
}

async fn delete(bus: &Connection, id: &Id) -> zbus::Result<()> {
    proxy(bus, id).await?.delete().await
}

/// Supprime en arrière-plan le profil d'une première connexion manquée, pour ne pas en
/// accumuler un par faute de frappe.
fn discard(bus: &Connection, profile: Id) {
    let bus = bus.clone();
    tokio::spawn(async move {
        let _ = delete(&bus, &profile).await;
    });
}

async fn scan(bus: &Connection) -> zbus::Result<()> {
    let objects = managed_objects(bus).await?;
    let mut result = Ok(());
    for device in snapshot::wifi_devices(&objects) {
        result = WirelessProxy::builder(bus)
            .path(device.as_str())
            .build()
            .await?
            .request_scan(&HashMap::new())
            .await;
    }
    result
}

fn is_scan_refused(error: &zbus::Error) -> bool {
    matches!(error, zbus::Error::MethodError(name, ..) if name.ends_with(".Device.NotAllowed"))
}
