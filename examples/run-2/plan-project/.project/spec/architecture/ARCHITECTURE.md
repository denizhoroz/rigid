# Architecture

## Stack

- The program is written in Python.
- It uses the Python standard library only. No third-party packages.

## Structure

- It is a command-line program. There is no server.

## Storage

- Habits are saved in one JSON file, `.habits.json`, in the user's home folder. Its structure is in [MODEL](MODEL.md).
- The file is replaced in one step, never written in place, because a crash halfway would lose every habit.
