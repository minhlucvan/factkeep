"""The hard stop of a paid test. No session starts if it could take the sum over the limit, and what was spent stays known after a crash."""

import json
import threading
from pathlib import Path

from team import HERE  # noqa: F401  (it also makes `agents` importable)

# US dollars for a million tokens: input, output, read from the cache, written to it for 5 minutes and for an hour. From evals/journey/window.py
PRICES = {"claude-haiku-5-5": (0.10, 0.50, 0.010, 0.125, 0.20)}
DEAREST = (10, 50, 1, 12.5, 20)


def seen_cost(transcript):
    """What the answers in this transcript cost. A killed session never says its price."""
    last = {}
    for line in Path(transcript).read_text(errors="replace").splitlines() if Path(transcript).exists() else []:
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if isinstance(event, dict) and event.get("type") == "assistant" and event["message"].get("usage"):
            last[event["message"].get("id")] = event["message"]
    total = 0
    for message in last.values():
        usage, (read_in, out, read, five, hour) = message["usage"], PRICES.get(message.get("model"), DEAREST)
        hours = (usage.get("cache_creation") or {}).get("ephemeral_1h_input_tokens", 0)
        total += usage.get("input_tokens", 0) * read_in + usage.get("output_tokens", 0) * out + usage.get("cache_read_input_tokens", 0) * read + (usage.get("cache_creation_input_tokens", 0) - hours) * five + hours * hour
    return total / 1e6


class Purse:
    def __init__(self, path, limit, each):
        """`each`: the limit of one session in USD."""
        self.path, self.limit, self.each, self.lock = Path(path), limit, each, threading.Lock()
        self.kept = json.loads(self.path.read_text()) if self.path.exists() else {"done": 0.0, "open": {}}
        # A session that was open when the program ended has no price, so it counts with its whole limit.
        self.kept["done"] += sum(self.kept["open"].values())
        self.kept["open"] = {}

    def save(self):
        self.path.write_text(json.dumps(self.kept, indent=1))

    def spent(self):
        return self.kept["done"]

    def take(self, name):
        """Whether this session may start. If so, its whole limit is set aside."""
        with self.lock:
            if self.kept["done"] + sum(self.kept["open"].values()) + self.each > self.limit:
                return False
            self.kept["open"][name] = self.each
            self.save()
            return True

    def pay(self, name, usd, transcript, killed):
        """The price that the session named, or what its transcript shows. A killed one may have had one more answer under way."""
        price = min(self.each, 1.5 * seen_cost(transcript) + 0.005) if killed or not usd else usd
        with self.lock:
            self.kept["open"].pop(name, None)
            self.kept["done"] += price
            self.save()
        return price
