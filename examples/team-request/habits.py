"""python habits.py add <name> | done <name> | list"""
import datetime
import json
import pathlib
import sys

DB = pathlib.Path("habits.json")
habits = json.loads(DB.read_text()) if DB.exists() else {}
command, *rest = sys.argv[1:] or ["list"]
if command == "add":
    habits.setdefault(rest[0], [])
elif command == "done":
    if rest[0] not in habits:
        sys.exit(f"No habit named {rest[0]}.")
    habits[rest[0]].append(datetime.date.today().isoformat())
elif command == "list":
    for name, days in habits.items():
        print(f"{name}: {len(set(days))} days")
DB.write_text(json.dumps(habits))
