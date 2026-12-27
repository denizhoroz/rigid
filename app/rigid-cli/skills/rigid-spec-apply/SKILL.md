---
name: rigid-spec-apply
description: Use when `spec/` was written or imported after the code, or when the user asks whether the code matches `spec/`.
---

# Applying spec/ to an existing codebase

`spec/` is the source of truth. When it was written after the code, or copied in from another project, the code does not follow it yet. This skill finds every place where the code and `spec/` disagree, and turns each one into planned work.

The output is a plan, not code: a roadmap phase and issues in `backlog/`. The user approves the issues, and they are built like any other issue. Do not change code, and do not change `spec/`, in this skill. If you think a rule is wrong, ask in a form.

## 1. Read first

- Every non-empty file in `spec/`: the general files, `MODEL.md` and `areas/`.
- `spec/architecture/CONVENTIONS.md` for the test, build and lint commands. If it has none, find them in the build files. Never invent one.
- `rig map`, then `rig issue list`, and a search of the `title:` and `name:` lines in `issues/completed/` and `issues/archived/` for each rule's key words, so you don't plan work that already exists.

## 2. Compare, area by area

Go through `spec/` one area at a time. Start with the general files, then each area in `areas/`. For each rule, find the code that implements it and record one of these results:

| Result | Meaning | Becomes |
|---|---|---|
| Matches | The code does what the rule says | Nothing |
| Missing | No code does it | A `feature` issue, or a `task` for architecture and conventions |
| Differs | The code does something else | A `bug` issue for behavior users see, a `task` otherwise |
| Unclear | The rule can be read more than one way, or you cannot tell from the code | A form question (`rig skill forms`) |

- Read only the code that the rule touches. Use tests, entry points and the module names in `ARCHITECTURE.md` to find it.
- Run the verify commands where they show the answer, for example a test that checks the rule.
- Check `MODEL.md` too: every entity, state, data structure, token and component it lists exists in the code, with the same fields and relations.
- Code that does something `spec/` does not mention is not a gap here. List it for the user at the end; adding it to `spec/` is `rig skill spec-write`.

Keep the gap list as you go: the area, the spec file and rule, the result, and where the code is.

## 3. Plan the roadmap

```bash
rig map phase add "Align with spec" --description "Bring the code in line with the spec." --goal "Every rule in the spec is met by the code."
rig map feature add <phase> "<area>: align with spec" --description "<the gaps in this area, in one line>"
```

- If a phase like this already exists and is not `Completed`, add features to it instead of adding a second phase.
- Add one feature per area that has gaps, plus `General: align with spec` for gaps in the general files.
- Ask the user before you change `--depends` or the current phase. Where this phase goes in the order is their decision (`rig skill roadmap`).

## 4. Create the issues

Follow `rig skill issues` for every issue:

- Use `--feature <n.m>` for the area's feature, and `--area <area>` when the gap is in an area file.
- Each issue is one vertical slice that can be checked on its own. Several gaps that are checked together, for example one entity's missing states, can be one issue.
- Quote the spec rule in the Description (`Expected` in a bug), and link to its file, like `spec/behavior/BEHAVIOR.md`. Each acceptance criterion checks the rule and ends with its verify command; in a bug, `Expected` does.
- An issue that depends on an unanswered form names the form in `--blocked-by`.

## When done

Name the phase you added, the issues you created, by ID, and the forms that wait for answers. List what the code does that `spec/` does not mention.
