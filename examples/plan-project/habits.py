"""A command-line habit tracker."""

import argparse
import json
import os
import sys
from datetime import date
from pathlib import Path

DATA = Path.home() / ".habits.json"


def load():
    """Return each habit with the list of dates it was done."""
    try:
        habits = json.loads(DATA.read_text(encoding="utf-8"))
        if not isinstance(habits, dict) or not all(isinstance(days, list) for days in habits.values()):
            raise ValueError("it does not hold a list of days for each habit")
    except FileNotFoundError:
        return {}
    except (OSError, ValueError) as error:
        sys.exit(f"Cannot read {DATA}: {error}")
    return habits


def save(habits):
    # Written next to the data file and then swapped in, so a crash never leaves half a file.
    new = DATA.with_name(DATA.name + ".new")
    try:
        new.write_text(json.dumps(habits, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        os.replace(new, DATA)
    except OSError as error:
        sys.exit(f"Cannot save {DATA}: {error}")


def habit_name(text):
    name = " ".join(text.split())
    if not name:
        raise argparse.ArgumentTypeError("a habit name cannot be empty")
    return name


def add(name):
    habits = load()
    if name in habits:
        sys.exit(f'"{name}" already exists.')
    habits[name] = []
    save(habits)
    print(f'Added "{name}".')


def done(name):
    habits = load()
    if name not in habits:
        sys.exit(f'There is no habit "{name}".')
    today = date.today().isoformat()
    if today in habits[name]:
        print(f'"{name}" is already done for today, {today}.')
        return
    habits[name].append(today)
    save(habits)
    print(f'Marked "{name}" done for {today}.')


def main(args=None):
    parser = argparse.ArgumentParser(prog="habits", description=__doc__)
    commands = parser.add_subparsers(required=True, metavar="<command>")
    for run, help_text in ((add, "add a habit"), (done, "mark a habit done for today")):
        command = commands.add_parser(run.__name__, help=help_text)
        command.add_argument("name", type=habit_name)
        command.set_defaults(run=run)
    parsed = parser.parse_args(args)
    # A name the output cannot show, such as Japanese sent to a file on Windows, prints as "?".
    sys.stdout.reconfigure(errors="replace")
    parsed.run(parsed.name)


if __name__ == "__main__":
    main()
