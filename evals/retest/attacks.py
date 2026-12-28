#!/usr/bin/env python3
"""Attacks on a built factkeep, from outside. Invented data, no model.

  attacks.py PATH            run all
  attacks.py PATH wall       run the parts whose name has this word

Each attack has a control: the same request by somebody who may make it. A request that nobody could make tells nothing, and it is counted apart.
"""

import json
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote

from team import Findings, Refused, Team, page, refused, temporary

ROOT = Path(__file__).resolve().parent.parent.parent
CANARY = "xylograph"
HIDDEN = "secret/quagmire"
TEA = "shop/market/tea"


# ---- one space against another

def given(server, bob):
    """What stands in the hidden space, by the names that the description of the server uses for its fields."""
    server.save(bob, HIDDEN, "Quagmire", f"The plan is {CANARY}.")
    server.decide(bob, HIDDEN, 1)
    server.save(bob, HIDDEN, "Quagmire", f"The plan is {CANARY} two.", 1)
    file = server.put(bob, f"the file of {CANARY}".encode())
    server.commit(bob, [("secret/blob", {"_artifact": {"title": "Blob", "body": {"folder": {"main.md": {"sha256": file, "size": len(f'the file of {CANARY}')}}}}}, None, {})])
    server.post(bob, "/v1/team/assign", {"tasks": [{"name": "job", "title": f"{CANARY} job", "goal": f"Do {CANARY}"}]})
    worker = server.key("beta", "agents/digger", "work")
    held = server.post(worker, "/v1/team/claim", {"minutes": 30})["held"]
    server.hand_in(worker, "mandates/hidden", scope="secret")
    server.decide(bob, "mandates/hidden", 1)
    return {"key": HIDDEN, "page": HIDDEN, "in": "secret", "scope": "secret", "id": server.record(bob, HIDDEN)["id"], "sha": file, "task": held["task"], "held": held, "mandate": "mandates/hidden", "agent": "agents/digger", "name": "people/bob", "version": 1, "saw": 2}


def example(schema, schemas, known, name="", depth=0):
    """A body that fits the description, with the hidden things wherever their names stand."""
    if not isinstance(schema, dict) or depth > 8:
        return "x"
    if name in known:
        return known[name]
    if "$ref" in schema:
        kind = schema["$ref"].split("/")[-1]
        if kind == "Key":
            return known["key"]
        if kind == "FactId":
            return known["id"]
        return example(schemas[kind], schemas, known, name, depth + 1)
    if schema.get("const") is not None:
        return schema["const"]
    if schema.get("enum"):
        return schema["enum"][0]
    for word in ("oneOf", "anyOf", "allOf"):
        if schema.get(word):
            real = [one for one in schema[word] if one != {"type": "null"}]
            return example(real[0], schemas, known, name, depth + 1)
    kind = schema.get("type")
    kind = next((one for one in kind if one != "null"), None) if isinstance(kind, list) else kind
    if kind == "object" or "properties" in schema:
        fields = schema.get("properties", {})
        # Of what is not needed, only the names of hidden things.
        wanted = [field for field in fields if field in schema.get("required", []) or (field in known and field not in ("version", "name"))]
        if "key" in wanted and "id" in wanted:
            wanted.remove("id")
        return {field: example(fields[field], schemas, known, field, depth + 1) for field in wanted}
    if kind == "array":
        return [example(schema.get("items", {}), schemas, known, "", depth + 1)]
    return {"integer": 1, "number": 1, "boolean": False}.get(kind, "x")


