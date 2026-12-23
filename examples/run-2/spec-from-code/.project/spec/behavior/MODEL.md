# Behavior model

## Link

A web address the user saved, known by its code.

| State | Meaning | Moves on when |
|---|---|---|
| Active | `open` prints the link | 30 days have passed since it was added: it becomes expired |
| Expired | `open` shows `This link has expired` | Never |

Opening a link does not extend the 30 days.
