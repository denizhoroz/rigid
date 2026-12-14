//! `rig`: creates and manages a `.project/` workspace.

mod cli;
mod commands;
mod templater;
mod workspace;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let cli = cli::Cli::parse();
    let result = match cli.command {
        cli::Command::Init => commands::init::run(),
        cli::Command::New { name, path } => commands::new::run(&name, path.as_deref()),
        cli::Command::Doc { command } => commands::doc::run(command),
        cli::Command::Form { command } => commands::form::run(command),
        cli::Command::Issue { command } => commands::issue::run(command),
        cli::Command::Map { command } => commands::map::run(command),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rig: {e}");
            ExitCode::FAILURE
        }
    }
}
