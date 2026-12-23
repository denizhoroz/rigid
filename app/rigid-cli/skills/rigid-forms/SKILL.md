---
name: rigid-forms
description: Use when a decision only the user can make blocks work, when the user asks to be questioned about a plan, or when `rig form list` shows answered questions.
---

# Asking the user with forms

A form is a set of multiple-choice questions in `forms/<name>.md`. The user answers when they have time, by ticking a box or writing after `Other:`. Only the user writes in the file; you change it through `rig form`. A form lives only until its answers are applied.

Forms hold decisions, not facts. A fact you can find in the code, the spec, the notes or the web, you find yourself.

## 1. Decide what to ask

- Map the topic as a tree: each decision opens the ones that depend on it. "Which email provider?" exists only if the answer to "Which login?" is email.
- Look up every fact the questions need before you ask. A question you can answer by reading is not a question.
- Ask only what is the user's to decide: what the product does, its scope, trade-offs between valid options, anything hard to reverse. Do not ask what `spec/` or the project's conventions already settle.
- One form per topic. If `rig form list` shows a form on the topic, add to it.

## 2. Create the form

```bash
rig form new <name> --context <text> --author agent
```

- `<name>`: the topic, lowercase, words joined by hyphens.
- `--context`: written for someone who was not in this session. What is being decided, why now, what it affects, which issues wait for it. A few sentences, no line starting with `#`.
- If the decision blocks an issue, add the form to the issue's `blocked_by` with `rig issue set <id> --blocked-by <ids and forms>`. The flag replaces the whole list, so repeat the blockers already there.

A new form has `completed: no`: more questions may follow.

## 3. Ask a round

Add every question whose answer does not depend on another open question, all at once. A long form is fine, a guess is not:

```bash
rig form add <name> "<question>" "<choice>" "<choice>" --recommended <letter>
```

- Most important first: the user may answer only the first few.
- One decision per question. "Which login, and where are sessions stored?" is two questions.
- 2 to 5 choices, each one a real option. Each choice names its trade-off in a few words: `"Cookie: simple, same domain only"`. The form has no other place for reasons except the context.
- Always recommend the choice you would pick, so the user can accept it with one tick. If the question asks for a fact only the user knows, like which provider they use, your pick is a guess: say so in the question.
- A question that depends on an unanswered one waits for a later round.

Then say whether more will follow:

- No question can follow this round, whatever the answers: `rig form set <name> --completed yes`.
- Some answers may open new questions: leave it at `no`. The user then sees `more questions coming` once they answer.

Tell the user: the form's name, how many questions wait, whether this is the last round, and what is blocked until they answer. Do not build what the form decides until its answers are applied.

## 4. Next round

At the start of a session, and when the user says they answered, run `rig form list`:

| Status | Do |
|---|---|
| `waiting (n/m answered)` | Wait. If the answered questions unlock new ones, you may add them now. |
| `answered, more questions coming` | Add the next round, or mark it complete if nothing is left to ask. |
| `answered, complete` | Apply the answers and delete the form (step 5). |
| `answered (<problem>)`, `(cannot read: <problem>)` | Tell the user what is wrong with the file. They fix it by hand. |
| `empty` | Add the first round, or delete the form if nothing is left to ask. |

For the next round:

1. Read the answers. An `Other:` answer you cannot act on without guessing becomes a new question that quotes it.
2. Remove the questions the answers made pointless: `rig form remove <name> <n>`. If such a question is answered, add `--discard-answer`.
3. Reword the questions the answers changed: `rig form edit <name> <n> --question <text>`, or `--choices <choice>... --recommended <letter>`.
4. Add the questions the answers opened: `rig form add`.
5. Set `--completed` again, as in step 3. If the form was `yes` and the answers or a reopened question opened new questions, set it to `no` before adding them.

Never edit or remove an answered question, except in two cases, both with `--discard-answer`: the user asks to reopen it, or another answer made it pointless. To reopen a question without changing it, run `rig form edit <name> <n> --recommended <its current letter> --discard-answer`.

An open question that `spec/` now settles is removed (`rig form remove`): `spec/` wins. If that leaves the form with no question, delete it.

The form is done when no question is left to ask: every branch of the tree visited, every fact looked up, nothing assumed.

## 5. Apply and delete

Only a form that is `answered, complete`:

1. Write each decision where it belongs:
   - What the product does, how it looks, how it is built: the matching file in `spec/`, even when it is empty. What the user sees and does goes in `behavior/BEHAVIOR.md`; a technology, service, storage or login method in `architecture/ARCHITECTURE.md`; how it looks in `design/DESIGN.md`. A rule for one area only goes in that folder's `areas/<area>.md`. Create no other file. Write it as a rule that can be checked, with no form or issue IDs. Add `because ...` only when someone could otherwise undo the rule; never a `Reason:` line.
   - Phases, features and milestones: `rig map`.
   - An issue in `backlog/`: edit its sections. An open issue past `backlog/`: `rig issue comment`.
   - Existing code that the answer makes wrong: a `bug` issue in `backlog/` (`rig skill issues`). The answer decides the rule, not the work, so ask the user to approve the issue.
2. `rig form delete <name>`. This also removes the form from every issue's `blocked_by`.
