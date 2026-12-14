# alternatives-layout

> Checked against each tool's official docs/README on 2026-11-30.
> Lines marked `(?)` are referenced in the docs, but the docs do not confirm that the path is exact or that `init` creates it.
> Names in `<angle-brackets>` are placeholders. Names like `add-dark-mode` are examples taken from the docs.

## GitHub Spec Kit

Source: [README](https://github.com/github/spec-kit), [spec-driven.md](https://github.com/github/spec-kit/blob/main/spec-driven.md), [installation](https://github.github.io/spec-kit/installation.html), [artifacts](https://github.github.io/spec-kit/overview/artifacts.html)

```
example-project/
|- .specify/

|-- scripts/
|--- bash/ | powershell/ | python/     # variant matching chosen script type

|-- memory/
|--- constitution.md                   # (?) docs say "memory/constitution.md"

|-- templates/overrides/               # (?) only when overriding templates
|-- presets/<name>/preset.yml          # (?) only when using presets
|-- extensions.yml                     # (?) only when using extension hooks
|-- feature.json                       # active-feature state


|- specs/

|-- 003-chat-system/                   # numbered per feature/branch
|--- spec.md
|--- plan.md
|--- research.md
|--- data-model.md
|--- quickstart.md
|--- contracts/
|--- tasks.md
|--- checklists/requirements.md        # (?) location inside feature folder implied
```

## ~~OpenSpec (v2.x)~~

Source: [README](https://github.com/Fission-AI/OpenSpec), [setup](https://openspec.dev/docs/setup), [project config](https://openspec.dev/docs/project-config)

```
example-project/
|- openspec/
|-- config.yaml                        # project settings and context for the AI
|-- specs/                             # current specs

|-- changes/                           # in-motion changes
|--- add-dark-mode/
|---- proposal.md
|---- specs/
|---- design.md
|---- tasks.md
|--- archive/                          # completed changes move here
|---- 2025-01-23-add-dark-mode/
|- .agents/skills/openspec-*/          # only with `openspec init --scope project`
```

`openspec/project.md` belongs to the legacy (pre-2.0) layout and is no longer created.

## Agent OS (Builder Methods)

Source: [file structure](https://buildermethods.com/agent-os/file-structure)

```
example-project/
|- agent-os/
|-- standards/
|--- api/
|---- response-format.md
|---- error-handling.md
|--- database/
|---- migrations.md
|--- index.yml
|-- specs/
|--- 2026-01-15-1430-user-comments/    # timestamp + feature slug
|---- plan.md
|---- shape.md
|---- standards.md
|---- references.md
|---- visuals/
|-- product/
|--- mission.md
|--- roadmap.md
|--- tech-stack.md
|- .claude/commands/agent-os/
|-- discover-standards.md
|-- index-standards.md
|-- inject-standards.md
|-- plan-product.md
|-- shape-spec.md
```

## Kiro

Source: [steering](https://kiro.dev/docs/steering/), [specs](https://kiro.dev/docs/specs/), [spec best practices](https://kiro.dev/docs/specs/best-practices/), [hooks](https://kiro.dev/docs/hooks/), [MCP config](https://kiro.dev/docs/mcp/configuration/)

```
example-project/
|- .kiro/
|-- steering/
|--- product.md
|--- tech.md
|--- structure.md
|-- specs/
|--- user-authentication/
|---- requirements.md                  # or bugfix.md for bugfix specs
|---- design.md
|---- tasks.md
|-- hooks/
|--- <id>.json
|-- settings/
|--- mcp.json
|- AGENTS.md                           # also read if present
```

## Conductor (Gemini CLI extension)

Source: [README](https://github.com/gemini-cli-extensions/conductor)

```
example-project/
|- conductor/
|-- product.md
|-- product-guidelines.md
|-- tech-stack.md
|-- workflow.md
|-- code_styleguides/
|-- tracks.md
|-- tracks/
|--- <track_id>/
|---- spec.md
|---- plan.md
|---- metadata.json
```

## BMad Method (v7)

Source: [README](https://github.com/bmad-code-org/BMAD-METHOD), [ticket tree](https://docs.bmad-method.org/reference/ticket-tree/), [configuration](https://docs.bmad-method.org/reference/configuration/), [skills and agents](https://docs.bmad-method.org/reference/skills-and-agents/)

```
example-project/
|- _bmad/
|-- config.toml
|-- custom/
|--- config.toml
|--- config.user.toml                  # gitignored
|--- <skill>.toml
|--- <skill>.user.toml                 # gitignored
|-- scripts/
|- _bmad-output/
|-- initiative-<slug>/
|--- initiative-<slug>.md
|--- prd-<slug>/
|--- ux-system-<slug>/
|--- arch-spine-<slug>/
|--- tickets/
|---- tickets.toml
|---- epic-<slug>/
|----- epic-<slug>.md
|----- epic-<slug>-retrospective.md
|----- tickets/
|------ tickets.toml
|------ story-<slug>.md
|------ story-<slug>-plan.md
|-- backlog/                           # standalone tickets with no epic
|- .claude/skills/bmad-*/SKILL.md
```

A `program-<slug>/` level above initiatives is optional. Every container also stores a `.memlog.md`.

## Backlog.md

Source: [README](https://github.com/MrLesk/Backlog.md), [CLI instructions](https://github.com/MrLesk/Backlog.md/blob/main/CLI-INSTRUCTIONS.md), [the repo's own backlog/ folder](https://github.com/MrLesk/Backlog.md/tree/main/backlog)

```
example-project/
|- backlog/                            # or .backlog/ or a custom path
|-- config.yml                         # or backlog.config.yml at project root
|-- tasks/                             # (?) file name pattern not documented
|-- drafts/

|-- docs/
|--- guides/doc-1 - New-Guide.md

|-- decisions/
|-- milestones/

|-- archive/
|--- tasks/
|--- docs/
|--- decisions/

|-- completed/                         # legacy, `backlog doctor --fix` moves it to archive/tasks

|- AGENTS.md / CLAUDE.md               # instruction file created by `backlog init`
```

## Taskmaster AI

Source: [README](https://github.com/eyaltoledano/claude-task-master), [configuration.md](https://github.com/eyaltoledano/claude-task-master/blob/main/docs/configuration.md), [PRD quick start](https://tryhamster.com/docs/taskmaster/getting-started/quick-start/prd-quick)

```
example-project/
|- .taskmaster/
|-- config.json                        # created by `task-master init`

|-- docs/
|--- prd.txt                           # written by you

|-- templates/
|--- example_prd.txt

|-- tasks/
|--- tasks.json                        # (?) generated by `parse-prd`, exact path not documented

|-- reports/                           # (?) contents not documented
|-- state.json                         # created by tagged-system migration
```

## Beads

Source: [README](https://github.com/steveyegge/beads), [quickstart](https://beads.gascity.com/getting-started/quickstart.md), [Dolt architecture](https://beads.gascity.com/architecture/dolt.md)

```
example-project/
|- .beads/
|-- config.yaml                        # tracked by git
|-- embeddeddolt/                      # default (embedded) database
|-- dolt/                              # only in server mode (`bd init --server`)
|-- metadata.json                      # (?) not confirmed for default init
|-- issues.jsonl                       # (?) export only, not the source of truth
|-- .env                               # (?) optional
|- AGENTS.md                           # created/updated by `bd init`
```

## Cline Memory Bank

Source: [Cline docs](https://docs.cline.bot/prompting/cline-memory-bank)

```
example-project/
|- memory-bank/
|-- projectbrief.md
|-- productContext.md
|-- activeContext.md
|-- systemPatterns.md
|-- techContext.md
|-- progress.md
|- .clinerules/
|-- memory-bank.md                     # instructions for the agent
```

## Basic Memory

Source: [README](https://github.com/basicmachines-co/basic-memory)

```
~/basic-memory/                        # default location (other projects via `basic-memory project add`)
|- <note>.md                           # frontmatter + observations + [[wikilink]] relations
~/.basic-memory/
|- config.json
|- basic-memory.log
```

## graphify

Source: [README](https://github.com/Graphify-Labs/graphify)

```
example-project/
|- graphify-out/
|-- graph.html
|-- GRAPH_REPORT.md
|-- graph.json
|- .claude/skills/graphify/SKILL.md    # only with `graphify install --project`
```
