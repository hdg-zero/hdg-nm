//! Interfaces D-Bus de `NetworkManager` utilisées par le client.
//!
//! Les propriétés ne passent pas par ces proxies : l'état complet est lu en un seul appel
//! (`GetManagedObjects`), voir `snapshot`.

use std::collections::HashMap;

use zbus::{OwnedObjectPath, OwnedVariant, Variant, proxy, wire::ObjectPath};

/// Réglages d'un profil : section, clé, valeur.
pub(super) type Settings = HashMap<String, HashMap<String, OwnedVariant>>;

pub(super) const SERVICE: &str = "org.freedesktop.NetworkManager";

#[proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
pub(super) trait Manager {
    #[zbus(allow_interactive_auth)]
    fn activate_connection(
        &self,
        connection: &ObjectPath<'_>,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
    ) -> zbus::Result<OwnedObjectPath>;

    #[zbus(allow_interactive_auth)]
    fn add_and_activate_connection(
        &self,
        connection: &Settings,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
    ) -> zbus::Result<(OwnedObjectPath, OwnedObjectPath)>;

    #[zbus(allow_interactive_auth)]
    fn deactivate_connection(&self, active: &ObjectPath<'_>) -> zbus::Result<()>;
}

/// `Properties.Set` avec autorisation interactive, absente des accesseurs générés.
#[proxy(
    interface = "org.freedesktop.DBus.Properties",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
pub(super) trait ManagerProperties {
    #[zbus(allow_interactive_auth)]
    fn set(&self, interface: &str, name: &str, value: &Variant<'_>) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Settings",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager/Settings"
)]
pub(super) trait SettingsManager {
    #[zbus(allow_interactive_auth)]
    fn add_connection(&self, connection: &Settings) -> zbus::Result<OwnedObjectPath>;

    #[zbus(allow_interactive_auth)]
    fn save_hostname(&self, hostname: &str) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Settings.Connection",
    default_service = "org.freedesktop.NetworkManager"
)]
pub(super) trait SettingsConnection {
    fn get_settings(&self) -> zbus::Result<Settings>;

    #[zbus(allow_interactive_auth)]
    fn get_secrets(&self, setting: &str) -> zbus::Result<Settings>;

    #[zbus(allow_interactive_auth)]
    fn update(&self, properties: &Settings) -> zbus::Result<()>;

    #[zbus(allow_interactive_auth)]
    fn delete(&self) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wireless",
    default_service = "org.freedesktop.NetworkManager"
)]
pub(super) trait Wireless {
    #[zbus(allow_interactive_auth)]
    fn request_scan(&self, options: &HashMap<&str, Variant<'_>>) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.AgentManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager/AgentManager"
)]
pub(super) trait AgentManager {
    fn register(&self, identifier: &str) -> zbus::Result<()>;
}
