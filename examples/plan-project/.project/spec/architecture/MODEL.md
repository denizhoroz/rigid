# Data model

The data file is `.habits.json` in the home folder of the user, in UTF-8. It is one object: each key is the name of a habit, and its value is the list of days the habit was done.

```json
{
  "Read": ["2026-01-30", "2026-01-31"],
  "Run": []
}
```

- A day is a local date, written `YYYY-MM-DD`, and is in the list once.
- A file that does not have this shape is never overwritten.
