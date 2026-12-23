# Behavior model

## Habit

Something the user adds and marks done. Each habit has a current streak.

| State | Meaning | Moves on when |
|---|---|---|
| Not done today | The user has not marked it done for today | The user marks it done |
| Done today | The user marked it done for today | Midnight: it becomes not done today |
