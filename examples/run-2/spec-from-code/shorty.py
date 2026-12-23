import json
import pathlib
import random
import string
import sys
import time

DB = pathlib.Path("links.json")
MAX_AGE = 3 * 24 * 60 * 60


def load():
    try:
        links = json.loads(DB.read_text())
        if not isinstance(links, dict):
            raise ValueError
        return links
    except FileNotFoundError:
        return {}
    except (OSError, ValueError):
        raise SystemExit(f"Cannot read {DB}. It was left unchanged: repair it or move it away, then try again")


def add(url):
    if not url.startswith(("http://", "https://")):
        raise SystemExit("Not a link: it must start with http:// or https://")
    links = load()
    code = "".join(random.choices(string.ascii_lowercase, k=6))
    links[code] = {"url": url, "created": time.time(), "opened": 0}
    DB.write_text(json.dumps(links))
    return code


def open_link(code):
    links = load()
    link = links.get(code)
    if link is None:
        raise SystemExit("Unknown code")
    if time.time() - link["created"] > MAX_AGE:
        raise SystemExit("This link has expired")
    link["opened"] += 1
    DB.write_text(json.dumps(links))
    return link["url"]


if __name__ == "__main__":
    command, value = sys.argv[1:]
    print({"add": add, "open": open_link}[command](value))
