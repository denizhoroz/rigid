# config.yaml

`.project/config.yaml` holds the workspace settings. [`rig init`] writes it like this:

```yaml
version: 0.0.1

project:
  name: "my-app"        # the folder name at init time
  description: ""

agent_files:
  - AGENTS.md
```

Every command except `init` and `new` needs this file; a `.project/` without it is reported as broken (see [how commands find the workspace]).

[`rig init`]: ../cli/init.md
[how commands find the workspace]: ../guide/workspace.md#how-commands-find-the-workspace