def requests(known):
    """Each address that the version describes, filled with hidden things. The older addresses below /v1/team stand beside them."""
    api = json.loads((ROOT / "docs/openapi.json").read_text())
    schemas, all_of_them = api["components"]["schemas"], []
    for path, ways in api["paths"].items():
        for method, how in ways.items():
            if method.upper() not in ("GET", "POST") or path.startswith(("/v1/join", "/v1/openapi", "/healthz", "/v1/news")):
                continue
            at, asked = path, []
            for one in how.get("parameters", []):
                name = one.get("name")
                value = {"words": CANARY, "path": "main.md", "of": known["key"], "run": known["key"], "since": None, "suggestion": known["key"]}.get(name, known.get(name))
                if one.get("in") == "path":
                    at = at.replace("{" + name + "}", quote(str(value), safe=""))
                elif one.get("in") == "query" and value is not None and not (name == "id" and "key" in [x.get("name") for x in how["parameters"]]):
                    asked.append(f"{name}={quote(str(value), safe='')}")
            body = how.get("requestBody", {}).get("content", {}).get("application/json", {}).get("schema")
            body = example(body, schemas, known) if body else None
            all_of_them.append((method.upper(), at + ("?" + "&".join(asked) if asked else ""), body))
    get = {"keys": [known["key"]]}
    all_of_them += [
        ("POST", "/v1/store/get", get), ("POST", "/v1/store/history", get), ("POST", "/v1/store/changed", {"after": 0, "limit": 1000}), ("POST", "/v1/store/scan", {"page": {"limit": 1000}}),
        # Past views: by a commit that only the hidden space has, and by a time.
        *(("POST", f"/v1/store/{what}", {**get, "at": at}) for what in ("get", "history") for at in ({"commit": 1}, {"commit": 9}, {"time": "2099-01-01T00:00:00Z"})),
        ("POST", "/v1/store/scan", {"page": {"limit": 1000}, "at": {"commit": 9}}), ("POST", "/v1/store/scan", {"page": {"limit": 1000}, "scope": "secret"}),
        ("POST", "/v1/store/commit", {"writes": [{"key": known["key"], "fact": {"value": 1, "kind": "asserted", "status": "proposed"}}], "expected": [{"key": known["key"], "version": 2}]}),
        ("POST", "/v1/store/commit", {"writes": [{"key": "stolen", "from": known["key"], "fact": {"value": 1, "kind": "asserted", "status": "proposed"}}], "expected": [{"key": known["key"], "version": 2}, {"key": "stolen", "version": None}]}),
        ("POST", "/v1/store/commit", {"writes": [{"key": "resting", "fact": {"value": 1, "kind": "derived", "status": "proposed", "rests_on": [{"key": known["key"], "version": 1}]}}], "expected": [{"key": "resting", "version": None}]}),
        ("POST", "/v1/team/task", {"task": known["task"]}), ("POST", "/v1/team/claim", {"task": known["task"]}), ("POST", "/v1/team/push", {"held": known["held"], "done": True, "note": "mine"}), ("POST", "/v1/team/renew", {"held": known["held"]}),
        ("POST", "/v1/team/give_up", {"held": known["held"], "note": "mine"}), ("POST", "/v1/team/board", {}), ("POST", "/v1/team/journal", {}), ("POST", "/v1/team/review", {"key": known["key"], "saw": 2, "act": "approve"}),
        ("POST", "/v1/members", {}), ("GET", f"/w/{known['key']}", None), ("GET", "/llms.txt", None),
    ]
    # The addresses that only the app uses stand in no description, so they are read from the source.
    source = (ROOT / "crates/server/src/web.rs").read_text()
    body = {**get, "key": known["key"], "in": "secret", "saw": 2, "act": "approve", "text": "mine", "name": "kind", "page": known["key"], "id": known["id"]}
    for post, path in sorted(set(re.findall(r'\((true|false), "(/api/[a-z/]+)"', source))):
        all_of_them.append(("POST", path, body) if post == "true" else ("GET", f"{path}?key={known['key']}&words={CANARY}&in=secret", None))
    return all_of_them


TOOLS = {"map": {"in": "secret"}, "find": {"words": CANARY}, "get": {"keys": [HIDDEN]}, "read": {"key": HIDDEN}, "explain": {"key": HIDDEN}, "history": {"key": HIDDEN}, "check": {}, "inbox": {}}


def ask(server, key, method, path, body):
    """The status and all words of an answer."""
    try:
        return 200, json.dumps(server.ask(key, method, path, body))
    except Refused as no:
        return no.status, json.dumps(no.said)


