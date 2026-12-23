# Output and exit codes

Every `rig` command reports in the same way:

- **Success:** one short line per change on stdout, exit code `0`.
- **Error:** `rig: <message>` on stderr, exit code `1`. Bad input is rejected before any file is written.
- **Warning:** `rig: warning: <message>` on stderr. The command still did its work, so the exit code stays `0`. It names what was left out, like an issue file that `rig form delete` could not read.
- **Wrong usage** (no command, unknown command, missing argument, bad value): clap's message, with a suggestion for a mistyped command, exit code `2`.
