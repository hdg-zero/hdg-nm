//! Dialogue avec la fenêtre : une ligne JSON par message, sur l'entrée et la sortie standard.

use serde::{Deserialize, Serialize};

/// Demande de la fenêtre. Les identifiants viennent du dernier état envoyé.
#[derive(Debug, Deserialize)]
#[serde(tag = "method", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    /// Ligne dont la page est ouverte ; `None` revient à la liste.
    Open {
        id: Option<String>,
    },
    /// Connecte ou déconnecte.
    Activate {
        id: String,
    },
    Scan,
    ToggleWifi,
    ToggleAutoconnect {
        id: String,
    },
    Share {
        id: String,
    },
    Edit {
        id: String,
    },
    Forget {
        id: String,
    },
    /// Nouveau profil.
    Create {
        kind: Create,
    },
    /// Fichier `wg-quick` à importer.
    Import {
        path: String,
    },
    Hostname,
    /// Texte d'un champ de l'éditeur.
    SetText {
        field: String,
        value: String,
    },
    /// Rang choisi dans la liste d'un champ.
    Choose {
        field: String,
        index: usize,
    },
    Toggle {
        field: String,
    },
    /// Valide le dialogue ouvert, avec les réponses d'une question.
    Accept {
        #[serde(default)]
        values: Vec<String>,
    },
    Cancel,
    /// Efface le message affiché.
    Dismiss,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Create {
    Ethernet,
    Wifi,
    Vlan,
}

/// Tout ce que la fenêtre affiche.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// Faux tant que `NetworkManager` n'a rien répondu.
    pub ready: bool,
    pub unavailable: Option<String>,
    pub summary: String,
    pub hostname: String,
    /// Version de `NetworkManager`.
    pub version: String,
    /// Version de hdg-nm.
    pub program: &'static str,
    pub wifi: Wifi,
    pub scanning: bool,
    pub groups: Vec<Group>,
    pub devices: Vec<Item>,
    pub opened: Option<Detail>,
    pub dialog: Option<Dialog>,
    pub notice: Option<Notice>,
}

#[derive(Debug, Default, Serialize)]
pub struct Wifi {
    pub present: bool,
    pub enabled: bool,
    /// Faux si un interrupteur matériel coupe la radio.
    pub hardware: bool,
}

/// Vue de la barre latérale qui montre un groupe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Wifi,
    Wired,
    Vpn,
}

#[derive(Debug, Serialize)]
pub struct Group {
    pub place: Place,
    pub title: &'static str,
    /// Replié au départ : consulté rarement.
    pub folded: bool,
    pub items: Vec<Item>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Idle,
    Busy,
    Active,
}

#[derive(Debug, Serialize)]
pub struct Item {
    pub id: String,
    pub kind: &'static str,
    pub name: String,
    /// Repère technique : bande et canal, interface ou pilote.
    pub caption: String,
    /// Sécurité, type, ou raison qui empêche de se connecter.
    pub detail: String,
    /// Étape en cours ou état de la connexion ; vide au repos.
    pub state: String,
    /// Connecté, mais sans accès complet à Internet.
    pub limited: bool,
    /// Force du signal en pourcentage, et de 0 à 4.
    pub strength: Option<u8>,
    pub bars: Option<u8>,
    /// Un mot de passe sera demandé.
    pub locked: bool,
    pub status: Status,
    /// Libellé du bouton principal ; absent si rien n'est possible.
    pub action: Option<&'static str>,
    /// Valeurs à lire d'un coup d'œil : adresse, passerelle, débit.
    pub metrics: Vec<(&'static str, String)>,
}

/// Page d'une ligne. L'état y est toujours rempli.
#[derive(Debug, Serialize)]
pub struct Detail {
    #[serde(flatten)]
    pub item: Item,
    /// Présent si un profil est enregistré.
    pub profile: Option<ProfileActions>,
    pub sections: Vec<Section>,
    pub traffic: Option<Traffic>,
}

#[derive(Debug, Serialize)]
pub struct ProfileActions {
    pub autoconnect: bool,
    /// Un réseau Wi-Fi se partage par code QR.
    pub shareable: bool,
}

#[derive(Debug, Serialize)]
pub struct Section {
    pub title: &'static str,
    pub rows: Vec<(&'static str, String)>,
}

#[derive(Debug, Serialize)]
pub struct Traffic {
    pub received: Series,
    pub sent: Series,
}

/// Mesures d'une minute, une par seconde.
#[derive(Debug, Serialize)]
pub struct Series {
    pub label: String,
    pub values: Vec<u64>,
}

#[derive(Debug, Serialize)]
pub struct Notice {
    /// Change à chaque message, même si le texte est identique.
    pub id: u64,
    pub level: &'static str,
    pub text: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Dialog {
    Prompt {
        /// Distingue deux questions successives.
        id: String,
        title: String,
        text: String,
        accept: &'static str,
        fields: Vec<PromptField>,
        error: Option<String>,
    },
    Confirm {
        title: String,
        text: String,
        accept: &'static str,
        danger: bool,
    },
    Editor {
        title: String,
        modified: bool,
        /// L'abandon des changements attend une confirmation.
        leaving: bool,
        sections: Vec<EditorSection>,
    },
    Share {
        title: String,
        password: String,
        /// Lignes du code QR : « 1 » pour un module sombre.
        rows: Vec<String>,
    },
}

#[derive(Debug, Serialize)]
pub struct PromptField {
    pub label: String,
    pub masked: bool,
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct EditorSection {
    pub title: &'static str,
    pub fields: Vec<EditorField>,
}

#[derive(Debug, Serialize)]
pub struct EditorField {
    pub key: String,
    pub label: &'static str,
    pub hint: &'static str,
    pub input: &'static str,
    pub value: String,
    pub options: Vec<&'static str>,
    pub error: Option<String>,
}
