# Introduction

<style>
    .rig-version {
        position: absolute;
        right: 20px;
        top: 60px;
        background-color: var(--theme-popup-bg);
        border-radius: 8px;
        padding: 2px 5px 2px 5px;
        border: 1px solid var(--theme-popup-border);
        font-size: 0.9em;
    }
</style>

<div class="rig-version">
Version: 0.1.0
</div>

**rigid** is a command line tool that creates and manages a `.project/` folder: one place in a repository where a user and an AI agent keep the project's spec, roadmap, issues, notes and open decisions as plain Markdown files.

The `rig` CLI writes the structured parts (IDs, numbers, statuses, file moves), so files stay in a format that both people and agents can rely on. Free text such as descriptions, plans and comments stays editable by hand.

* One [workspace] that holds the spec, roadmap, issues, notes and forms
* A [roadmap] of milestones, phases and features in `ROADMAP.md`
* [Issues] that move through a fixed workflow, one file each
* [Forms] that turn open decisions into multiple-choice questions for the user
* [Notes] for research and reference material
* [Skills] compiled into the binary that teach an agent how to use `rig`

This guide documents `rig` 0.1.0. Every new command, flag or file format is added here.

[workspace]: guide/workspace.md
[roadmap]: cli/map.md
[Issues]: cli/issue.md
[Forms]: cli/form.md
[Notes]: cli/note.md
[Skills]: cli/skill.md

## Contributing

If you'd like to work on `rig` itself, read [For developers](for_developers/index.html): it covers how the crate is laid out, how to build and test it, and the rules the code keeps.
