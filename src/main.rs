use std::{
    io::{self, IsTerminal},
    process::ExitCode,
};

use clap::Parser;
use hdg_nm::{
    cli::{Cli, Mode},
    gui, terminal,
};

fn main() -> ExitCode {
    let cli = Cli::parse();
    protect_memory();
    let result = match &cli.command {
        Some(Mode::Ui(window)) => gui::open(window.toggle, window.demo),
        Some(Mode::Bridge { demo }) => gui::serve(*demo),
        None if io::stdin().is_terminal() && io::stdout().is_terminal() => terminal::run(&cli),
        None => {
            eprintln!(
                "hdg-nm : un terminal interactif est requis. Ouvrir la fenêtre avec « hdg-nm ui », ou utiliser nmcli dans un script."
            );
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hdg-nm : {error}");
            ExitCode::FAILURE
        }
    }
}

/// Interdit l'image mémoire en cas de plantage, y compris à la fenêtre lancée ensuite : elle
/// conserverait sur le disque les mots de passe saisis.
fn protect_memory() {
    use rustix::process::{Resource, Rlimit, setrlimit};

    let none = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    // Abaisser une limite est toujours permis ; un refus n'empêche pas de travailler.
    let _ = setrlimit(Resource::Core, none);
}
