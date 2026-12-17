---
name: rigid-spec-apply
description: Bring an existing codebase in line with a `spec/` that it does not follow yet, by comparing every spec rule with the code and turning each gap into a roadmap feature and backlog issues. Use when spec files were written or imported for a project whose code came first, or when the user asks whether the code matches the spec.
---

# Applying spec/ to an existing codebase

`spec/` is the source of truth. When it was written after the code, or copied in from another project, the code does not follow it yet. This skill finds every place where the code and `spec/` disagree, and turns each one into planned work.

The output is a plan, not code: a roadmap phase and issues in `backlog/`. The user approves the issues, and they are built like any other issue. Do not change code, and do not change `spec/`, in this skill.

## 1. Read first

- Every non-empty file in `spec/`: the general files, `MODEL.md` and `areas/`.
- `spec/architecture/CONVENTIONS.md` for the test, build and lint commands. If it has none, find them in the build files. Never invent one.
- `rig map`, then `rig issue list`, `rig issue list --status completed` and `--status archived`, so you don't plan work that already exists.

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
rig map phase add "Align with spec" --description "Bring the code in line with spec/." --goal "Every rule in spec/ is met by the code."
rig map feature add <phase> "<area>: align with spec" --description "<the gaps in this area, in one line>"
```

- If a phase like this already exists and is not `Completed`, add features to it instead of adding a second phase.
- Add one feature per area that has gaps, plus `General: align with spec` for gaps in the general files.
- Ask the user before you change `--depends` or the current phase. Where this phase goes in the order is their decision (`rig skill roadmap`).

## 4. Create the issues

Follow `rig skill issues` for every issue:

- Use `--feature <n.m>` for the area's feature, and `--area <area>` when the gap is in an area file.
- Each issue is one vertical slice that can be checked on its own. Several gaps that are checked together, for example one entity's missing states, can be one issue.
- Quote the spec rule in the Description, and link to its file, like `spec/behavior/BEHAVIOR.md`. Each acceptance criterion checks the rule and ends with its verify command.
- An issue that depends on an unanswered form names the form in `--blocked-by`.

## When done

Tell the user:

- How many rules you checked, and how many match, are missing, differ or are unclear, per area.
- The phase and features you added, and the issues you created, by ID.
- The forms that wait for answers.
- What the code does that `spec/` does not mention, if anything. Offer to add it to `spec/` with `rig skill spec-write`.

## Do not

- Change code. The issues do that once the user approves them.
- Change `spec/` to match the code. If you think a rule is wrong, ask in a form.
- Guess what an unclear rule means.
- Create an issue for a gap that an open, completed or archived issue already covers. Comment on the open one instead.
