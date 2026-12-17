# Output and exit codes

Every `rig` command reports in the same way:

- **Success:** one short line per change on stdout, exit code `0`.
- **Error:** `rig: <message>` on stderr, exit code `1`. Bad input is rejected before any file is written.
- **Wrong usage** (no command, unknown command, missing argument, bad value): clap's message, with a suggestion for a mistyped command, exit code `2`.
