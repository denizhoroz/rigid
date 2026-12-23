import argparse
import json
import os
import sys
from datetime import date
from pathlib import Path

DATA_FILE = Path.home() / ".habits.json"


def load():
    """Return the saved habits: each name with the list of dates it was done."""
    try:
        habits = json.loads(DATA_FILE.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return {}
    except (OSError, ValueError) as error:
        sys.exit(f"Cannot read {DATA_FILE}: {error}")
    if not isinstance(habits, dict) or not all(isinstance(dates, list) for dates in habits.values()):
        sys.exit(f"Cannot read {DATA_FILE}: it does not hold habits")
    return habits


def save(habits):
    # Written to a second file first, so a crash halfway cannot lose the saved habits.
    new_file = DATA_FILE.with_suffix(".tmp")
    try:
        new_file.write_text(json.dumps(habits, ensure_ascii=False, indent=2), encoding="utf-8")
        os.replace(new_file, DATA_FILE)
    except OSError as error:
        sys.exit(f"Cannot save {DATA_FILE}: {error}")


def add(name):
    if not name:
        sys.exit("A habit needs a name")
    habits = load()
    if name in habits:
        sys.exit(f"There is already a habit called {name}")
    habits[name] = []
    save(habits)
    print(f"Added {name}")


def done(name):
    habits = load()
    if name not in habits:
        sys.exit(f"There is no habit called {name}")
    today = date.today().isoformat()
    if today in habits[name]:
        print(f"{name} is already done today")
        return
    habits[name].append(today)
    save(habits)
    print(f"{name} is done for today")


def main(argv=None):
    parser = argparse.ArgumentParser(
        prog="python -m habits",
        description="Habits: a habit tracker for the command line.",
    )
    commands = parser.add_subparsers(dest="command", metavar="<command>", title="commands")
    add_parser = commands.add_parser("add", help="add a habit")
    add_parser.add_argument("name", type=str.strip, help='like "Read a book"')
    done_parser = commands.add_parser("done", help="mark a habit done for today")
    done_parser.add_argument("name", type=str.strip, help="the name you added it with")
    args = parser.parse_args(argv)
    if args.command is None:
        parser.print_help()
    elif args.command == "add":
        add(args.name)
    elif args.command == "done":
        done(args.name)


if __name__ == "__main__":
    main()
