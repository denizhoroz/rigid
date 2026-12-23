# Data model

`links.json` is one JSON object. Each key is a code (6 letters, `a` to `z`) and each value is a link:

| Field | Type | Meaning |
|---|---|---|
| `url` | string | The link exactly as it was given |
| `created` | number | When it was added, in seconds since 1970-01-01 UTC, with decimals |
| `opened` | integer | How many times `open` printed it, starting at 0 |

Whether a link has expired is not stored. It follows from `created`.

```json
{"llhgmh": {"url": "https://example.com", "created": 1798016334.43, "opened": 1}}
```
