"""Says what runs out within two weeks, if it sells as in the newest month."""

import json
import sys

request = json.load(sys.stdin)
if request["protocol"] != 1:
    sys.exit(f"this script knows protocol 1, and the request has {request['protocol']}")

orders = [fact for fact in request["facts"] if fact["key"].startswith("shop/orders/") and isinstance(fact["value"], dict)]
stock = [fact for fact in request["facts"] if fact["key"].startswith("shop/stock/")]
if not orders:
    sys.exit("there is no month with orders: add a fact such as shop/orders/2026-05")

newest = max(orders, key=lambda fact: fact["key"])
lines, facts = [], []
for fact in sorted(stock, key=lambda fact: fact["key"]):
    name = fact["key"].rsplit("/", 1)[1]
    in_a_day = newest["value"].get(name, 0) / 30
    days = int(fact["value"] / in_a_day) if in_a_day else None
    if days is not None and days < 14:
        lines.append(f"- {name}: {fact['value']} left, enough for {days} days")
        facts.append({"name": f"{name}-days", "value": days, "text": "days until none is left", "rests_on": [fact["key"], newest["key"]]})
title = f"# Order {', '.join(fact['name'].removesuffix('-days') for fact in facts)}" if facts else "# Nothing must be ordered"
# What happened is data as well. It says why this was asked, and nothing more.
event = request["event"]
why = [f"Asked because {event['key']} changed.", ""] if event and event["on"] == "changed" else []
report = [title, "", *why, *(lines or ["Everything lasts for two weeks."])]
json.dump({"protocol": 1, "report": "\n".join(report), "facts": facts}, sys.stdout)
