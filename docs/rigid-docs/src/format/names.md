# Names and IDs

| Thing | ID | Rules |
|---|---|---|
| Issue | `i-` and 4 random characters from `a-z0-9`, like `i-g3js` | Given by the CLI. Link by ID, never by path: the file moves between folders |
| Note, form | The file name | Plain file name, `.md` optional. No `/`, `\` or `:`, no leading `.`. Unique across `notes/` and `forms/` |
| Phase | `1`, `2`... | Given by the CLI, never changes |
| Feature | `<phase>.<n>`, like `2.1` | Given by the CLI, never changes |
| Milestone | Its name | Unique after trimming spaces |

## Text values

| Value | Rule |
|---|---|
| Issue title, author, label, area; archive reason | One line, not empty (`--area ""` clears the area) |
| Roadmap names, descriptions, goals; milestone names | One line, not empty, not starting with `#`; trimmed |
| Form question and choices (`add`, `edit`); form author | One line, not empty; trimmed |
| Form context | Not empty; may span lines; no line starts with `#` |
| Issue comment | Not empty; may span lines |
