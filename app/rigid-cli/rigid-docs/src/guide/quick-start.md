# Quick start

This chapter walks you through a new project: creating a workspace, planning the roadmap, and filing your first issue.

## Creating a workspace

The [`new`] command creates a folder with a workspace inside:

```bash
rig new my-app
cd my-app
```

If you already have a folder, run [`rig init`] inside it instead.

## Planning the roadmap

Add a milestone, a phase that reaches it, and a feature in that phase:

```bash
rig map milestone add "MVP"
rig map phase add "Core" --goal "Usable CLI" --end-milestones MVP
rig map feature add 1 "Login" --milestone MVP
rig map current 1
```

A new `ROADMAP.md` is empty, so `Core` becomes phase 1. To see the overview, run [`rig map`] with no subcommand:

```bash
rig map
```

## Tracking work

Create an issue for the feature, which is number 1.1 in the overview:

```bash
rig issue new "Add login" --name "Login" --type feature --author agent --feature 1.1 --label auth
```

The CLI prints the new issue's ID. The ID is random, so yours will be different:

```text
Created i-0gh6 in issues/backlog/
```

List the open issues, then move the new one to `todo` using the ID it printed:

```bash
rig issue list
rig issue move i-0gh6 todo
```

See [the issue command] for the full workflow.

[`new`]: ../cli/new.md
[`rig init`]: ../cli/init.md
[`rig map`]: ../cli/map.md
[the issue command]: ../cli/issue.md
