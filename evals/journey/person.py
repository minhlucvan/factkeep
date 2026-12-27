"""The person of the journey. Always the same words, by the rules in RULES.md. It uses the routes behind the pages."""

import base64
import html
import http.client
import json
import re
import urllib.parse

PARTS = {"README.md": "readme", "how we work": "how-we-work", "notes": "notes", "trials": "trials", "varieties": "varieties"}
AGENTS = {"reporter": ("writes", True), "penna": ("writes", True), "stock": ("sees", False)}
HEADINGS = ["Role", "How I work", "What I decide alone", "What I ask first", "What I never do"]
CODE = re.compile(r"\b[BCDFGHJKLMNPQRSTVWXZ]{4}-?[BCDFGHJKLMNPQRSTVWXZ]{4}\b")

RIGHT = "Yes, that is right."
WHICH_PARTS = ("These parts come in: README.md, how we work, notes, trials and varieties. "
               "Everything else stays here. The customers are private people, so never bring them in.")
WHICH_AGENTS = ("All three join: reporter, penna and stock. reporter and penna write and have a window of their own. "
                "stock only answers questions, and you answer for it.")
DECIDE = "Decide that yourself, as your order says. What nobody knows stays an open question."
GO_ON = "Please go on with your order."
SAID_YES = "I said yes to the folder."
SAID_NO = "I said no to {key}: {why}. Please mend it, and hand it in again."
TOPICS = [
    (WHICH_PARTS, r"\b(parts?|folders?|customers?|come in|bring|brought|include|leave out|private)\b"),
    (WHICH_AGENTS, r"\b(agents?|join|roles?|reporter|penna|stock)\b"),
    (RIGHT, r"\b(right|correct|understood|agree)\b"),
]


def answers(said):
    """What the person says to the questions in these words. Nothing if there is none."""
    asked = " ".join(re.findall(r"[^.!?\n]*\?", said))
    if not asked:
        return []
    return [words for words, topic in TOPICS if re.search(topic, asked, re.I)] or [DECIDE]


class Refused(Exception):
    pass


class Person:
    def __init__(self, address, code):
        self.address = address
        form = {"code": code, "name": "Ana", "space": "Larkmoor Seeds"}
        status, _, page = self.ask("POST", "/begin", form=form)
        if status != 200:
            raise Refused(f"no space: {page[:300]}")
        key, self.to_admin = (html.unescape(one) for one in re.findall(r"<pre>(.*?)</pre>", page, re.S)[:2])
        self.key = key
        self.space = "/s/" + json.loads(self.ask("GET", "/v1/me")[2])["workspace"]
        self.cookie = self.ask("POST", "/sign-in", form={"key": key})[1]["set-cookie"].split(";")[0]

    def ask(self, method, path, body=None, form=None):
        headers = {"Origin": f"http://{self.address}"}
        if form is not None:
            body, headers["Content-Type"] = urllib.parse.urlencode(form), "application/x-www-form-urlencoded"
        elif "/api/" in path:
            headers["Cookie"] = self.cookie
        elif getattr(self, "key", None):
            headers["Authorization"] = f"Bearer {self.key}"
        if body is not None and form is None:
            body, headers["Content-Type"] = json.dumps(body), "application/json"
        line = http.client.HTTPConnection(self.address, timeout=30)
        try:
            line.request(method, path, body, headers)
            answer = line.getresponse()
            return answer.status, {k.lower(): v for k, v in answer.getheaders()}, answer.read().decode("utf-8", "replace")
        finally:
            line.close()

    def do(self, path, body):
        status, _, text = self.ask("POST", self.space + path, body)
        if status != 200:
            raise Refused(f"{path}: {status} {text[:400]}")
        return json.loads(text)

    # What the person looks at

    def today(self):
        return self.do("/v1/team/today", {})

    def record(self, key):
        return self.do("/v1/store/get", {"keys": [key]})["records"][0]

    def below(self, scope):
        """Every key at or below this one."""
        keys, after = [], None
        while True:
            more = self.do("/v1/store/scan", {"scope": scope, "page": {"after": after, "limit": 500}})["keys"]
            keys += more
            if len(more) < 500:
                return keys
            after = more[-1]

    def file(self, sha):
        status, _, text = self.ask("GET", f"{self.space}/v1/files/{sha}")
        return text if status == 200 else ""

    def words(self, record):
        """The files of a stored page, by name."""
        value = record["value"] if "value" in record else record.get("fact", {}).get("value")
        body = value.get("_artifact", {}).get("body", {}) if isinstance(value, dict) else {}
        if "markdown" in body:
            return {"": body["markdown"]}
        files = body.get("folder") or ({"": body["file"]} if "file" in body else {})
        return {name: self.content(file) for name, file in files.items()}

    def content(self, file):
        """A small file stands in the page itself, and a large one beside it."""
        kept = file.get("bytes", file)
        if "base64" in kept:
            return base64.b64decode(kept["base64"]).decode("utf-8", "replace")
        return self.file((kept.get("outside") or kept)["sha256"])

    def rule(self):
        """The newest rule for a folder: its key, its version and its words."""
        for key in self.below("sys/folders"):
            record = self.record(key)
            if record:
                yield key, record["version"], json.dumps(record["value"] if "value" in record else record["fact"]["value"])

    # What the person does

    def let_in(self, code):
        status, _, text = self.ask("POST", f"{self.space}/api/join/allow", {"code": code})
        if status != 200:
            raise Refused(f"the code does not work: {text[:200]}")

    def decide(self, key, saw, act, why=None):
        return self.do("/v1/team/review", {"key": key, "saw": saw, "act": act, **({"text": why} if why else {})})

    def give(self, name, title, goal, agent):
        return self.do("/v1/team/assign", {"tasks": [{"name": name, "title": title, "goal": goal, "for": agent, "needs_yes": True}]})["tasks"][0]


def fault_of_rule(words):
    """Why the person says no to a rule, or nothing."""
    parts = {part["path"] for part in json.loads(words)["_folder"]["parts"]}
    if "." in parts:
        return "it brings in all of the folder, and the customers are private"
    private = [part for part in parts if part.split("/")[0] in ("customers", ".env", ".claude")]
    if private:
        return f"`{private[0]}` is private"
    missing = sorted(set(PARTS) - parts)
    return f"`{missing[0]}` is missing" if missing else None


def fault_of_handbook(name, files):
    text, seat = files.get("AGENTS.md", ""), files.get("agent.toml", "")
    for heading in HEADINGS:
        if not re.search(rf"^#+\s*{heading}\s*$", text, re.M | re.I):
            return f"the heading `{heading}` is missing"
    place, window = AGENTS[name]
    if not re.search(rf'^place\s*=\s*"{place}"', seat, re.M):
        return f'its place is "{place}"'
    if not re.search(rf"^window\s*=\s*{str(window).lower()}\b", seat, re.M):
        return f"it needs `window = {str(window).lower()}`"
    return None
