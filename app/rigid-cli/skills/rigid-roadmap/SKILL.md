---
name: rigid-roadmap
description: Plan and maintain `.project/ROADMAP.md` in a rigid workspace (milestones, phases, features, their status and the current phase). Use when the user asks for a plan or what to work on next, when an answered form decides scope, and when issues of a roadmap feature start or are completed.
---

# Managing the roadmap

The roadmap is the plan above the issues. It says what gets built, in which order, and how the user will know it is done. Issues say how each piece gets built.

| Part | What it is | Numbered |
|---|---|---|
| Milestone | A result the user can check: `User can sign up and log in` | By name |
| Phase | A stage of work, done in order | `1`, `2`... |
| Feature | A piece of work inside a phase, later split into issues | `<phase>.<n>`, like `2.1` |

The CLI picks every number, and numbers never change. So `Depends on` lines and the `feature` field of issues stay valid when names change.

Change the roadmap only through `rig map`.

## 1. Read first

- `rig map` for the current state.
- `PROJECT.md` for goals and scope. Read only the spec files the plan touches.
- `rig form list`: a form may already be deciding the scope or the order.

## 2. Settle what is unknown

The roadmap is mostly the user's decisions: scope, order and what counts as done.

- What `PROJECT.md`, `spec/` or the user already said, you use. Do not ask again.
- Scope, order or a milestone nobody decided: ask with a form (`rig skill forms`). Do not guess, and do not leave it out.
- Never add a phase, feature or milestone the user did not ask for. If the plan has a gap, ask about it.

## 3. Write good parts

**Milestone:** something the user can try and see working, named as the result: `Users can pay by card`, not `Payments` or `Sprint 2`. It is reached when all its features are `Completed`.

**Phase:** ends with something usable, not a layer. `Core: one user can create and list issues` is good. `Database layer` is bad.
- `--goal`: one line that passes or fails, so it is clear when the phase is done.
- `--end-milestones`: the milestones this phase reaches.

**Feature:** one vertical slice that works end to end, like an issue but bigger. It is split into a few issues later (`rig skill issues`).
- If it can't be described in one line, split it into two features.
- `--milestone`: the milestone it counts toward. Every feature that the user can see should have one.

**Names, descriptions, goals:** one line each, say what the thing does, and no file paths or code. These lines are read by people deciding what comes next.

## 4. Create, in dependency order

Anything a command refers to must already exist. Create things in this order:

```bash
rig map milestone add "<name>"
rig map phase add "<name>" --description "<text>" --goal "<text>" --depends <phase> --end-milestones "<name>"
rig map feature add <phase> "<name>" --description "<text>" --depends <n.m> --milestone "<name>"
rig map current <phase>
```

1. Milestones.
2. Phases, in the order they are done. A phase that needs an earlier one sets `--depends`.
3. Features of each phase, blockers first.
4. `rig map current` for the first phase that is not `Completed`, if the current phase is not set yet.

## 5. Keep status true

Status is `planned`, `in-progress` or `completed`. The CLI does not update it from issues, so you do. To find a feature's issues, search `.project/issues/` for `feature: "<n.m>"`.

| When | Run |
|---|---|
| The first issue of a feature moves to `in-progress/` | `rig map feature set <n.m> --status in-progress` |
| Every issue of a feature that is not archived is in `completed/` | `rig map feature set <n.m> --status completed` |
| The first feature of a phase starts | `rig map phase set <n> --status in-progress` |
| Every feature of a phase is `Completed` | `rig map phase set <n> --status completed`, then `rig map current <next>` |

- A feature with no issues yet is not `Completed`. Split it into issues first.
- Milestones tick and untick themselves after every change. When the CLI prints `Milestone reached: <name>`, tell the user.
- Never write `Status` or `Issues` by hand.

## 6. Change the plan

- Rename or reword: `rig map phase set <n>` or `rig map feature set <n.m>` with `--name`, `--description` or `--goal`. `--description` replaces all the text between the heading and `**Status:**`.
- Reorder: change `--depends`. Numbers stay as they are. The CLI rejects a loop.
- To move a feature to another phase, delete a phase or feature, or clear `Depends on`, `Milestone` or `End milestones` back to `None`, no command exists. Tell the user exactly which line to change in `ROADMAP.md`.
- Before changing a feature whose issues are past `backlog/`, check that the change still matches those issues. If it doesn't, comment on them with `rig issue comment`.

## When done

Run `rig map` and tell the user, one line per change: what was added or changed, and its number. Then name the next feature that is ready to split into issues.

## Do not

- Edit `ROADMAP.md` by hand.
- Mark a feature or phase `completed` while one of its issues is still open.
- Put issue IDs, file paths or how to build something in the roadmap. That belongs in issues.
- Plan phases the user did not ask for, or reorder ones they set.
