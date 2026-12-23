# The workspace

A workspace is the `.project/` folder that [`rig init`] creates, plus the agent files you chose next to it (`AGENTS.md`, `CLAUDE.md`). Every file and folder is always created, even when empty:

```text
<project>/
|- AGENTS.md, CLAUDE.md           # tell agents to run `rig skill` at the start of every session
|- .project/
|-- config.yaml                   # workspace settings
|-- README.md                     # index of .project/: what each file is for, when to read it
|-- PROJECT.md                    # general overview, written by the user
|-- ROADMAP.md                    # status, milestones, phases and features
|-- spec/                         # source of truth: wins over notes, forms and issues
|--- design/        DESIGN.md, MODEL.md, areas/
|--- architecture/  ARCHITECTURE.md, CONVENTIONS.md, MODEL.md, areas/
|--- behavior/      BEHAVIOR.md, MODEL.md, areas/
|-- issues/
|--- backlog/ todo/ in-progress/ in-review/ completed/ archived/
|-- notes/
|--- resources/ drafts/ permanent/ assets/
|-- forms/                        # decisions waiting for the user
```

`.project/README.md` inside each workspace explains every file in detail: who maintains it, when to read it and when to change it.

The formats of `config.yaml`, `spec/`, issues, notes, forms and `ROADMAP.md` are described in the [Format] chapter.

## How commands find the workspace

Every command except `init`, `new`, `skill` and `docs` looks for `.project/` in the current folder, then in each parent folder, the way git finds `.git/`. So you can run `rig` from any subfolder of the project.

- If no `.project/` is found, the command fails with ``no .project/ found here or in any parent folder; run `rig init` first``.
- If `.project/` has no `config.yaml`, it fails with `<path> is broken: no config.yaml found`. Restore the file, or write it by hand as [config.yaml](../format/config.md) shows.

[`rig init`]: ../cli/init.md
[Format]: ../format/index.html
