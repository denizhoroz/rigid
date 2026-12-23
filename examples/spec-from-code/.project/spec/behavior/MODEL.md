# Behavior model

## Link

A web address saved under a code. The user knows it by its code.

| State | Meaning | Moves on when |
|---|---|---|
| Active | `open` prints the link | 30 days have passed since it was added: it becomes expired |
| Expired | `open` shows `This link has expired` | Never. It cannot be renewed; adding the same address again makes a new link |

No command lists, changes or deletes a link. An expired link stays saved.