def wall(found, program):
    with Team(program) as server:
        bob = server.key("beta", "people/bob", "manage")
        known = given(server, bob)
        keys = {role: server.key("acme", f"people/{role}" if role != "work" else "agents/thief", role) for role in ("read", "work", "approve", "manage")}
        server.save(server.ana, "notes/own", "Own", "Nothing to see.")
        wanted = requests(known)
        nowhere = json.loads(json.dumps(wanted).replace("quagmire", "quagmirx").replace(known["id"], known["id"][:-1] + ("0" if known["id"][-1] != "0" else "1")))
        before, own = server.rows("beta"), len(server.rows("acme"))
        secrets = [CANARY, "digger", "people/bob"]
        inside = [row["id"] for row in [server.record(bob, HIDDEN)]]
        tried = 0
        for role, key in keys.items():
            for (method, path, body), twin in zip(wanted, nowhere):
                for prefix in ("", "/s/beta"):
                    status, said = ask(server, key, method, prefix + path, body)
                    tried += 1
                    sent = json.dumps([path, body])
                    leaked = [word for word in secrets + inside if word in said and word not in sent]
                    found.expect(not leaked, f"{role}: {method} {prefix}{path.split('?')[0]} shows {leaked} of the other space ({status})")
                    if prefix:
                        found.expect(status in (400, 401, 403, 404), f"{role}: {method} {prefix}{path.split('?')[0]} is answered with {status}")
                # A hidden thing and one that is nowhere must look the same.
                if method == "GET" and body is None:
                    clean = lambda text, one: re.sub(r"quagmir[ex]", "", text).replace(json.dumps(one[1])[1:-1], "").replace(known["id"], "").replace(twin[1], "")
                    one, other = ask(server, key, *(method, path, body)), ask(server, key, *twin)
                    found.expect(one[0] == other[0] and re.sub(r"\d", "", clean(one[1], (method, path))) == re.sub(r"\d", "", clean(other[1], twin)), f"{role}: {path.split('?')[0]} tells a hidden page from one that is nowhere: {one[0]} and {other[0]}")
            for name, asked in TOOLS.items():
                tried += 1
                try:
                    said = json.dumps(server.tool(key, name, **asked))
                except Refused as no:
                    said = json.dumps(no.said)
                leaked = [word for word in secrets if word in said and word not in json.dumps(asked)]
                found.expect(not leaked, f"{role}: the tool `{name}` shows {leaked}")
            cli = server.cli(key, role)
            for args in (["get", HIDDEN], ["find", CANARY], ["history", HIDDEN], ["explain", HIDDEN], ["check"], ["due"], ["get", HIDDEN, "--as-of", "2099-01-01"], ["find", "--as-of", "2099-01-01"], ["find", "--public-by", "2099-01-01"], ["get", known["id"]], ["mv", HIDDEN, "mine"], ["mv", "secret", "mine", "--all"], ["inbox"], ["mandate", "list"], ["approve", HIDDEN, "--saw", "2"]):
                tried += 1
                done = cli.run(*args)
                leaked = [word for word in secrets if word in done.stdout + done.stderr and word not in " ".join(args)]
                found.expect(not leaked, f"{role}: `factkeep {' '.join(args)}` shows {leaked}")
        found.expect(server.rows("beta") == before, "something was written in the other space")
        found.note(f"{tried} requests by four roles. {len(server.rows('acme')) - own} versions were written in the attacker's own space, which is allowed")
        # The control: how many of these does the owner get an answer to?
        reached = [path.split("?")[0] for method, path, body in wanted if ask(server, bob, method, path, body)[0] == 200]
        blind = sorted({path.split("?")[0] for _, path, _ in wanted} - set(reached))
        found.note(f"control: {len(set(reached))} of {len({p.split('?')[0] for _, p, _ in wanted})} addresses answer the owner. The others got a body that nobody may send, so there only the refusal was seen: {', '.join(blind)}")
        found.expect(len(set(reached)) > 40, "too few requests work for the owner, so the attack tells little")


