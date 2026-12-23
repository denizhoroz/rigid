# Architecture

One Python 3 script that uses only the standard library. There is nothing to install, no server, no network access and no configuration.

## Parts

| Part | Owns |
|---|---|
| Command line | Reads the command and its value, runs it, prints the result |
| Add | Checks the link, picks a code, saves the link |
| Open | Finds the link, checks its age, counts the opening |
| Store | Reads and writes `links.json`, described in [MODEL.md](MODEL.md) |

## Data flow

- Every command reads the whole of `links.json`, and writes the whole file back if it changed a link. Nothing stays in memory between runs.
- `open` writes too, because it counts openings.
- There is no locking: two commands running at the same moment can lose one of the changes. One person uses it, one command at a time.
- A link's age is worked out when it is opened. Nothing runs in the background to expire links.
