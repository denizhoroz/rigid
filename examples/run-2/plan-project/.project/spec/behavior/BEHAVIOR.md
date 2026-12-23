# Behavior

Habits is a habit tracker used from the command line.

## Start the program

`python -m habits` prints how to use the program. `python -m habits <command>` runs a command.

- An unknown command prints an error that names it, and the exit code is not 0.

## Add a habit

`add <name>` adds a habit.

- Every habit is meant to be done every day. A habit has no days off.
- Two habits cannot have the same name. Adding a used name shows `There is already a habit called <name>` and saves nothing.
- Spaces around a name are ignored. A blank name shows `A habit needs a name` and saves nothing.

## Mark a habit done

`done <name>` marks a habit done for today.

- Only today can be marked. A mark cannot be undone, and a past day cannot be marked afterwards.
- A day ends at midnight.
- Marking a habit again on the same day shows `<name> is already done today` and changes nothing.
- The name must match the added one, capital letters included. Any other name shows `There is no habit called <name>` and saves nothing.

## See streaks

`streak` shows the current streak of each habit.

- A streak is the number of days in a row the habit was done. One missed day ends it.
- Today counts once it is marked. Until midnight, a day that is not marked yet does not end the streak.

## See the week

`week` shows on which of the last 7 days, ending today, each habit was done.

## Saved data

- When the saved data cannot be read, every command that needs it shows `Cannot read <file>` with the reason, and leaves the file as it is.

## Reminders

- There are no reminders. The program shows something only when the user runs it.

## Accounts

- There are no accounts: nothing asks the user to sign up or log in.