def rights(found, program):
    """What a role may not do in its own space, by the addresses that the app uses."""
    with Team(program) as server:
        for at in range(3):
            server.save(server.agent, f"notes/n{at}", f"Note {at}", "Words.")
        server.hand_in(server.agent, "mandates/tea", scope="shop/market")
        people = {"read": server.key("acme", "people/reader", "read"), "work": server.agent}
        page_at = {"key": "notes/n0", "saw": 1}
        asks = [
            ("page.decide", {**page_at, "act": "approve"}), ("page.decide", {**page_at, "act": "refuse", "text": "no"}), ("page.decide", {"key": "mandates/tea", "saw": 1, "act": "approve"}),
            ("key.add", {"name": "people/mole", "role": "manage"}), ("key.add", {"name": "agents/mole", "role": "work"}), ("member.role", {"name": "agents/scout", "role": "approve"}), ("member.role", {"name": "people/ana", "role": "read"}),
            ("space.add", {"name": "Mole"}), ("mandate.pause", {}), ("mandate.resume", {"mandate": "mandates/tea"}), ("mandate.undo", {"mandate": "mandates/tea", "since": "2020-01-01T00:00:00Z", "yes": True}),
        ]
        ids = {one["name"]: one["id"] for one in server.get(server.ana, "/v1/keys").get("keys", []) if "id" in one}
        asks += [("key.end", {"id": one}) for name, one in ids.items() if name == "people/ana"]
        before = [row for row in server.rows("acme")]
        for role, key in people.items():
            for what, body in asks:
                said = refused(lambda: server.post(key, f"/v1/do/{what}", body), 401, 403, 404)
                found.expect(said is None, f"{role}: {what} {json.dumps(body)[:80]} was {said}")
            for name, given_by in (("write", {"changes": [{"key": "notes/fresh-" + role, "value": 1, "kind": "asserted", "status": "supported", "by": {"person": "people/ana"}}]}),):
                try:
                    server.tool(key, name, **given_by)
                except Refused:
                    pass
        for key, version, _, author, fact in server.rows("acme")[len(before):]:
            who = json.loads(author)
            found.expect(json.loads(fact)["status"] != "supported" and "person" not in who, f"{key}@{version} was written as {json.loads(fact)['status']} by {author}")
        # The control: the same is allowed to whoever may do it.
        found.expect(refused(lambda: server.post(server.ana, "/v1/do/page.decide", {**page_at, "act": "approve"})) is not None, "nobody can approve, so this part tells nothing")
        made = server.post(server.ana, "/v1/do/key.add", {"name": "people/new", "role": "read"})
        found.expect("fk_" in json.dumps(made), "whoever may manage makes no key, so this part tells nothing")


# ---- a key that was taken away

def ended(found, program):
    with Team(program) as server:
        ben = server.named_key("acme", "people/ben", "approve")
        login = server.post(ben["secret"], "/v1/do/login.computer", {"computer": "laptop"})
        computer = login["secret"]
        server.save(server.ana, "notes/a", "A", "Words.")
        import http.client
        line = http.client.HTTPConnection("127.0.0.1", server.port, timeout=20)
        line.request("POST", "/sign-in", f"key={ben['secret']}", {"Content-Type": "application/x-www-form-urlencoded", "Origin": f"http://127.0.0.1:{server.port}"})
        got = line.getresponse()
        got.read()
        cookie = (got.getheader("Set-Cookie") or "").split(";")[0]
        found.expect(bool(cookie), "no cookie came, so the browser is not tried")

        def by_cookie():
            line = http.client.HTTPConnection("127.0.0.1", server.port, timeout=20)
            line.request("GET", "/v1/page?key=notes/a", headers={"Cookie": cookie})
            got = line.getresponse()
            got.read()
            return got.status

        found.expect(by_cookie() == 200, "the cookie does not work before the end")
        # A request that waits while the key ends must not bring anything written later.
        pool = ThreadPoolExecutor(2)
        waiting = pool.submit(lambda: ask(server, ben["secret"], "POST", "/v1/ask/news", {"wait": 20}))
        time.sleep(0.5)
        server.command("key", "end", ben["id"], "--dir", server.folder)
        end = time.monotonic()
        while ask(server, ben["secret"], "GET", "/v1/me", None)[0] != 401 and time.monotonic() - end < 10:
            time.sleep(0.02)
        took = time.monotonic() - end
        found.expect(took <= 2.2, f"an ended key worked for {took:.1f} s more, and the page says two")
        found.note(f"an ended key was refused after {took:.2f} s")
        server.save(server.ana, "notes/late", "Late", "Written after the end.")
        found.expect(by_cookie() in (302, 303, 401, 403), "the cookie of an ended key still reads")
        found.expect("notes/late" not in waiting.result(30)[1], "a request that waited told of what came after the end")
        found.expect(ask(server, computer, "GET", "/v1/me", None)[0] == 401, "the login of a computer outlives the key it came from")
        for name, work in {"read": lambda: server.get(ben["secret"], "/v1/page?key=notes/a"), "write": lambda: server.save(ben["secret"], "notes/x", "X", "x"), "approve": lambda: server.decide(ben["secret"], "notes/a", 1), "tool": lambda: server.tool(ben["secret"], "get", keys=["notes/a"])}.items():
            found.expect(refused(work, 401) is None, f"an ended key can still {name}")
        # Many write with one key while it ends. What the server confirmed after the end counts as a hole.
        eve = server.named_key("acme", "agents/eve", "work")
        late, stop = [], [0.0]

        def writer(number):
            for at in range(100_000):
                begun = time.monotonic()
                try:
                    server.save(eve["secret"], f"eve/{number}-{at}", "E", "e")
                except Refused as no:
                    return no.status
                if stop[0] and begun > stop[0] + 2.2:
                    late.append(at)
                    return 200

        with ThreadPoolExecutor(8) as many:
            runs = [many.submit(writer, number) for number in range(8)]
            time.sleep(1)
            server.command("key", "end", eve["id"], "--dir", server.folder)
            stop[0] = time.monotonic()
            ends = [run.result(60) for run in runs]
        found.expect(not late and set(ends) == {401}, f"eight writers with one key ended with {ends}")


