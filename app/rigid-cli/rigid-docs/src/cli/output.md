# Output and exit codes

Every `rig` command reports in the same way:

- **Success:** one short line per change on stdout, exit code `0`.
- **Error:** `rig: <message>` on stderr, exit code `1`. Bad input is rejected before any file is written. That includes values `rig` has to look up, like a feature that is not in the roadmap.
- **Warning:** `rig: warning: <message>` on stderr. The command still did its work, so the exit code stays `0`. It names what was left out, like an issue file that `rig form delete` could not read.
- **Wrong usage** (no command, unknown command, missing argument, a value the flag does not take): clap's message, with a suggestion for a mistyped command, exit code `2`.
