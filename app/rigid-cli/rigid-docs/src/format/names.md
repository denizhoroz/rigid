# Names and IDs

| Thing | ID | Rules |
|---|---|---|
| Issue | `i-` and 4 random characters from `a-z0-9`, like `i-g3js` | Given by the CLI. Link by ID, never by path: the file moves between folders |
| Note, form | The file name | Plain file name, `.md` optional, spaces around it trimmed (`"name .md"` is `name`). Not empty; no leading or trailing `.`; none of `/ \ : * ? " < > \| # [ ]`; not a name Windows reserves, like `con` or `nul`. Unique across `notes/` and `forms/`. Where the disk ignores letter case, as on Windows and macOS, `Login` finds `login`. A form cannot be named like an issue ID, such as `i-ab12`, in any letter case |
| Phase | `1`, `2`... | Given by the CLI, never changes |
| Feature | `<phase>.<n>`, like `2.1` | Given by the CLI, never changes |
| Milestone | Its name | Unique after trimming spaces. Case counts: `MVP` and `mvp` are two milestones |

## Text values

| Value | Rule |
|---|---|
| Issue name | One line, up to 30 characters; trimmed (`--name=` clears it). Need not be unique: link by ID |
| Issue title, author, label, area; archive and reject reason | One line, not empty; trimmed (`--area=` clears the area) |
| Roadmap names, descriptions, goals; milestone names | One line, not empty, not starting with `#` or `**<field>:**`; trimmed. A milestone cannot be named `None`, in any letter case |
| Form question and choices (`add`, `edit`); form author | One line, not empty; trimmed |
| Form context | Not empty; may span lines; no line starts with `#` |
| Issue comment | Not empty; may span lines |
