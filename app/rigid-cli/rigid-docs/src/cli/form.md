# The form command

Forms are decisions only the user can make, written as multiple-choice questions: `.project/forms/<name>.md`. A form exists only until it is applied:

```text
created by the agent → answered by the user → applied by the agent → deleted
                            ↑                           |
                            └── next round of questions ┘   (when answers open new questions)
```

* [`rig form new <name> --context <text> --author <who>`](#rig-form-new) — Creates a form.
* [`rig form add <name> <question> <choice>... --recommended <letter>`](#rig-form-add) — Adds a question.
* [`rig form edit <name> <number>`](#rig-form-edit) — Changes a question.
* [`rig form remove <name> <number>`](#rig-form-remove) — Removes a question that no longer applies.
* [`rig form set <name> --completed yes|no`](#rig-form-set) — Says whether more questions will follow.
* [`rig form list`](#rig-form-list) — Lists forms and their status.
* [`rig form delete <name>`](#rig-form-delete) — Deletes an applied form and unblocks issues.

## Rounds

A form works like a grilling session: the agent asks in rounds, and each round's answers decide what is asked next.

1. The agent adds every question whose answer does not depend on another open question, each with a recommended choice.
2. The user answers some or all of them.
3. The agent looks at what is left: rewords questions with `rig form edit`, drops the ones that no longer apply with `rig form remove`, and adds the next round with `rig form add`.
4. Repeat until no question is left to ask. Then the agent applies the answers and deletes the form.

Answering every question does not end a form: the answers may open the next round. The agent says when it is done asking with [`rig form set --completed yes`](#rig-form-set).

```bash
# Round 1
rig form add auth "Which login?" Email GitHub --recommended B
rig form add auth "Store sessions where?" Cookie JWT --recommended A
rig form add auth "Email provider?" SES Postmark --recommended B
# The user ticks GitHub for question 1. Round 2:
rig form remove auth 3                                    # no email, no email provider
rig form edit auth 2 --question "Store GitHub sessions where?"
rig form add auth "Which GitHub scopes?" "read:user" "read:user + repo" --recommended A
```

Two rules keep the answers safe:

- **Numbers never change while a question exists.** Removing question 3 leaves 1, 2, 4, so commands the agent planned with those numbers still hit the right question. `add` uses one past the highest number left, so if the last question was removed, its number can be given again.
- **Answered questions are the user's decisions.** `edit` and `remove` refuse them, because an edit could leave the user's tick on a question they never saw. `--discard-answer` does it anyway and clears the answer; use it only when the user asks to reopen a decision, or when another answer made the question pointless.

## rig form new

The `new` subcommand creates a form. It is used by the agent; the user answers.

```bash
rig form new login-method --context "Login blocks i-0gh6. Which provider?" --author agent
```

Names that look like issue IDs (`i-xxxx`) are refused.

#### `--context`

Required. Why the decision is needed, what it affects, and which issues it blocks. Not empty. It may span several lines, but no line may start with `#`: questions are `## N.` headings, so a heading in the context could add a fake question.

#### `--author`

Required. A GitHub username, or `agent`. One line, not empty.

## rig form add

The `add` subcommand appends a numbered question:

```bash
rig form add login-method "Which login?" "Email" "GitHub" --recommended B
```

```markdown
## 1. Which login?

- [ ] **A.** Email
- [ ] **B.** GitHub [R]
- [ ] **C.** Other:
```

- The question and each choice are one line, not empty; spaces around them are trimmed. A line break could add fake questions or ticked boxes, so it is refused.
- It takes 2 to 25 choices. They get letters `A`, `B`, `C`...; `Other:` is added last. Repeated choices are not checked; give each choice once, and never `Other:` itself. A choice cannot end in `[R]`, the mark `--recommended` adds.
- A question or choice that starts with `-` looks like a flag. Put the flags first, then `--`: `rig form add auth --recommended A -- "Which?" -a -b`. In `edit`, write `--choices=-a --choices=-b`.
- Questions are numbered one past the highest number in the form.

#### `--recommended`

Required. The letter of one of your choices (not `Other`), in any case. That choice is marked `[R]`.

## rig form edit

The `edit` subcommand changes a question:

```bash
rig form edit <name> <number> [--question <text>] [--choices <choice>... --recommended <letter>] [--recommended <letter>] [--discard-answer]
```

For example:

```bash
rig form edit auth 2 --question "Store GitHub sessions where?"
# Updated question 2 in forms/auth.md
rig form edit auth 2 --recommended B
rig form edit auth 1 --choices GitHub Google --recommended A --discard-answer
# Updated question 1 in forms/auth.md
# Cleared the answer to question 1
```

- Only the parts given change; the others are read from the question as it is. At least one of `--question`, `--choices`, `--recommended` is needed.
- The question block is rewritten in the format `rig form add` writes, with every box unticked and `Other:` empty. Any other text inside that question's section is dropped.
- The same text rules as `add` apply: one line, not empty, trimmed.
- A question written by hand in another format cannot be read. Give `--question`, `--choices` and `--recommended` together to replace all of it, or edit it by hand.

#### `--question`

The new question text.

#### `--choices`

The new choices, 2 to 25; they replace all choices. Needs `--recommended`, because the old letter may not fit them.

#### `--recommended`

The letter of the recommended choice. Given alone, it moves the `[R]` mark.

#### `--discard-answer`

Allows changing an answered question; its answer is cleared.

## rig form remove

The `remove` subcommand removes the whole section of a question that no longer applies:

```bash
rig form remove auth 3
# Removed question 3 from forms/auth.md
```

Other questions keep their numbers.

#### `--discard-answer`

Allows removing an answered question and its answer. Without it, answered questions are refused.

## rig form set

The `set` subcommand writes the form's `completed:` field:

```bash
rig form set auth --completed yes
# Set completed: yes in forms/auth.md
```

- `yes`: the agent will add no more questions after the ones in the form now.
- `no`: another round may follow. `rig form new` writes `no`.

Set it to `yes` when adding what you know is the last round, and back to `no` if the answers open new questions. A form made before this field existed has no `completed:` line: `list` reads that as `no`, and `set` adds the line. `set` refuses a form with broken frontmatter: fix it by hand first.

## Answering a form

Answering is the user's part, done by hand in the form file: tick one box (`- [x]`), or write your answer after `Other:`, on the same line or below it.

## rig form list

The `list` subcommand lists forms and their status:

```text
$ rig form list
login-method  waiting (0/1 answered)
```

| Status | Meaning |
|---|---|
| `answered, complete` | Every question is answered and `completed: yes`: the agent applies the answers and deletes the form |
| `answered, more questions coming` | Every question is answered and `completed: no`: the agent adds the next round |
| `answered (<problem>)` | Every question is answered, but the frontmatter is broken or `completed:` is not `yes` or `no`: fix it by hand |
| `waiting (n/m answered)` | Some questions are not answered |
| `empty` | No questions yet |
| `(cannot read: <problem>)` | The file cannot be read, for example because it is not UTF-8 |

A question is answered when it has a ticked box, or text after `Other:` or below it.

Agents run this at the start of every session and handle answered forms before they build anything: start the next round if the answers open new questions, otherwise apply them and delete the form. A form that was `answered` becomes `waiting` again when the next round is added.

## rig form delete

The `delete` subcommand deletes a form and removes its name from `blocked_by` in every open issue. An issue with broken frontmatter is skipped with a warning:

```bash
rig form delete login-method
# Deleted forms/login-method.md
# Unblocked issues/todo/i-0gh6.md
```

Delete a form only when no question is left to ask and its answers are applied (written into `spec/`, the roadmap or issues); the CLI does not check this.

The format of a form file is described in [Form](../format/form.md).
