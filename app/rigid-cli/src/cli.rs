//! Command-line arguments. The doc comments here are the `--help` text.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rig", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create the .project/ workspace in the current folder.
    #[command(visible_alias = "here")]
    Init,
    /// Create a new folder named <name> with the .project/ workspace inside.
    New {
        /// Project name: the name of the folder to create, e.g. my-app.
        name: String,
        /// Folder to create it in; defaults to the current folder.
        path: Option<PathBuf>,
    },
    /// Work with docs in .project/docs/.
    Doc {
        #[command(subcommand)]
        command: DocCommand,
    },
    /// Work with decision forms in .project/forms/.
    Form {
        #[command(subcommand)]
        command: FormCommand,
    },
}

#[derive(Subcommand)]
pub enum FormCommand {
    /// Create a form in forms/ from the template. Used by the agent only.
    New {
        /// Form name: the file name, with or without .md.
        name: String,
        /// Why the decision is needed, what it affects, and which issues it blocks.
        #[arg(long)]
        context: String,
    },
    /// Append a question to the form: `rig form add <name> <question> <choice>...`.
    Add {
        /// Form name: the file name, with or without .md.
        name: String,
        /// The question.
        question: String,
        /// Two or more choices; they get letters A, B, C... and Other: is added last.
        #[arg(required = true)]
        choices: Vec<String>,
        /// Letter of the recommended choice, marked [R].
        #[arg(long)]
        recommended: String,
    },
    /// Replace a question and clear its answer: `rig form edit <name> <number> ...`.
    Edit {
        /// Form name: the file name, with or without .md.
        name: String,
        /// Number of the question to replace.
        number: usize,
        /// The new question.
        question: String,
        /// The new choices.
        #[arg(required = true)]
        choices: Vec<String>,
        /// Letter of the recommended choice, marked [R].
        #[arg(long)]
        recommended: String,
    },
    /// List forms with their status: waiting, answered or empty.
    List,
    /// Delete an applied form and remove it from blocked_by in issues.
    Delete {
        /// Form name: the file name, with or without .md.
        name: String,
    },
}

#[derive(Subcommand)]
pub enum DocCommand {
    /// List docs with their title and summary (all folders unless filtered).
    List {
        /// All folders (the default).
        #[arg(long)]
        all: bool,
        /// Only docs/resources/.
        #[arg(long)]
        resources: bool,
        /// Only docs/drafts/.
        #[arg(long)]
        drafts: bool,
        /// Only docs/permanent/.
        #[arg(long)]
        permanent: bool,
    },
    /// Move a finished draft from docs/drafts/ to docs/permanent/.
    Promote {
        /// Doc name: the file name, with or without .md.
        name: String,
    },
    /// Create a resource in docs/resources/ from the doc template.
    Resource {
        /// Doc name: the file name, with or without .md.
        name: String,
    },
    /// Create a draft in docs/drafts/ from the doc template.
    Draft {
        /// Doc name: the file name, with or without .md.
        name: String,
    },
    /// Delete a doc and list the files that still link to it.
    Delete {
        /// Doc name: the file name, with or without .md.
        name: String,
    },
}
