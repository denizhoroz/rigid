# Behavior

A command-line habit tracker. There are no accounts and no reminders.

## Commands

| Command | Does |
|---|---|
| `habits add <name>` | Adds a habit |
| `habits done <name>` | Marks a habit done for today |
| `habits` | Shows one screen with the week and the current streak of each habit |

## Habits

- Every habit is due every day.
- A name is used once. Names differ when their capitals differ; spaces around a name are ignored.
- A command that cannot do what was asked prints a message, changes nothing and exits with an error code.
- A habit can be removed. Its history is removed with it, and this cannot be undone.

## Marks

- Today is the local date of the computer.
- A day has one mark. Marking a habit that is already done for today says so, and is not an error.
- A mark can be undone, for any day.
- A mark can be added for a day in the past, because a forgotten evening must not cost the streak.

## Streaks

- A streak is the number of days in a row that are done, up to today.
- While today is not done yet, the streak up to yesterday is shown.
- A day that passed without a mark ends the streak: it is 0 until the next mark.

## Week

- The week is the last 7 days, ending today.
