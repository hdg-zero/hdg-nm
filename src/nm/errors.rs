//! Traduction des erreurs et des codes de `NetworkManager` en messages utiles.

use crate::model::is_deceptive;

/// Message lisible pour une erreur D-Bus.
pub(super) fn describe(error: &zbus::Error) -> String {
    let (name, detail) = match error {
        zbus::Error::MethodError(name, detail, _) => {
            (name.as_str(), detail.as_deref().unwrap_or_default())
        }
        zbus::Error::FDO(error) => match &**error {
            zbus::fdo::Error::AccessDenied(detail) => ("AccessDenied", detail.as_str()),
            zbus::fdo::Error::ServiceUnknown(_) | zbus::fdo::Error::NameHasNoOwner(_) => {
                return "NetworkManager ne répond plus.".into();
            }
            zbus::fdo::Error::NoReply(_) => {
                return "NetworkManager n'a pas répondu à temps.".into();
            }
            other => return printable(&other.to_string()),
        },
        other => return printable(&other.to_string()),
    };
    match name.rsplit('.').next().unwrap_or(name) {
        "PermissionDenied" | "AccessDenied" | "NotAuthorized" => {
            "Action refusée : cette session n'a pas les droits nécessaires (polkit).".into()
        }
        "UnknownDevice" => "Aucun appareil ne convient à ce profil.".into(),
        "UnknownConnection" => "Ce profil n'existe plus.".into(),
        "ConnectionNotActive" => "Cette connexion n'est déjà plus active.".into(),
        "ConnectionNotAvailable" => {
            format!("Connexion impossible pour le moment. {}", printable(detail))
        }
        _ if detail.is_empty() => name.to_owned(),
        _ => printable(detail),
    }
}

/// Le texte vient d'un autre processus.
fn printable(text: &str) -> String {
    text.chars().filter(|c| !is_deceptive(*c)).collect()
}

/// Cause d'échec d'un appareil (`NMDeviceStateReason`).
pub(super) fn device_failure(reason: u32) -> String {
    match reason {
        5 => "la configuration IP n'a pas pu être appliquée",
        6 => "la configuration IP a expiré",
        7 => "mot de passe absent ou refusé",
        8 => "l'authentification a été interrompue",
        9 => "la configuration de l'authentification est refusée",
        10 => "l'authentification a échoué",
        11 => "le point d'accès n'a pas répondu à l'authentification",
        12..=14 => "la liaison PPP a échoué",
        15..=17 => "le réseau n'a pas fourni d'adresse IP (DHCP)",
        18 | 19 => "le partage de connexion n'a pas démarré",
        36 => "l'appareil a été retiré",
        38 => "le profil a été supprimé",
        40 => "le câble a été débranché",
        53 => "réseau introuvable",
        54 => "une connexion dont celle-ci dépend a échoué",
        57 => "le modem est introuvable",
        60 => "une dépendance manque pour ce type de connexion",
        65 => "accès refusé par le réseau",
        _ => return format!("cause {reason}, détail dans « journalctl -u NetworkManager »"),
    }
    .into()
}

/// Cause d'échec d'un VPN (`NMActiveConnectionStateReason`, partagé par les greffons).
pub(super) fn vpn_failure(reason: u32) -> String {
    match reason {
        3 => "l'appareil sous-jacent est déconnecté",
        4 => "le service VPN s'est arrêté",
        5 => "la configuration IP reçue est invalide",
        6 => "le serveur n'a pas répondu à temps",
        7 | 8 => "le service VPN n'a pas démarré ; vérifier que son greffon est installé",
        9 => "identifiants absents",
        10 => "identifiants refusés",
        11 => "le profil a été supprimé",
        _ => return format!("cause {reason}, détail dans « journalctl -u NetworkManager »"),
    }
    .into()
}
