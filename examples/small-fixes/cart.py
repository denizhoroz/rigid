"""A tiny shopping cart: python cart.py add <name> <price> <quantity> | total"""
import json
import pathlib
import sys
from collections import Counter

CART = pathlib.Path("cart.json")


def load():
    return json.loads(CART.read_text()) if CART.exists() else []


def total(items):
    counts = Counter()
    for item in items:
        counts[item["name"]] += item["quantity"]
    result = 0
    for item in items:
        price = item["price"] * item["quantity"]
        result += price * 0.9 if counts[item["name"]] >= 10 else price
    return round(result, 2)


def main(args):
    items = load()
    if args[:1] == ["add"]:
        name, price, quantity = args[1:]
        items.append({"name": name, "price": float(price), "quantity": int(quantity)})
        CART.write_text(json.dumps(items))
        print(f"Added {name}")
    elif args == ["total"]:
        print(f"{total(items):.2f}")
    else:
        print(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
