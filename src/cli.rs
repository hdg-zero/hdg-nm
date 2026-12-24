//! Ligne de commande.

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::app::View;

/// Gestionnaire NetworkManager, en fenêtre ou en mode texte.
///
/// Gère le Wi-Fi, les profils de connexion et les appareils au clavier ou à la souris.
/// Sans commande, ouvre le mode texte ; presser « ? » pour la liste des raccourcis.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "hdg-nm",
    version,
    disable_help_flag = true,
    disable_version_flag = true,
    disable_help_subcommand = true,
    args_conflicts_with_subcommands = true,
    subcommand_value_name = "COMMANDE",
    help_template = "{about-with-newline}\nUsage : {usage}\n\nCommandes :\n{subcommands}\n\nOptions :\n{options}{after-help}",
    after_help = "Variables d'environnement :\n  NO_COLOR        Désactive les couleurs du mode texte\n  HDG_NM_OPAQUE   À 1, donne un fond plein à la fenêtre"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Mode>,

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

#[derive(Clone, Debug, Subcommand)]
pub enum Mode {
    /// Ouvre la fenêtre
    #[command(
        disable_help_flag = true,
        help_template = "{about-with-newline}\nUsage : {usage}\n\nOptions :\n{options}"
    )]
    Ui(Window),

    /// Relie la fenêtre à NetworkManager
    #[command(hide = true, disable_help_flag = true)]
    Bridge {
        #[arg(long)]
        demo: bool,
    },
}

#[derive(Clone, Debug, Args)]
pub struct Window {
    /// Ferme la fenêtre si elle est ouverte
    #[arg(short, long)]
    pub toggle: bool,

    /// Lance une démonstration sans toucher au réseau
    #[arg(short, long)]
    pub demo: bool,

    /// Affiche cette aide
    #[arg(short = 'h', long = "help", action = clap::ArgAction::Help)]
    help: Option<bool>,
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
