//! End-to-end tests: each one runs the built `rig` binary in a fresh temp folder.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

/// Returns a new, empty folder whose name is unique to this test run.
fn fresh_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = env::temp_dir().join(format!("rig-test-{tag}-{}-{nanos}", process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `rig` with `args` inside `dir`.
fn rig(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rig"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// Returns the stdout of a run that must have succeeded.
fn ok(output: Output) -> String {
    assert!(
        output.status.success(),
        "rig failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// Returns the stderr of a run that must have failed with exit code 1.
fn failed(output: Output) -> String {
    assert_eq!(
        output.status.code(),
        Some(1),
        "rig should fail with exit code 1"
    );
    String::from_utf8(output.stderr).unwrap()
}

/// Returns a workspace with a draft, a resource that links to it, and a doc without
/// frontmatter.
fn workspace_with_docs(tag: &str) -> PathBuf {
    let dir = fresh_dir(tag);
    ok(rig(&dir, &["init"]));
    let docs = dir.join(".project/docs");
    fs::write(
        docs.join("drafts/auth-flow.md"),
        "---\ntitle: \"Auth: flow\"\nsummary: How login works.\n---\nBody\n",
    )
    .unwrap();
    fs::write(
        docs.join("resources/oauth-spec.md"),
        "---\ntitle: OAuth spec\nsummary: The RFC.\n---\nSee [[auth-flow|flow]].\n",
    )
    .unwrap();
    fs::write(docs.join("permanent/no-meta.md"), "# Plain\n").unwrap();
    dir
}

#[test]
fn init_creates_tree_and_is_idempotent() {
    let dir = fresh_dir("init");
    assert_eq!(
        ok(rig(&dir, &["init"])).trim(),
        "Created .project/ (13 files, 0 skipped)"
    );

    let project = dir.join(".project");
    for sub in [
        "forms",
        "docs/assets",
        "issues/archived",
        "spec/behavior/areas",
    ] {
        assert!(project.join(sub).is_dir(), "{sub} should be a folder");
    }
    for file in ["config.yaml", "spec/design/MODEL.md"] {
        assert_eq!(
            fs::read(project.join(file)).unwrap().len(),
            0,
            "{file} should be empty"
        );
    }
    let agents = fs::read_to_string(dir.join("AGENTS.md")).unwrap();
    assert!(
        agents.starts_with("<!-- rigid:start -->")
            && agents.ends_with(
                "<!-- rigid:end -->
"
            ),
        "{agents}"
    );

    fs::write(project.join("PROJECT.md"), "edited").unwrap();
    assert_eq!(
        ok(rig(&dir, &["here"])).trim(),
        "Created .project/ (0 files, 13 skipped)"
    );
    assert_eq!(
        fs::read_to_string(project.join("PROJECT.md")).unwrap(),
        "edited"
    );
}

#[test]
fn init_leaves_existing_agents_md_alone() {
    let dir = fresh_dir("agents");
    fs::write(dir.join("AGENTS.md"), "# Mine\n").unwrap();
    assert_eq!(
        ok(rig(&dir, &["init"])).trim(),
        "Created .project/ (12 files, 1 skipped)"
    );
    assert_eq!(
        fs::read_to_string(dir.join("AGENTS.md")).unwrap(),
        "# Mine\n"
    );
}

#[test]
fn new_creates_folder_with_workspace() {
    let dir = fresh_dir("new");
    ok(rig(&dir, &["new", "my-app", "a"]));
    let app = dir.join("a/my-app");
    assert!(
        app.join(".project/issues/backlog").is_dir(),
        "the workspace should exist"
    );
    assert!(app.join("AGENTS.md").is_file(), "AGENTS.md should exist");
}

#[test]
fn new_defaults_to_current_folder() {
    let dir = fresh_dir("new-here");
    ok(rig(&dir, &["new", "my-app"]));
    assert!(dir.join("my-app/.project").is_dir());
}

#[test]
fn new_refuses_path_as_name() {
    let dir = fresh_dir("new-bad-name");
    for name in ["a/my-app", ".."] {
        let stderr = failed(rig(&dir, &["new", name]));
        assert!(stderr.contains("not a valid project name"), "{stderr}");
    }
}

#[test]
fn new_refuses_existing_folder() {
    let dir = fresh_dir("new-exists");
    fs::create_dir(dir.join("taken")).unwrap();
    fs::write(dir.join("taken/keep.txt"), "x").unwrap();
    let stderr = failed(rig(&dir, &["new", "taken"]));
    assert!(stderr.contains("already exists"), "{stderr}");
    assert!(
        !dir.join("taken/.project").exists(),
        "the existing folder must stay untouched"
    );
}

#[test]
fn doc_list_shows_title_summary_and_filters() {
    let dir = workspace_with_docs("doc-list");
    let all = ok(rig(&dir, &["doc", "list"]));
    assert!(
        all.contains("drafts/auth-flow") && all.contains("Auth: flow - How login works."),
        "{all}"
    );
    assert!(
        all.contains("resources/oauth-spec") && all.contains("permanent/no-meta"),
        "{all}"
    );

    // Runs from a subfolder: rig finds .project/ in a parent.
    let drafts = ok(rig(
        &dir.join(".project/issues"),
        &["doc", "list", "--drafts"],
    ));
    assert!(
        drafts.contains("drafts/auth-flow") && !drafts.contains("oauth-spec"),
        "{drafts}"
    );
}

#[test]
fn doc_promote_moves_draft_once() {
    let dir = workspace_with_docs("doc-promote");
    ok(rig(&dir, &["doc", "promote", "auth-flow.md"]));
    assert!(
        dir.join(".project/docs/permanent/auth-flow.md").is_file(),
        "should be moved here"
    );
    assert!(
        !dir.join(".project/docs/drafts/auth-flow.md").exists(),
        "should be gone from here"
    );

    let stderr = failed(rig(&dir, &["doc", "promote", "auth-flow"]));
    assert!(stderr.contains("already in docs/permanent/"), "{stderr}");
}

#[test]
fn doc_delete_reports_files_that_link_to_it() {
    let dir = workspace_with_docs("doc-delete");
    let stdout = ok(rig(&dir, &["doc", "delete", "auth-flow"]));
    assert!(
        !dir.join(".project/docs/drafts/auth-flow.md").exists(),
        "the doc should be deleted"
    );
    assert!(stdout.contains("docs/resources/oauth-spec.md"), "{stdout}");

    failed(rig(&dir, &["doc", "delete", "auth-flow"]));
}

#[test]
fn doc_commands_need_a_workspace() {
    let dir = fresh_dir("no-workspace");
    let stderr = failed(rig(&dir, &["doc", "list"]));
    assert!(stderr.contains("rig init"), "{stderr}");
}

#[test]
fn doc_draft_and_resource_use_the_template() {
    let dir = fresh_dir("doc-new");
    ok(rig(&dir, &["init"]));
    ok(rig(&dir, &["doc", "draft", "auth-flow"]));
    ok(rig(&dir, &["doc", "resource", "oauth-rfc.md"]));

    let draft = fs::read_to_string(dir.join(".project/docs/drafts/auth-flow.md")).unwrap();
    assert!(
        draft.contains("title: \"Auth flow\"")
            && draft.contains("# Auth flow")
            && !draft.contains("source:"),
        "{draft}"
    );
    let resource = fs::read_to_string(dir.join(".project/docs/resources/oauth-rfc.md")).unwrap();
    assert!(
        resource.contains("kind: research")
            && resource.contains("source:")
            && resource.contains("> Resource:"),
        "{resource}"
    );

    // The created frontmatter must parse: doc list shows the titles, not "bad frontmatter".
    let list = ok(rig(&dir, &["doc", "list"]));
    assert!(
        list.contains("Auth flow")
            && list.contains("Oauth rfc")
            && !list.contains("bad frontmatter"),
        "{list}"
    );

    // Names are unique across docs/: a resource cannot reuse a draft's name.
    let stderr = failed(rig(&dir, &["doc", "resource", "auth-flow"]));
    assert!(stderr.contains("must be unique"), "{stderr}");

    failed(rig(&dir, &["doc", "draft", "../escape"]));
}

#[test]
fn doc_delete_and_promote_stay_inside_docs() {
    let dir = workspace_with_docs("doc-escape");
    for args in [
        ["doc", "delete", "../../ROADMAP"],
        ["doc", "promote", "../../ROADMAP"],
        ["doc", "delete", "../../../AGENTS"],
    ] {
        let stderr = failed(rig(&dir, &args));
        assert!(stderr.contains("invalid name"), "{args:?}: {stderr}");
    }
    assert!(
        dir.join(".project/ROADMAP.md").is_file(),
        "ROADMAP.md must survive"
    );
    assert!(dir.join("AGENTS.md").is_file(), "AGENTS.md must survive");
}

#[test]
fn form_lifecycle_new_add_edit_list_delete() {
    let dir = fresh_dir("form");
    ok(rig(&dir, &["init"]));
    let form = dir.join(".project/forms/auth-provider.md");

    ok(rig(
        &dir,
        &[
            "form",
            "new",
            "auth-provider",
            "--context",
            "Login needs a provider.",
        ],
    ));
    assert_eq!(
        ok(rig(&dir, &["form", "list"])).trim(),
        "auth-provider  empty"
    );

    let add = [
        "form",
        "add",
        "auth-provider",
        "Which provider?",
        "Email",
        "GitHub",
        "--recommended",
        "B",
    ];
    assert!(ok(rig(&dir, &add)).contains("question 1"));
    ok(rig(
        &dir,
        &[
            "form",
            "add",
            "auth-provider",
            "Keep sessions?",
            "Yes",
            "No",
            "--recommended",
            "A",
        ],
    ));
    let text = fs::read_to_string(&form).unwrap();
    assert!(
        text.contains("Login needs a provider.") && text.contains("- **B.** GitHub [R]"),
        "{text}"
    );
    assert!(
        text.contains("## 2. Keep sessions?") && text.contains("- **C.** Other:"),
        "{text}"
    );

    // The user answers question 1; question 2 is still open.
    fs::write(&form, text.replacen("\nAnswer:\n", "\nAnswer: B\n", 1)).unwrap();
    let list = ok(rig(&dir, &["form", "list"]));
    assert!(list.contains("waiting (1/2 answered)"), "{list}");

    // Editing an answered question replaces it and clears the answer.
    let edit = [
        "form",
        "edit",
        "auth-provider",
        "1",
        "Which login?",
        "Email",
        "SSO",
        "--recommended",
        "A",
    ];
    ok(rig(&dir, &edit));
    let text = fs::read_to_string(&form).unwrap();
    assert!(
        text.contains("## 1. Which login?\n") && !text.contains("Answer: B"),
        "{text}"
    );
    assert!(
        text.contains("## 2. Keep sessions?"),
        "question 2 must survive: {text}"
    );

    // Deleting the form removes it from blocked_by in issues.
    let issue = dir.join(".project/issues/todo/i-a6f3-login.md");
    fs::write(
        &issue,
        "---\nid: i-a6f3\nblocked_by: [auth-provider, i-q9d4]\n---\nBody\n",
    )
    .unwrap();
    ok(rig(&dir, &["form", "delete", "auth-provider"]));
    assert!(!form.exists(), "the form should be deleted");
    let issue_text = fs::read_to_string(&issue).unwrap();
    assert!(
        issue_text.contains("blocked_by: [i-q9d4]\n"),
        "{issue_text}"
    );
}

#[test]
fn form_rejects_bad_input() {
    let dir = fresh_dir("form-bad");
    ok(rig(&dir, &["init"]));
    ok(rig(&dir, &["form", "new", "pick", "--context", "x"]));

    // Subcommand words are plain form names now.
    ok(rig(&dir, &["form", "new", "list", "--context", "x"]));
    let missing = failed(rig(
        &dir,
        &["form", "add", "nope", "Q", "a", "b", "--recommended", "A"],
    ));
    assert!(missing.contains("no form named nope"), "{missing}");
    let other = failed(rig(
        &dir,
        &["form", "add", "pick", "Q", "a", "b", "--recommended", "C"],
    ));
    assert!(other.contains("--recommended must be one of"), "{other}");
    let number = failed(rig(
        &dir,
        &[
            "form",
            "edit",
            "pick",
            "3",
            "Q",
            "a",
            "b",
            "--recommended",
            "A",
        ],
    ));
    assert!(number.contains("has no question 3"), "{number}");
}
