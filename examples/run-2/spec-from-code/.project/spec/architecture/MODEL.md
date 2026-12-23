# Data model

## links.json

One JSON object. Each key is a code, and its value is the link:

| Field | Type | Meaning |
|---|---|---|
| `url` | string | The address, exactly as the user typed it |
| `created` | number | When the link was added, in seconds since 1970 (Unix time) |
| `opened` | number | How many times the link was opened, starting at 0. No command shows it |

Whether a link has expired is not stored. It is worked out from `created` on each open, so a change of the lifetime also applies to links already saved.