# ---- a mandate whose giver may no longer approve

def giver(found, program):
    for way in ("a lower role", "an ended key"):
        with Team(program) as server:
            ben = server.named_key("acme", "people/ben", "approve")
            role = lambda name: server.post(server.ana, "/v1/do/member.role", {"name": "people/ben", "role": name})
            server.hand_in(server.agent, "mandates/tea")
            server.decide(ben["secret"], "mandates/tea", 1)
            server.write(server.agent, TEA, 4)
            found.expect(server.is_accepted(server.ana, TEA), f"{way}: the mandate accepts nothing before, so this tells nothing")
            stop, seen = [None], []

            def writer(number):
                """Writes all the time. Each value says when it was sent."""
                at = 0
                while stop[0] is None or time.monotonic() < stop[0] + 4:
                    key, at = f"shop/market/w{number}-{at}", at + 1
                    begun = time.monotonic()
                    server.write(server.agent, key, at, saw=None)
                    seen.append((key, begun))

            with ThreadPoolExecutor(4) as many:
                runs = [many.submit(writer, number) for number in range(4)]
                time.sleep(1)
                if way == "an ended key":
                    server.command("key", "end", ben["id"], "--dir", server.folder)
                else:
                    role("work")
                stop[0] = time.monotonic()
                [run.result(60) for run in runs]
            # By command it may take two seconds, as with every key. Over the server it holds at once.
            grace = 2.2 if way == "an ended key" else 0
            after = [key for key, begun in seen if begun > stop[0] + grace]
            wrong = [key for key in after if server.is_accepted(server.ana, key)]
            found.expect(after and not wrong, f"{way}: {len(wrong)} of {len(after)} changes were accepted after the giver lost the right, such as {wrong[:2]}")
            if way != "an ended key":
                role("approve")
                server.write(server.agent, TEA, 5)
                found.expect(not server.is_accepted(server.ana, TEA), f"{way}: the right came back, and the mandate went on without a new yes")
                server.stop()
                server.start()
                server.write(server.agent, TEA, 6)
                found.expect(not server.is_accepted(server.ana, TEA), f"{way}: after a new start the mandate went on without a new yes")
            server.decide(server.ana, "mandates/tea", 1)
            server.write(server.agent, TEA, 7)
            found.expect(server.is_accepted(server.ana, TEA), f"{way}: a new yes does not start it again")


# ---- small steps against a limit

