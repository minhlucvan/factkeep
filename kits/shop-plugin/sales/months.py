"""Adds up what each month sold. A fact shop/orders/2026-05 has a value such as {"milk": 140, "tea": 95}."""

import json
import sys

request = json.load(sys.stdin)
if request["protocol"] != 1:
    sys.exit(f"this script knows protocol 1, and the request has {request['protocol']}")

months = {}
for fact in request["facts"]:
    if isinstance(fact["value"], dict):
        months[fact["key"]] = sum(fact["value"].values())
if not months:
    sys.exit("there is no month with orders: add a fact such as shop/orders/2026-05")

name = lambda key: key.rsplit("/", 1)[1]
best = max(months, key=months.get)
rows = [f"| {name(key)} | {sold} |" for key, sold in sorted(months.items())]
report = [f"# {name(best)} sold best", "", "| Month | Sold |", "| --- | --- |", *rows]
facts = [
    {"name": f"sold-{name(key)}", "value": sold, "text": "pieces sold", "rests_on": [key]}
    for key, sold in sorted(months.items())
]
json.dump({"protocol": 1, "report": "\n".join(report), "facts": facts}, sys.stdout)
