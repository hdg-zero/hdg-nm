use std::{io::IsTerminal, process::ExitCode};

use clap::Parser;
use hdg_nm::{cli::Cli, terminal};

fn main() -> ExitCode {
    let cli = Cli::parse();
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!("hdg-nm : un terminal interactif est requis. Pour un script, utiliser nmcli.");
        return ExitCode::from(2);
    }
    match terminal::run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hdg-nm : {error}");
            ExitCode::FAILURE
        }
    }
}
