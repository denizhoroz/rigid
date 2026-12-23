# Conventions

## Commands

- Run: `python shorty.py add <url>` and `python shorty.py open <code>`.
- Test: `python -m unittest -v`. To run only some tests: `python -m unittest -v -k <part-of-the-name>`.
- There is no build step and no linter.

## Code

- A command returns its result and the command line prints it. Results go to standard output, errors to standard error.
- An error the user can cause ends the program with a one-line message and exit code 1, never with a stack trace.
- Checks come before the file is written, so a failed command saves nothing.
- Each test runs in its own temporary folder, so it never touches a real `links.json`.
