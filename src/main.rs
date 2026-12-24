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
