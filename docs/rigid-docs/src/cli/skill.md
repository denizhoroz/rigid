# The skill command

The `skill` command prints the skills that teach an agent how to work with `rig`:

```bash
rig skill
```

With no topic, it prints the entry skill, `rigid`: how to work in a rigid workspace.

Skills are compiled into the binary, so they always match the installed version's commands, and updating `rig` updates them. Nothing is written into the project. The skill's text is printed without its frontmatter.

`skill` works in any folder, even before `rig init`. The rigid block that [`rig init`] writes into `AGENTS.md` points agents to it: "Run `rig skill` at the start of every session and follow it."

#### Specify a topic

Pass a topic to print one skill. The `rigid-` prefix is optional:

```bash
rig skill rigid-issues
rig skill issues
```

An unknown topic fails with a hint to run `rig skill --list`.

#### `--list`

When you use the `--list` flag, `rig` prints every skill with what it is for:

```text
$ rig skill --list
rigid  Work in a project that has a .project/ workspace managed by the rig CLI. Use at the start of every session…
```

Giving a topic together with `--list` is a usage error.

#### Available skills

The current skill is `rigid` (the entry skill). `rigid-notes`, `rigid-forms`, `rigid-issues` and `rigid-spec` are planned.

[`rig init`]: init.md
