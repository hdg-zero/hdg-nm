//! Raccourcis clavier : source unique pour le dispatch, le pied de page, l'aide intégrée et
//! la documentation.

use super::View;
use crate::input::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
    Show(View),
    NextView,
    PreviousView,
    Activate,
    Scan,
    ToggleWifi,
    New,
    Edit,
    Delete,
    Share,
    ToggleAutoconnect,
    Hostname,
    Filter,
    Help,
    Quit,
}

#[derive(Clone, Copy, Debug)]
pub struct Binding {
    pub keys: &'static [Key],
    /// Libellé des touches.
    pub shown: &'static str,
    pub action: Action,
    /// Vues concernées ; vide pour toutes.
    pub views: &'static [View],
    /// Libellé court du pied de page ; vide pour ne pas l'y montrer.
    pub short: &'static str,
    pub help: &'static str,
}

const LISTS: &[View] = &[View::Wifi, View::Connections];

/// Les chiffres sont doublés par les caractères de la même touche en AZERTY.
pub const BINDINGS: &[Binding] = &[
    Binding {
        keys: &[Key::Enter],
        shown: "⏎",
        action: Action::Activate,
        views: &[],
        short: "Connecter",
        help: "Connecter ou déconnecter la ligne sélectionnée",
    },
    Binding {
        keys: &[Key::Char('r')],
        shown: "r",
        action: Action::Scan,
        views: &[View::Wifi],
        short: "Analyser",
        help: "Rechercher les réseaux à portée",
    },
    Binding {
        keys: &[Key::Char('n')],
        shown: "n",
        action: Action::New,
        views: LISTS,
        short: "Nouveau",
        help: "Rejoindre un réseau masqué, ou créer un profil",
    },
    Binding {
        keys: &[Key::Char('e')],
        shown: "e",
        action: Action::Edit,
        views: &[],
        short: "Modifier",
        help: "Modifier le profil (IP, DNS, routes, sécurité…)",
    },
    Binding {
        keys: &[Key::Char('d'), Key::Delete],
        shown: "d",
        action: Action::Delete,
        views: LISTS,
        short: "Oublier",
        help: "Supprimer le profil enregistré",
    },
    Binding {
        keys: &[Key::Char('p')],
        shown: "p",
        action: Action::Share,
        views: LISTS,
        short: "Partager",
        help: "Afficher le code QR d'un réseau Wi-Fi enregistré",
    },
    Binding {
        keys: &[Key::Char('a')],
        shown: "a",
        action: Action::ToggleAutoconnect,
        views: LISTS,
        short: "",
        help: "Activer ou couper la connexion automatique",
    },
    Binding {
        keys: &[Key::Char('w')],
        shown: "w",
        action: Action::ToggleWifi,
        views: &[],
        short: "",
        help: "Allumer ou éteindre le Wi-Fi",
    },
    Binding {
        keys: &[Key::Char('H')],
        shown: "H",
        action: Action::Hostname,
        views: &[],
        short: "",
        help: "Changer le nom de la machine",
    },
    Binding {
        keys: &[Key::Char('/')],
        shown: "/",
        action: Action::Filter,
        views: &[],
        short: "Filtrer",
        help: "Filtrer la liste ; Échap efface le filtre",
    },
    Binding {
        keys: &[Key::Down, Key::Char('j')],
        shown: "↓ j",
        action: Action::Down,
        views: &[],
        short: "",
        help: "Ligne suivante",
    },
    Binding {
        keys: &[Key::Up, Key::Char('k')],
        shown: "↑ k",
        action: Action::Up,
        views: &[],
        short: "",
        help: "Ligne précédente",
    },
    Binding {
        keys: &[Key::PageDown],
        shown: "Page ↓",
        action: Action::PageDown,
        views: &[],
        short: "",
        help: "Dix lignes plus bas",
    },
    Binding {
        keys: &[Key::PageUp],
        shown: "Page ↑",
        action: Action::PageUp,
        views: &[],
        short: "",
        help: "Dix lignes plus haut",
    },
    Binding {
        keys: &[Key::Home, Key::Char('g')],
        shown: "Début g",
        action: Action::First,
        views: &[],
        short: "",
        help: "Première ligne",
    },
    Binding {
        keys: &[Key::End, Key::Char('G')],
        shown: "Fin G",
        action: Action::Last,
        views: &[],
        short: "",
        help: "Dernière ligne",
    },
    Binding {
        keys: &[Key::Tab, Key::Right, Key::Char('l')],
        shown: "Tab →",
        action: Action::NextView,
        views: &[],
        short: "",
        help: "Vue suivante",
    },
    Binding {
        keys: &[Key::BackTab, Key::Left, Key::Char('h')],
        shown: "Maj+Tab ←",
        action: Action::PreviousView,
        views: &[],
        short: "",
        help: "Vue précédente",
    },
    Binding {
        keys: &[Key::Char('1'), Key::Char('&')],
        shown: "1 &",
        action: Action::Show(View::Wifi),
        views: &[],
        short: "",
        help: "Vue Wi-Fi",
    },
    Binding {
        keys: &[Key::Char('2'), Key::Char('é')],
        shown: "2 é",
        action: Action::Show(View::Connections),
        views: &[],
        short: "",
        help: "Vue Connexions",
    },
    Binding {
        keys: &[Key::Char('3'), Key::Char('"')],
        shown: "3 \"",
        action: Action::Show(View::Devices),
        views: &[],
        short: "",
        help: "Vue Appareils",
    },
    Binding {
        keys: &[Key::Char('?')],
        shown: "?",
        action: Action::Help,
        views: &[],
        short: "Aide",
        help: "Afficher cette aide",
    },
    Binding {
        keys: &[Key::Char('q'), Key::Ctrl('c')],
        shown: "q",
        action: Action::Quit,
        views: &[],
        short: "Quitter",
        help: "Quitter ; les connexions restent actives",
    },
];

/// Touches des dialogues, pour l'aide et la documentation.
pub const DIALOG_KEYS: &[(&str, &str)] = &[
    ("Tab ↓ ↑", "Passer d'un champ à l'autre"),
    ("← → Espace", "Changer un choix ou un interrupteur"),
    ("Ctrl+R", "Afficher ou masquer le mot de passe"),
    ("Ctrl+S", "Enregistrer le profil"),
    ("Échap", "Fermer sans enregistrer"),
];

impl Binding {
    pub fn applies_to(&self, view: View) -> bool {
        self.views.is_empty() || self.views.contains(&view)
    }
}

pub fn lookup(key: Key, view: View) -> Option<Action> {
    BINDINGS
        .iter()
        .find(|binding| binding.applies_to(view) && binding.keys.contains(&key))
        .map(|binding| binding.action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aucune_touche_ambigue() {
        for view in View::ALL {
            let mut seen = Vec::new();
            for binding in BINDINGS.iter().filter(|b| b.applies_to(view)) {
                for key in binding.keys {
                    assert!(!seen.contains(key), "{key:?} en double dans {view:?}");
                    seen.push(*key);
                }
            }
        }
    }
}
