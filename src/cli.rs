//! Ligne de commande.

use clap::{Parser, ValueEnum};

use crate::app::View;

/// Interface NetworkManager en mode texte.
///
/// Gère le Wi-Fi, les profils de connexion et les appareils au clavier ou à la souris.
/// Presser « ? » dans l'interface pour la liste des raccourcis.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "hdg-nm",
    version,
    disable_help_flag = true,
    disable_version_flag = true,
    help_template = "{about-with-newline}\nUsage : {usage}\n\nOptions :\n{options}{after-help}",
    after_help = "Variables d'environnement :\n  NO_COLOR   Désactive les couleurs"
)]
pub struct Cli {
    /// Vue affichée au démarrage
    #[arg(
        short = 'V',
        long,
        value_enum,
        value_name = "VUE",
        default_value = "wifi",
        hide_default_value = true,
        hide_possible_values = true,
        help = "Vue de départ : wifi, connexions ou appareils"
    )]
    pub vue: Start,

    /// Remplace les icônes Nerd Font par des caractères courants
    #[arg(short, long)]
    pub simple: bool,

    /// Lance une démonstration sans toucher au réseau
    #[arg(short, long)]
    pub demo: bool,

    /// Affiche cette aide
    #[arg(short = 'h', long = "help", action = clap::ArgAction::Help)]
    help: Option<bool>,

    /// Affiche la version
    #[arg(short = 'v', long = "version", action = clap::ArgAction::Version)]
    version: Option<bool>,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Start {
    Wifi,
    Connexions,
    Appareils,
}

impl From<Start> for View {
    fn from(start: Start) -> Self {
        match start {
            Start::Wifi => Self::Wifi,
            Start::Connexions => Self::Connections,
            Start::Appareils => Self::Devices,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    #[test]
    fn definition_coherente() {
        super::Cli::command().debug_assert();
    }
}
