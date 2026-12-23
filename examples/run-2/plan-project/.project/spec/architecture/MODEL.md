# Data model

## `.habits.json`

One JSON object, in UTF-8. Each key is the name of a habit, in the order the habits were added. Its value is the list of dates the habit was done, as `YYYY-MM-DD`.

```json
{
  "Read": ["2026-01-01", "2026-01-02"],
  "Walk": []
}
```
