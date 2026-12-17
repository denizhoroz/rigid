---
name: rigid-spec-write
description: Write or rewrite the `spec/` files of a project from its existing code (behavior, design, architecture, conventions and the MODEL.md files). Use when a project has code but `spec/` is empty, incomplete or out of date, or when the user asks to document how the project works.
---

# Writing spec/ from an existing codebase

`spec/` is the source of truth for what the project does, how it looks and how it is built. When the code came first, this skill writes `spec/` from it. Empty files get filled, missing rules get added, and a rule the code contradicts is decided by the user.

`spec/` holds what the project is meant to do. A bug in the code is not a rule. It becomes a bug issue instead.

## 1. Read first

- `PROJECT.md`: what the project is meant to be.
- Every non-empty file in `spec/`.
- The code, in this order: the README and docs, the build files and CI config, the entry points, the tests, then the modules. Tests and error messages show what was meant better than the code alone does.

## 2. Find the areas

Areas are product areas that users would name, like `auth` or `billing`, not layers like `db` or `ui`. Find them in the routes, the commands, the screens and the top-level modules.

- Names are lowercase, one word or joined by hyphens. The same names are used in `design/`, `architecture/` and `behavior/`, and in the `area` field of issues.
- Areas that `spec/` already has keep their names.
- Create an area file only where the area differs from the general file. Most rules belong in the general file.

## 3. What goes where

| File | Write | Find it in |
|---|---|---|
| `behavior/BEHAVIOR.md` | The features, rules and edge cases a user can see: what each action does, its limits, its error messages | Tests, CLI help, routes, forms, error messages |
| `behavior/MODEL.md` | The entities users deal with, and the states each one goes through, with what moves it between them | Data types, status fields, state machines |
| `architecture/ARCHITECTURE.md` | The modules and what each owns, how data flows between them, the tech stack, external services | Folder structure, imports, build files, config |
| `architecture/CONVENTIONS.md` | Coding rules the code follows everywhere, and the exact test, build, lint and run commands | Linter config, CI, build files, repeated patterns |
| `architecture/MODEL.md` | The data structures and schemas, their fields and how they relate | Types, schemas, migrations, API payloads |
| `design/DESIGN.md` | The visual system, the layout rules, the components and how they respond to the user | Styles, the component library, screens |
| `design/MODEL.md` | The design tokens (colors, spacing, type) and the inventory of components | Theme files, CSS variables, the component folder |
| `*/areas/<area>.md` | Only what differs from the general file for that area | The area's own code |

- A project with no UI leaves `design/` empty. Say so to the user.
- A convention goes in `CONVENTIONS.md` only if the code follows it nearly everywhere. A pattern used in one place is not a convention.

## 4. Write rules

- Write each rule as something that holds and can be checked: "A wrong password shows `Wrong email or password` and creates no session." Not: "The login handler calls `check_password`."
- Name modules, components and entities. Leave out function names, line numbers and file paths, which change with every refactor.
- Quote limits, messages and commands exactly.
- Follow the portability rules in `.project/README.md`: no issue, form or roadmap IDs, no project history, and links only to other `spec/` files.

## 5. Existing spec, and code that may be wrong

Handle each finding by what you found:

| You found | Do |
|---|---|
| The spec file is empty | Write it. |
| A rule the code shows is missing from a non-empty file | Add it. |
| The code contradicts a rule in `spec/` | A form question: keep the spec (then `rig skill spec-apply` plans the fix), or rewrite the rule to match the code. Leave the rule as it is until the user answers. |
| Code that looks like a bug: an error swallowed, a check missing, two places that disagree | Write the rule that was clearly meant, and create a `bug` issue in `backlog/` for the code (`rig skill issues`). |
| You cannot tell what was meant | A form question (`rig skill forms`). Leave the rule out until the user answers. |

Put all the questions about one spec folder in one form, with a recommended answer for each.

## When done

Tell the user, one line per spec file: written, extended or unchanged, and how many rules it holds. Then list:

- the areas you found, and which have area files;
- the forms that wait for answers;
- the bug issues you created, by ID;
- the folders you left empty, and why.

## Do not

- Write what the code does by accident, like a bug or a leftover, as a rule.
- Overwrite a rule in a non-empty spec file before the user answers the form.
- Copy code, file paths or function names into `spec/`.
- Change code. Bugs you find become issues.
