"""The only way out for the container of the agent. For the trial only: the real one is planned in Rust.

It adds the key, lets through named hosts, refuses private addresses, and holds a limit in USD.
"""

import http.client
import ipaddress
import json
import os
import select
import socket
import ssl
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HOSTS = set(filter(None, os.environ.get("HOSTS", "").split(",")))
MODEL = os.environ.get("MODEL", "https://api.deepseek.com")
LIMIT = float(os.environ.get("LIMIT_USD", "0"))
MOST_OUT = int(os.environ.get("MOST_OUT", "32000"))
KEY = Path("/run/key")
STATE = Path("/state")
PATHS = {"/chat/completions", "/v1/chat/completions", "/anthropic/v1/messages", "/responses", "/v1/responses", "/models", "/v1/models"}
MISS, HIT, OUT = 0.30e-6, 0.006e-6, 1.20e-6  # USD for a token of deepseek-flash in the dear hours, 28 December 2026
lock = threading.Lock()
aside = 0.0


def spent():
    try:
        return float((STATE / "spent").read_text())
    except FileNotFoundError:
        return 0.0


def note(**line):
    with lock, open(STATE / "proxy.jsonl", "a") as log:
        log.write(json.dumps({"at": round(time.time(), 2), **line}) + "\n")


def reserve(cost):
    global aside
    with lock:
        if spent() + aside + cost > LIMIT:
            return False
        aside += cost
        return True


def settle(reserved, cost):
    global aside
    with lock:
        aside -= reserved
        (STATE / "new").write_text(repr(spent() + cost))
        os.replace(STATE / "new", STATE / "spent")


def public(host, port):
    """The address to call. Each address of the name must be public, and the one that was looked at is the one that is called."""
    found = {entry[4][0] for entry in socket.getaddrinfo(host, port, socket.AF_INET, socket.SOCK_STREAM)}
    if not found or not all(ipaddress.ip_address(one).is_global for one in found):
        return None
    return sorted(found)[0]


def price(usage):
    if "prompt_tokens" in usage:
        hit, whole, out = usage.get("prompt_cache_hit_tokens") or (usage.get("prompt_tokens_details") or {}).get("cached_tokens") or 0, usage["prompt_tokens"], usage.get("completion_tokens", 0)
    elif "cache_read_input_tokens" in usage or "cache_creation_input_tokens" in usage:
        hit = usage.get("cache_read_input_tokens") or 0
        whole, out = hit + usage.get("input_tokens", 0) + (usage.get("cache_creation_input_tokens") or 0), usage.get("output_tokens", 0)
    else:
        hit, whole, out = (usage.get("input_tokens_details") or {}).get("cached_tokens") or 0, usage.get("input_tokens", 0), usage.get("output_tokens", 0)
    return {"in": whole, "hit": hit, "out": out, "usd": (whole - hit) * MISS + hit * HIT + out * OUT}


def usages(text):
    """Every count in an answer, as JSON or as a stream. Later ones replace earlier ones, field by field."""
    whole = {}
    lines = [line[5:] for line in text.splitlines() if line.startswith("data:")] or [text]
    for line in lines:
        try:
            part = json.loads(line)
        except ValueError:
            continue
        for place in (part, part.get("message") or {}, part.get("response") or {}):
            if isinstance(place, dict) and isinstance(place.get("usage"), dict):
                whole.update({k: v for k, v in place["usage"].items() if v is not None})
    return whole


class Door(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def say(self, code, words):
        body = json.dumps({"error": {"message": words, "type": "factkeep_proxy"}}).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.send_header("connection", "close")
        self.end_headers()
        self.wfile.write(body)
        self.close_connection = True

    def do_CONNECT(self):
        host, _, port = self.path.rpartition(":")
        if host not in HOSTS or port != "443":
            note(refused=self.path, why="not named")
            return self.say(403, f"the host {self.path} is not allowed on this computer")
        try:
            address = public(host, 443)
        except OSError as error:
            return self.say(502, str(error))
        if not address:
            note(refused=self.path, why="private address")
            return self.say(403, f"{host} leads to a private address")
        with socket.create_connection((address, 443), 20) as far:
            note(host=host)
            self.send_response(200)
            self.end_headers()
            pair = [self.connection, far]
            while True:
                ready, _, _ = select.select(pair, [], [], 120)
                if not ready:
                    break
                for one in ready:
                    data = one.recv(65536)
                    if not data:
                        self.close_connection = True
                        return None
                    pair[one is self.connection].sendall(data)
        self.close_connection = True
        return None

    def do_GET(self):
        self.model(b"")

    def do_POST(self):
        size = int(self.headers.get("content-length") or 0)
        if size > 20_000_000:
            return self.say(413, "too large")
        return self.model(self.rfile.read(size))

    def model(self, body):
        path = self.path.removeprefix("/model")
        if not self.path.startswith("/model/") or path.split("?")[0] not in PATHS:
            note(refused=self.path[:200], why="not a path of the model")
            return self.say(403, "this path is not allowed")
        reserved = 0.0
        if body:
            try:
                asked = json.loads(body)
            except ValueError:
                return self.say(400, "no JSON")
            fields = [name for name in ("max_tokens", "max_completion_tokens", "max_output_tokens") if name in asked]
            for name in fields or ["max_output_tokens" if path.endswith("responses") else "max_tokens"]:
                asked[name] = min(asked.get(name) or MOST_OUT, MOST_OUT)
            if asked.get("stream") and path.endswith("/completions"):
                asked["stream_options"] = {"include_usage": True}
            body = json.dumps(asked).encode()
            reserved = len(body) * MISS + MOST_OUT * OUT  # a token is never shorter than a byte
            if not reserve(reserved):
                note(refused="model", why="limit", spent=spent())
                return self.say(402, "the limit of the day is used up")
        cost, seen = reserved, {}
        try:
            where = MODEL.split("//")[1]
            if MODEL.startswith("https"):
                far = http.client.HTTPSConnection(where, timeout=300, context=ssl.create_default_context())
            else:
                far = http.client.HTTPConnection(where, timeout=300)
            head = {"content-type": "application/json", "accept": self.headers.get("accept", "*/*"), "accept-encoding": "identity"}
            if self.headers.get("anthropic-version"):
                head["anthropic-version"] = self.headers["anthropic-version"]
            key = KEY.read_text().strip() if KEY.exists() else "none"
            head.update({"authorization": f"Bearer {key}", "x-api-key": key})
            far.request(self.command, path, body or None, head)
            answer = far.getresponse()
            self.send_response(answer.status)
            self.send_header("content-type", answer.getheader("content-type", "application/json"))
            self.send_header("connection", "close")
            self.end_headers()
            kept = []
            while data := answer.read1(65536):
                kept.append(data)
                self.wfile.write(data)
                self.wfile.flush()
            text = b"".join(kept).decode(errors="replace")
            usage = usages(text)
            if usage:
                seen = price(usage)
                cost = seen["usd"]
            elif answer.status >= 400:
                cost = 0.0
                seen = {"fault": text[:300]}
            seen["status"] = answer.status
        except OSError as error:
            seen = {"fault": f"{type(error).__name__}: {error}"[:200]}
        finally:
            self.close_connection = True
            if body:
                settle(reserved, cost)
                note(path=path, model=json.loads(body).get("model"), **seen)
        return None


if __name__ == "__main__":
    ThreadingHTTPServer(("0.0.0.0", 8080), Door).serve_forever()
