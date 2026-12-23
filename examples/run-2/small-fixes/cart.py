"""A tiny shopping cart: python cart.py add <name> <price> <quantity> | total"""
import collections
import json
import pathlib
import sys

CART = pathlib.Path("cart.json")


def load():
    return json.loads(CART.read_text()) if CART.exists() else []


def total(items):
    quantities = collections.Counter()
    for item in items:
        quantities[item["name"]] += item["quantity"]
    result = 0
    for item in items:
        price = item["price"] * item["quantity"]
        if quantities[item["name"]] >= 10:
            price *= 0.9
        result += price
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
