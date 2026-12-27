//! Command-line arguments. The doc comments here are the `--help` text.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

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
    Init {
        /// Agent files that get the rigid block, like `--agent agents claude`; `--agent` alone
        /// picks none. Without it, a terminal asks, and anything else gets AGENTS.md.
        #[arg(long, value_enum, num_args = 0..)]
        agent: Option<Vec<AgentFile>>,
    },
    /// Create a new folder named <name> with the .project/ workspace inside.
    New {
        /// Project name: the name of the folder to create.
        name: String,
        /// Folder to create it in; defaults to the current folder.
        path: Option<PathBuf>,
        /// Agent files that get the rigid block, like `--agent agents claude`; `--agent` alone
        /// picks none. Without it, a terminal asks, and anything else gets AGENTS.md.
        #[arg(long, value_enum, num_args = 0..)]
        agent: Option<Vec<AgentFile>>,
    },
    /// Work with notes in .project/notes/.
    Note {
        #[command(subcommand)]
        command: NoteCommand,
    },
    /// Work with decision forms in .project/forms/.
    Form {
        #[command(subcommand)]
        command: FormCommand,
    },
    /// Work with issues in .project/issues/.
    Issue {
        #[command(subcommand)]
        command: IssueCommand,
    },
    /// Print a skill: how agents work with rig. With no topic, prints the entry skill.
    Skill {
        /// Skill to print, like `rigid-issues` or just `issues`.
        topic: Option<String>,
        /// List the skills with what each is for.
        #[arg(long, conflicts_with = "topic")]
        list: bool,
    },
    /// Print a page of the rig documentation. With no page, lists the pages.
    Docs {
        /// Page to print, like `cli/form` or `format/issue`.
        page: Option<String>,
        /// Open the documentation as a book in the browser.
        #[arg(long, conflicts_with = "page")]
        book: bool,
    },
    /// Read or change ROADMAP.md. With no subcommand, prints an overview.
    #[command(visible_alias = "roadmap")]
    Map {
        #[command(subcommand)]
        command: Option<MapCommand>,
    },
    /// Track whether PROJECT.md changed since its last sync.
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
}

#[derive(Subcommand)]
pub enum ProjectCommand {
    /// Say whether PROJECT.md is in sync, changed, or never synced.
    Status,
    /// Mark the current PROJECT.md as applied to the roadmap, issues and spec.
    Sync,
}

#[derive(Subcommand)]
pub enum MapCommand {
    /// Set **Current Phase:** to a phase.
    Current {
        /// Phase number.
        #[arg(value_parser = phase_number)]
        phase: usize,
    },
    /// Work with milestones.
    Milestone {
        #[command(subcommand)]
        command: MilestoneCommand,
    },
    /// Work with phases.
    Phase {
        #[command(subcommand)]
        command: PhaseCommand,
    },
    /// Work with features.
    Feature {
        #[command(subcommand)]
        command: FeatureCommand,
    },
}

#[derive(Subcommand)]
pub enum MilestoneCommand {
    /// Add a milestone to the Milestones list.
    Add {
        /// Milestone name.
        name: String,
    },
}

#[derive(Subcommand)]
pub enum PhaseCommand {
    /// Add a phase with the next free number. It starts as Planned.
    Add {
        /// Phase name.
        name: String,
        /// One line on what the phase is.
        #[arg(long)]
        description: Option<String>,
        /// One line on what the phase must achieve.
        #[arg(long)]
        goal: Option<String>,
        /// Number of the phase this one waits for.
        #[arg(long, value_parser = phase_number)]
        depends: Option<usize>,
        /// Milestones reached at the end of this phase.
        #[arg(long, num_args = 1..)]
        end_milestones: Vec<String>,
    },
    /// Change a phase. Only the fields given change.
    Set {
        /// Phase number.
        #[arg(value_parser = phase_number)]
        number: usize,
        /// New phase name.
        #[arg(long)]
        name: Option<String>,
        /// One line on what the phase is.
        #[arg(long)]
        description: Option<String>,
        /// One line on what the phase must achieve.
        #[arg(long)]
        goal: Option<String>,
        #[arg(long)]
        status: Option<Status>,
        /// Number of the phase this one waits for.
        #[arg(long, value_parser = phase_number)]
        depends: Option<usize>,
        /// Milestones reached at the end of this phase.
        #[arg(long, num_args = 1..)]
        end_milestones: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum FeatureCommand {
    /// Add a feature with the next free number in a phase. It starts as Planned.
    Add {
        /// Number of the phase it belongs to.
        #[arg(value_parser = phase_number)]
        phase: usize,
        /// Feature name.
        name: String,
        /// One line on what the feature is.
        #[arg(long)]
        description: Option<String>,
        /// Number of the feature this one waits for, like 1.2.
        #[arg(long, value_parser = feature_number)]
        depends: Option<(usize, usize)>,
        /// The milestone this feature counts toward.
        #[arg(long)]
        milestone: Option<String>,
    },
    /// Change a feature. Only the fields given change.
    Set {
        /// Feature number, like 1.2.
        #[arg(value_parser = feature_number)]
        number: (usize, usize),
        /// New feature name.
        #[arg(long)]
        name: Option<String>,
        /// One line on what the feature is.
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        status: Option<Status>,
        /// Number of the feature this one waits for, like 1.2.
        #[arg(long, value_parser = feature_number)]
        depends: Option<(usize, usize)>,
        /// The milestone this feature counts toward.
        #[arg(long)]
        milestone: Option<String>,
    },
}

/// Status of a phase or feature.
#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Status {
    Planned,
    InProgress,
    Completed,
}

impl Status {
    /// The text written in ROADMAP.md.
    pub fn text(self) -> &'static str {
        match self {
            Status::Planned => "Planned",
            Status::InProgress => "In Progress",
            Status::Completed => "Completed",
        }
    }
}