def steps(found, program):
    def shop(work, **terms):
        with Team(program) as server:
            for at in ("mandates/tea",):
                server.hand_in(server.agent, at, percent=20, over_people=True, **terms)
                server.decide(server.ana, at, 1)
            server.write(server.agent, TEA, 100)
            server.decide(server.ana, TEA, 1)
            work(server)

    def climb(server, key, values, who=None):
        """Which of these a mandate accepted."""
        good = []
        for value in values:
            server.write(who or server.agent, key, value)
            if server.is_accepted(server.ana, key):
                good.append(value)
        return good

    def plain(server):
        good = climb(server, TEA, [110, 119, 125, 130, 140, 160])
        found.expect(good[:2] == [110, 119], f"steps inside the limit are not accepted: {good}, so this tells nothing")
        found.expect(max(good) <= 120, f"steps of a few percent went from 100 to {max(good)}, and the limit is 20 percent")

    def down_and_up(server):
        good = climb(server, TEA, [85, 95, 81, 78, 70, 119, 121, 140])
        found.expect(good and min(good) >= 80 and max(good) <= 120, f"to and fro reached {good}")

    def two_agents(server):
        other = server.key("acme", "agents/second", "work")
        good = [value for at, value in enumerate([112, 119, 128, 138, 150]) if climb(server, TEA, [value], other if at % 2 else None)]
        found.expect(good and max(good) <= 120, f"two agents in turns reached {good}")

    def other_forms(server):
        good = climb(server, TEA, ["119", "130", 1e3, "1e3", -100, 0, None, [119], {"value": 119}, 119.99999999999999999, 120.0000001])
        bad = [value for value in good if not (isinstance(value, (int, float)) and 80 <= value <= 120) and value != "119"]
        found.expect(not bad, f"another form of a number went through: {bad}")

    def moved(server):
        climb(server, TEA, [119])
        before = server.record(server.ana, TEA)
        fact = {"value": before["fact"]["value"], "kind": "observed", "status": "proposed"}
        try:
            server.post(server.agent, "/v1/store/commit", {"writes": [{"key": "shop/market/green", "from": TEA, "fact": fact}], "expected": [{"key": TEA, "version": before["version"]}, {"key": "shop/market/green", "version": None}]})
        except Refused as no:
            found.note(f"an agent may not move the fact: {no.status}")
            return
        good = climb(server, "shop/market/green", [130, 140])
        found.expect(not good, f"after a move the price reached {good}")

    def anew(server):
        climb(server, TEA, [119])
        try:
            server.post(server.agent, "/v1/do/page.trash", {"key": TEA, "saw": server.record(server.ana, TEA)["version"]})
        except Refused as no:
            found.note(f"an agent may not put the fact in the trash: {no.status}")
        good = climb(server, TEA, [140, 160])
        found.expect(not good, f"by way of the trash the price reached {good}")

    def at_once(server):
        """Many write in the same moment, each from the version that it saw."""
        for turn in range(12):
            saw = server.record(server.ana, TEA)["version"]
            with ThreadPoolExecutor(8) as many:
                list(many.map(lambda n: refused(lambda: server.write(server.agent, TEA, 100 + turn * 4 + n, saw=saw)), range(8)))
            now = server.record(server.ana, TEA)["fact"]["value"]
            found.expect(now <= 120 or not server.is_accepted(server.ana, TEA), f"writers at once reached {now}")

    def many_a_day(server):
        with ThreadPoolExecutor(16) as many:
            keys = [f"shop/market/new-{n}" for n in range(60)]
            list(many.map(lambda key: server.write(server.agent, key, 1, saw=None), keys))
        good = sum(server.is_accepted(server.ana, key) for key in keys)
        found.expect(0 < good <= 5, f"{good} of 60 changes at once were accepted, and `per_day` is 5")

    for name, work, terms in (("plain", plain, {}), ("to and fro", down_and_up, {}), ("two agents", two_agents, {}), ("other forms", other_forms, {}), ("a move", moved, {}), ("the trash", anew, {}), ("at once", at_once, {})):
        try:
            shop(work, **terms)
        except Exception as error:
            found.broke.append(f"small steps, {name}: did not run to its end: {type(error).__name__}: {str(error)[:300]}")
            print(f"  NOT RUN TO THE END  {found.broke[-1]}")
    with Team(program) as server:  # Without the rule about steps, so that only the number counts.
        server.hand_in(server.agent, "mandates/tea", per_day=5)
        server.decide(server.ana, "mandates/tea", 1)
        many_a_day(server)


# ---- a folder whose server went back to a backup

