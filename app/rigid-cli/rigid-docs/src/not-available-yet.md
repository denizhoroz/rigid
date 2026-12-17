# Not available yet

These commands are planned, but not in `rig` 0.1.0 yet:

* **Interactive `rig init` / `rig new`** — Ask, like Vite or npm project creation, which agents are used (fills `agent_files` and writes the rigid block into each agent's file, e.g. `AGENTS.md`, `CLAUDE.md`) and other setup choices. Flags such as `--agent` and `--yes` skip the questions for scripts and agents.
* **`rig doctor`** — Check the installation and workspace health.
* **`rig update`** — Update `rig`.
* **`rig restore`** — Repair a broken `.project/`, such as a missing `config.yaml`.
* **`rig check`** — Report format errors, duplicate note names and broken `[[links]]`.
* **`rig tidy <file>`** — Bring hand-edited files back to the structured format.
* **Roadmap `Issues` line** — Fill a feature's `**Issues:**` line from the issues linked with `--feature`.
* **`rig pull`** — Pull issues from GitHub.
* **`rig spec import <path>`** — Copy spec files from another project.

-------------------

***Note:*** *The `rigid` skill already mentions `rig check`; it fails until it is built.*