/// Parses a phase number: `2`, or `Phase 2` as ROADMAP.md writes it.
fn phase_number(text: &str) -> Result<usize, String> {
    without_word(text, "Phase ")
        .parse()
        .map_err(|_| format!("{text:?} is not a phase number like 2"))
}

/// Drops `word` from the start of `text`, in any letter case.
fn without_word<'a>(text: &'a str, word: &str) -> &'a str {
    match text.split_at_checked(word.len()) {
        Some((start, rest)) if start.eq_ignore_ascii_case(word) => rest,
        _ => text,
    }
}

/// Parses a feature number, `1.2` or `Feature 1.2`, into (phase, feature).
pub fn feature_number(text: &str) -> Result<(usize, usize), String> {
    without_word(text, "Feature ")
        .split_once('.')
        .and_then(|(phase, feature)| Some((phase.parse().ok()?, feature.parse().ok()?)))
        .ok_or_else(|| format!("{text:?} is not a feature number like 1.2"))
}

/// An agent instruction file that gets the rigid block.
#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum AgentFile {
    /// AGENTS.md: read by Codex, Cursor, Zed and most other agents.
    Agents,
    /// CLAUDE.md: read by Claude Code.
    Claude,
}

impl AgentFile {
    /// The file name, in the project root.
    pub fn file(self) -> &'static str {
        match self {
            AgentFile::Agents => "AGENTS.md",
            AgentFile::Claude => "CLAUDE.md",
        }
    }
}

#[derive(Subcommand)]
pub enum IssueCommand {
    /// Create an issue in issues/backlog/ and print its ID.
    New {
        /// One-line title.
        title: String,
        /// Issue type; it decides the sections of the issue.
        #[arg(long = "type", value_enum)]
        kind: IssueType,
        /// Who creates it: a GitHub username, or `agent`.
        #[arg(long)]
        author: String,
        #[arg(long, value_enum, default_value = "medium")]
        priority: Priority,
        #[command(flatten)]
        fields: IssueFields,
    },
    /// List issues. With no --status, lists all but completed and archived.
    List {
        #[arg(long, value_enum)]
        status: Option<IssueStatus>,
        #[arg(long = "type", value_enum)]
        kind: Option<IssueType>,
        #[arg(long)]
        label: Option<String>,
    },
    /// Change fields of an issue. List flags replace the whole list.
    Set {
        /// Issue ID, like i-g3js.
        id: String,
        /// One-line title.
        #[arg(long)]
        title: Option<String>,
        #[arg(long, value_enum)]
        priority: Option<Priority>,
        #[command(flatten)]
        fields: IssueFields,
    },
    /// Move an issue one step: backlog, todo, in-progress, in-review. Only
    /// `rig issue approve` moves it on to completed, and only `rig issue reject` sends it
    /// back to in-progress.
    #[command(allow_missing_positional = true)]
    #[command(group(clap::ArgGroup::new("which").required(true).args(["id", "feature"])))]
    Move {
        /// Issue ID, like i-g3js.
        id: Option<String>,
        #[arg(value_enum)]
        status: IssueStatus,
        /// Move every issue of this roadmap feature, like 1.2, that can make the step.
        #[arg(long, value_parser = feature_number)]
        feature: Option<(usize, usize)>,
    },
    /// Approve a reviewed issue: in-review → completed.
    Approve {
        /// Issue ID, like i-g3js.
        id: String,
    },
    /// Send a reviewed issue back to be fixed: in-review → in-progress.
    Reject {
        /// Issue ID, like i-g3js.
        id: String,
        /// What is wrong; added to the issue as a comment.
        #[arg(long, allow_hyphen_values = true)]
        reason: String,
    },
    /// Move an issue to archived/ and record why.
    Archive {
        /// Issue ID, like i-g3js.
        id: String,
        /// Why it is dropped: won't fix, duplicate or obsolete.
        #[arg(long, allow_hyphen_values = true)]
        reason: String,
        /// The issue this one duplicates.
        #[arg(long)]
        duplicate_of: Option<String>,
    },
    /// Add a comment at the end of the issue's Comments section.
    Comment {
        /// Issue ID, like i-g3js.
        id: String,
        /// The comment text.
        #[arg(allow_hyphen_values = true)]
        text: String,
        /// Who writes it: a GitHub username, or `agent`.
        #[arg(long)]
        author: String,
    },
}