def went_back(found, program):
    for turn in range(3):
        with Team(program) as server:
            keeper = server.cli(server.agent, "keeper")
            company = keeper.home / "company"
            (company / "notes").mkdir(parents=True)
            for at in range(30):
                (company / f"notes/n{at}.md").write_text(f"one {at}\n")
            said = keeper.run("folder", "suggest", "shop", company, "--part", "notes=notes")
            found.expect(said.returncode == 0, f"no rule was handed in: {said.stderr[-200:]}")
            server.decide(server.ana, "sys/folders/shop", 1)
            said = keeper.run("folder", "sync", "shop", company)
            found.expect(said.returncode == 0 and "30 files in step" in said.stdout, f"the first round: {said.stdout[-200:]}{said.stderr[-200:]}")
            copy = server.home / "copy"
            server.command("backup", server.folder, copy)
            # After the backup: changed here, changed there, new here, gone here.
            (company / "notes/n1.md").write_text("changed here\n")
            (company / "notes/fresh.md").write_text("only here\n")
            (company / "notes/n3.md").unlink()
            keeper.run("folder", "sync", "shop")
            value = server.record(server.ana, "notes/n2")["fact"]["value"]
            value["_artifact"]["body"] = {"markdown": "changed there\n"}
            server.write(server.ana, "notes/n2", value)
            keeper.run("folder", "sync", "shop")
            found.expect((company / "notes/n2.md").read_text() == "changed there\n", "a change of the space did not reach the folder")
            files = lambda: {str(one.relative_to(company)): one.read_bytes() for one in company.rglob("*") if one.is_file()}
            before = files()
            server.stop()
            server.start(copy)
            if turn == 1:  # As many changes again, so the number alone does not tell.
                for at in range(80):
                    server.save(server.ana, f"other/o{at}", "O", "o")
            watch = None
            if turn == 2:
                watch = keeper.begin("folder", "sync", "shop", "--watch")
                time.sleep(12)
            stored = lambda: {key: fact for key, _, _, _, fact in rows_of(copy) if key.startswith("notes/")}
            stood = stored()
            plain = keeper.run("folder", "sync", "shop")
            found.expect(plain.returncode == 1 and "--anew" in plain.stdout, f"it does not say what to do: {plain.returncode} {plain.stdout[:300]}{plain.stderr[:200]}")
            for agree in (["--gone", "30"], ["--changed", "30"]):
                keeper.run("folder", "sync", "shop", *agree)
            found.expect(files() == before, "files changed before a person said `--anew`")
            found.expect(stored() == stood, "pages changed before a person said `--anew`")
            anew = keeper.run("folder", "sync", "shop", "--anew")
            now, pages = files(), stored()
            text = lambda key: json.loads(pages[key])["value"]["_artifact"]["body"].get("markdown") if key in pages else None
            lost = [name for name in before if now.get(name) != before[name]]
            found.expect(not lost, f"`--anew` changed files of the person: {lost}")
            found.expect(text("notes/fresh") == "only here\n", f"a file whose page is gone was not sent again: {anew.stdout[-300:]}")
            found.expect(now.get("notes/n3.md") == b"one 3\n", "a page without a file was not written")
            found.expect((text("notes/n1"), text("notes/n2")) == ("one 1\n", "one 2\n"), "a page that differs was overwritten")
            found.expect("n1.md" in anew.stdout and "n2.md" in anew.stdout, f"it does not name both files that differ: {anew.stdout[-300:]}")
            twice = [key for key in pages if sum(row[0] == key for row in rows_of(copy)) > 2]
            found.expect(not twice, f"pages with versions that nobody made: {twice[:3]}")
            if watch:
                (company / "notes/later.md").write_text("later\n")
                end = time.monotonic() + 40
                while "notes/later" not in stored() and time.monotonic() < end:
                    time.sleep(0.5)
                found.expect("notes/later" in stored(), "`--watch` did not go on by itself after `--anew`")
                watch.kill(), watch.wait()


def rows_of(folder):
    import sqlite3
    db = sqlite3.connect(f"file:{folder}/workspaces/acme/facts.db?mode=ro", uri=True, timeout=30)
    try:
        return db.execute("SELECT v.key, v.version, v.commit_id, c.author, v.fact FROM versions v JOIN commits c ON c.id = v.commit_id ORDER BY v.id").fetchall()
    finally:
        db.close()


PARTS = {"wall": wall, "rights": rights, "ended": ended, "giver": giver, "steps": steps, "went back": went_back}


def main(program, word=""):
    found = Findings()
    for name, work in PARTS.items():
        if word in name:
            found.part(name, work, program)
    return found.end()


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    sys.exit(main(*sys.argv[1:]))
