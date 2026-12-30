//! `rig`: creates and manages a `.project/` workspace.

mod cli;
mod commands;
mod skills;
mod templater;
mod workspace;

use std::io::Write as _;
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    let cli = cli::Cli::parse();
    let result = match cli.command {
        cli::Command::Init { agent } => commands::init::run(agent),
        cli::Command::New { name, path, agent } => {
            commands::new::run(&name, path.as_deref(), agent)
        }
        cli::Command::Note { command } => commands::note::run(command),
        cli::Command::Form { command } => commands::form::run(command),
        cli::Command::Issue { command } => commands::issue::run(command),
        cli::Command::Map { command } => commands::map::run(command),
        cli::Command::Project { command } => commands::project::run(command),
        cli::Command::Skill { topic, list } => commands::skill::run(topic.as_deref(), list),
        cli::Command::Docs { page, book } => commands::docs::run(page.as_deref(), book),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        // The reader stopped early, like `rig docs | head`: nothing is wrong.
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr().lock(), "rig: {e}");
            ExitCode::FAILURE
        }
    }
}