/// Fields that `rig issue new` and `rig issue set` both take.
#[derive(Args)]
pub struct IssueFields {
    /// Very short name for people, like "Email login", up to 30 characters. `--name=` clears it.
    #[arg(long)]
    pub name: Option<String>,
    /// Product area, like auth. `--area=` clears it.
    #[arg(long)]
    pub area: Option<String>,
    /// Parent issue ID. `--parent=` clears it.
    #[arg(long)]
    pub parent: Option<String>,
    /// Roadmap feature number, like 1.2. `--feature=` clears it.
    #[arg(long)]
    pub feature: Option<String>,
    /// Issue IDs and form names that block it. No values clears the list.
    #[arg(long, num_args = 0..)]
    pub blocked_by: Option<Vec<String>>,
    /// Labels. No values clears the list.
    #[arg(long, num_args = 0..)]
    pub label: Option<Vec<String>>,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum IssueType {
    Task,
    Bug,
    Feature,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum Priority {
    High,
    Medium,
    Low,
}

/// A yes or no value, written as `yes` or `no`.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum YesNo {
    Yes,
    No,
}

/// An issue's status: the name of the folder it is in.
#[derive(Clone, Copy, PartialEq, ValueEnum)]
pub enum IssueStatus {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Completed,
    Archived,
}

#[derive(Subcommand)]
pub enum FormCommand {
    /// Create a form in forms/ from the template. Used by the agent only.
    New {
        /// Form name: the file name, with or without .md.
        name: String,
        /// Why the decision is needed, what it affects, and which issues it blocks.
        #[arg(long, allow_hyphen_values = true)]
        context: String,
        /// Who asks: a GitHub username, or `agent`.
        #[arg(long)]
        author: String,
    },
    /// Append a question to the form: `rig form add <name> <question> <choice>...`.
    Add {
        /// Form name: the file name, with or without .md.
        name: String,
        /// The question.
        question: String,
        /// Two or more choices; they get letters A, B, C... and Other: is added last.
        #[arg(required = true, num_args = 1..)]
        choices: Vec<String>,
        /// Letter of the recommended choice, marked [R].
        #[arg(long)]
        recommended: String,
    },
    /// Change a question that is not answered yet. Only the parts given change.
    Edit {
        /// Form name: the file name, with or without .md.
        name: String,
        /// Question number.
        number: usize,
        /// New question text.
        #[arg(long)]
        question: Option<String>,
        /// New choices; they replace all choices. Needs --recommended.
        #[arg(long, num_args = 1..)]
        choices: Option<Vec<String>>,
        /// Letter of the recommended choice, marked [R].
        #[arg(long)]
        recommended: Option<String>,
        /// Allow changing an answered question; its answer is cleared.
        #[arg(long)]
        discard_answer: bool,
    },
    /// Remove a question that no longer applies. Other questions keep their numbers.
    Remove {
        /// Form name: the file name, with or without .md.
        name: String,
        /// Question number.
        number: usize,
        /// Allow removing an answered question and its answer.
        #[arg(long)]
        discard_answer: bool,
    },
    /// List forms with their status: waiting, answered or empty.
    List,
    /// Mark whether the agent will add more questions after the ones in the form.
    Set {
        /// Form name: the file name, with or without .md.
        name: String,
        /// yes: no more questions will be added. no: another round may follow.
        #[arg(long, value_enum)]
        completed: YesNo,
    },
    /// Delete an applied form and remove it from blocked_by in issues.
    Delete {
        /// Form name: the file name, with or without .md.
        name: String,
    },
}

#[derive(Subcommand)]
pub enum NoteCommand {
    /// List notes with their title and summary (all folders unless filtered).
    List {
        /// Only notes/resources/.
        #[arg(long)]
        resources: bool,
        /// Only notes/drafts/.
        #[arg(long)]
        drafts: bool,
        /// Only notes/permanent/.
        #[arg(long)]
        permanent: bool,
    },
    /// Move a finished draft from notes/drafts/ to notes/permanent/.
    Promote {
        /// Note name: the file name, with or without .md.
        name: String,
    },
    /// Create a resource in notes/resources/ from the note template.
    Resource {
        /// Note name: the file name, with or without .md.
        name: String,
    },
    /// Create a draft in notes/drafts/ from the note template.
    Draft {
        /// Note name: the file name, with or without .md.
        name: String,
    },
    /// Delete a note and list the files that still link to it.
    Delete {
        /// Note name: the file name, with or without .md.
        name: String,
    },
}
