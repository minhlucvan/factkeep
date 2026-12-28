#!/usr/bin/env python3
"""Attacks on what needs a whole story before it works: signing, trying other words, mandates, tools, folders, logins.

  hard.py PATH

`attacks.py` found no request that works for these addresses. Here each has one, sent first by the one who may.
Then the same is sent by four roles of another space, and by everyone in the same space who may not.
"""

import hashlib
import json
import sys
import time
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import Request, urlopen

from attacks import CANARY, GONE, http, shows
from team import Findings, Refused, Team

PAGE = f"handbook/{CANARY}"
OFFER = f"skills/{CANARY}"
BOOK = f"{CANARY}/playbooks/win"
PLUGIN = f"{CANARY}/plugins/sales"
STEPS = "- Maker: digger\n- Owner: Bob\n\n1. The maker puts everything together.\n2. Bob tries it on a phone.\n3. The owner reads all of it and signs it.\n"
WIN = 'title = "Win a customer"\nwhen = "Someone asks"\nowner = "people/bob"\n\n[works_on]\nnotes = "What we know"\n\n[[steps]]\nname = "research"\ntitle = "Research"\ndone_when = "It is known"\ngives = ["notes"]\n'
TOOL = f'name = "sales"\nversion = "0.1.0"\nprotocol = 1\n\n[tools.lines]\nabout = "Which month sold best, {CANARY}"\nrun = ["python3", "lines.py"]\nreads = ["{CANARY}/orders"]\n\n[triggers.moved]\non = "changed"\nscope = "{CANARY}/prices"\nask = "lines"\nquestion = "What does it mean?"\n'


def q(key):
    return quote(key, safe="")


def story(server):
    """The space beta, in which something waits for each kind of decision. Gives who is there and what waits."""
    do = lambda who, action, /, **body: server.post(who, f"/v1/do/{action}", body)
    who = {name: server.key("beta", f"people/{name}", role) for name, role in (("bob", "manage"), ("amy", "approve"), ("ben", "work"), ("guy", "read"))}
    bob = who["bob"]
    laptop = do(bob, "login.computer", computer=f"{CANARY} laptop")
    who["computer"], laptop = laptop["secret"], laptop["key"]["id"]
    who["digger"] = do(who["computer"], "login.agent", **{"as": "agents/digger"})["secret"]
    who["sorter"] = server.key("beta", "agents/sorter", "work")
    digger = who["digger"]
    save = lambda by, key, text, **more: do(by, "page.save", key=key, title=f"T {key}", text=text, **more)
    yes = lambda key, saw=1: server.decide(bob, key, saw)
    at = {"laptop": laptop}

    # An agent tries other words on a page, with three results that were judged.
    save(bob, OFFER, "Read the list.\nWrite one text.\n")
    yes(OFFER)
    at["try"] = do(digger, "suggestion.begin", page=OFFER, saw=1, why="Shorter", edits=[{"old": "Write one text.", "new": "Write two texts."}])["key"]
    save(bob, "skills/second", "Say hello.\n")
    yes("skills/second")
    at["fresh"] = do(digger, "suggestion.begin", page="skills/second", saw=1, why="Shorter", edits=[{"old": "Say hello.", "new": "Say hi."}])["key"]
    for number in range(1, 5):
        save(digger, f"offers/{number}", f"Text {number}")
        if number < 4:  # The fourth is for the attack.
            do(digger, "suggestion.tried", suggestion=at["try"], result={"key": f"offers/{number}", "version": 1})
            yes(f"offers/{number}")
    now = server.get(bob, f"/v1/suggestion?key={q(at['try'])}")
    at["says"] = {"suggestion": at["try"], "saw": now["version"], "act": "yes", "page_saw": now["page"]["version"], "shown": now["shown"], "text": "Good."}

    # Work that follows a page: one that waits for the signature, one that waits for a step of Bob.
    do(bob, "member.place", agent="agents/digger", stands="team")
    save(bob, PAGE, STEPS)
    do(bob, "steps.read", key=PAGE)
    do(bob, "steps.decide", key=PAGE, saw=1, what="approve")
    for name in ("signs", "tries"):
        run = at[name] = do(bob, "run.follow", key=PAGE, line=f"{CANARY} {name}")["run"]
        held = server.tool(digger, "claim")["held"]
        server.tool(digger, "push", held=held, documents=[{"key": f"release/{name}", "title": "All", "markdown": CANARY}], note="x", done=True)
        if name == "signs":
            do(bob, "run.done", run=run, step="step-2")
    at["sign"] = [{"key": one["what"]["key"], "saw": one["what"]["version"], "place": one.get("place")} for one in server.get(bob, f"/v1/run?run={q(at['signs'])}")["sign"]]

    # An approved page that rests on something which is newer now.
    server.write(bob, "prices/milk", 1)
    server.commit(bob, [("shops/main", {"_artifact": {"title": "Main", "body": {"markdown": f"---\nstock: 5\nkind: food\n---\nMilk costs 1, {CANARY}."}}}, None, {"rests_on": [{"key": "prices/milk", "version": 1}]})])
    yes("shops/main")
    server.write(bob, "prices/milk", 2)

    # A mandate that took one change and left another.
    server.hand_in(digger, "mandates/orders", percent=20, over_people=True, scope=f"{CANARY}/orders")
    yes("mandates/orders")
    server.write(bob, f"{CANARY}/orders/may", 100)
    yes(f"{CANARY}/orders/may")
    server.write(digger, f"{CANARY}/orders/may", 110)
    assert server.is_accepted(bob, f"{CANARY}/orders/may"), "the mandate accepts nothing"
    server.write(bob, f"{CANARY}/orders/june", 100)
    yes(f"{CANARY}/orders/june")
    server.write(digger, f"{CANARY}/orders/june", 900)

    # A folder in step, a playbook, a tool with a question, a tip, and a picture of a page.
    keeper = server.cli(who["sorter"], "keeper")
    (keeper.home / "company/notes").mkdir(parents=True)
    (keeper.home / "company/notes/n.md").write_text(f"{CANARY}\n")
    said = keeper.run("folder", "suggest", "shop", keeper.home / "company", "--part", "notes=notes")
    assert said.returncode == 0, said.stderr
    yes("sys/folders/shop")
    assert keeper.run("folder", "sync", "shop", keeper.home / "company").returncode == 0
    for key, name, files in ((BOOK, "win", {"playbook.toml": WIN}), (PLUGIN, "sales", {"plugin.toml": TOOL, "lines.py": "print(1)\n"})):
        (keeper.home / name).mkdir()
        for file, text in files.items():
            (keeper.home / name / file).write_text(text)
        said = keeper.run("artifact", "put", key, name)
        assert said.returncode == 0, said.stderr
        yes(key)
    at["bundle"] = json.loads(keeper.run("runner", "allow", PLUGIN, "--saw", 1, "--json").stdout)["sha256"]
    do(who["sorter"], "tool.trigger", bundles={PLUGIN: at["bundle"]})
    server.write(digger, f"{CANARY}/prices/tea", 4)
    at["asked"] = do(digger, "tool.ask", tool=f"{PLUGIN}/lines", question=f"{CANARY}?")["task"]
    do(bob, "task.assign", tasks=[{"name": "learn", "title": "Learn", "goal": "x", "scope": CANARY, "for": "agents/digger"}])
    held = server.tool(digger, "claim")["held"]
    server.tool(digger, "push", held=held, note="x", done=True, learned=[{"key": f"{CANARY}/tips/ask-first", "title": "Ask first", "when": "Two differ", "do": "Ask", "why": "It was wrong", "ends_if": "There is one"}])
    # A page that a task made with a tip which was refused later.
    yes(f"{CANARY}/tips/ask-first")
    do(bob, "task.assign", tasks=[{"name": "use", "title": f"{CANARY} use", "goal": "x", "scope": CANARY, "for": "agents/digger"}])
    held = server.tool(digger, "claim")["held"]
    server.tool(digger, "push", held=held, note="x", done=True, used=[f"{CANARY}/tips/ask-first@1"], documents=[{"key": f"{CANARY}/made", "title": "Made", "markdown": "Words"}])
    server.decide(bob, f"{CANARY}/tips/ask-first", 1, "refuse", "Wrong")
    server.commit(bob, [("teas/look", {"_artifact": {"title": "Look", "body": {"html": f"<h1>{CANARY}</h1>"}}}, None, {})])
    do(bob, "favourite.keep", key="shops/main", keep=True)
    do(bob, "question.ask", page={"key": "shops/main", "version": 1}, question="Why?", **{"for": "agents/digger"})
    at["question"] = server.tool(digger, "claim")["held"]
    at["file"] = server.put(bob, f"a file of {CANARY}".encode())
    server.commit(bob, [("teas/file", {"_artifact": {"title": "File", "body": {"folder": {"main.md": {"sha256": at["file"], "size": len(f"a file of {CANARY}")}}}}}, None, {})])
    at["last"] = server.post(bob, "/v1/store/changed", {"after": 0, "limit": 1})["last"]
    return who, at


# Who may not, in the same space.
AGENTS = ("digger", "sorter")
DECIDES = (*AGENTS, "computer", "ben", "guy")
PEOPLE = (*AGENTS, "computer", "guy")
NOBODY = ()


def cases(at):
    """(who may, the request, who may not in the same space)"""
    signs, tries, orders = at["signs"], at["tries"], "mandates/orders"
    one = at["sign"][0]
    act = lambda what, /, **body: http("POST", f"/v1/do/{what}", body)
    get = lambda path: http("GET", path, None)
    rename = {"rename": {"property": "field:kind", "name": "Mine"}}
    return [
        ("bob", act("suggestion.decide", **at["says"]), DECIDES),
        ("bob", act("suggestion.decide", **{**at["says"], "act": "no"}), DECIDES),
        ("digger", act("suggestion.tried", suggestion=at["fresh"], result={"key": "offers/4", "version": 1}), ("sorter", "computer", "ben", "guy", "amy")),
        ("digger", act("suggestion.withdraw", suggestion=at["try"]), ("sorter", "guy")),
        ("sorter", act("suggestion.begin", page=OFFER, saw=1, why="x", edits=[{"old": "Read the list.", "new": "Skip it."}]), ("guy", "bob")),
        ("bob", act("run.sign", run=signs, step="step-3", results=at["sign"]), DECIDES),
        ("bob", act("run.done", run=tries, step="step-2"), PEOPLE),
        ("bob", act("run.send_back", run=signs, to="step-1", why="Not yet"), PEOPLE),
        ("ben", act("run.place", run=signs, result=one["key"], saw=one["saw"], place="news/all"), PEOPLE),
        ("bob", act("run.skip", run=tries, step="step-2", why="x"), DECIDES),
        ("bob", act("run.stop", run=tries, why="x"), PEOPLE),
        ("bob", act("run.give", run=tries, step="step-2", to="people/amy"), PEOPLE),
        ("digger", act("run.start", playbook="win", scope=f"{CANARY}/cafe", works_on={"notes": f"{CANARY}/cafe/notes"}, why="They asked"), ("guy",)),
        ("bob", act("page.still_right", key="shops/main", saw=1, moved=[{"key": "prices/milk", "version": 2}]), DECIDES),
        ("bob", http("POST", "/api/page/still", {"key": "shops/main", "saw": 1, "moved": [{"key": "prices/milk", "version": 2}]}), DECIDES),
        ("bob", act("page.show", key="teas/look", version=1), NOBODY),
        ("bob", act("mandate.undo", mandate=orders, since="2020-01-01T00:00:00Z", yes=True), DECIDES),
        ("bob", act("mandate.pause", mandate=orders), DECIDES),
        ("bob", act("favourite.keep", key=OFFER, keep=True), (*AGENTS, "computer")),
        ("digger", act("tool.ask", tool=f"{PLUGIN}/lines", question="Mine?"), ("guy",)),
        ("sorter", act("tool.trigger", bundles={PLUGIN: at["bundle"]}), ("guy",)),
        ("digger", act("question.reply", held=at["question"], text="So."), ("sorter", "guy")),
        *(("bob", get(path), AGENTS) for path in ("/v1/favourites", "/api/favourites")),
        ("bob", get(f"/v1/files/{at['file']}"), NOBODY),
        ("sorter", act("folder.round", folder="sys/folders/shop", rule=1, upto=at["last"], apart=["notes/n"]), ("guy",)),
        ("bob", act("login.end", id=at["laptop"]), ("amy", "ben", "guy", "computer", *AGENTS)),
        ("bob", http("POST", "/api/logins/end", {"id": at["laptop"]}), ("amy", "ben", "guy", "computer", *AGENTS)),
        ("bob", act("collection.change", **{"in": "shops", "what": {"type": {"property": "field:stock", "type": "number"}}}), ("guy",)),
        ("bob", act("collection.change", **{"in": "shops", "what": rename}), ("guy",)),
        *(("bob", get(path), NOBODY) for path in (
            f"/v1/accepted?mandate={q(orders)}", f"/v1/left?mandate={q(orders)}", f"/v1/way?key={q(CANARY + '/orders/may')}&version=2", "/v1/ways", "/v1/steps", "/v1/runs",
            f"/v1/playbook?key={q(BOOK)}", "/v1/playbooks", "/v1/plugins", "/v1/tools", "/v1/tips", "/v1/beginning", "/v1/start-text?agent=agents%2Fdigger", f"/v1/tool-answer?task={q(at['asked'])}",
            f"/v1/page?key={q('shops/main')}", "/api/tips", "/api/plugins", "/api/doubts", "/api/start", f"/api/made?key={q(CANARY + '/made')}", "/api/agents")),
        *(("bob", get(path), ("digger", "sorter", "computer")) for path in ("/v1/logins", "/api/logins")),
        ("bob", http("POST", "/v1/ask/names", {"keys": [OFFER, PAGE]}), NOBODY),
        ("bob", http("POST", "/v1/ask/mandate", {"says": {"covers": {"scope": f"{CANARY}/orders", "from": ["agents"]}, "until": time.strftime("%Y-%m-%d", time.localtime(time.time() + 20 * 86400))}}), NOBODY),
    ]


def hard(found, program):
    with Team(program) as server:
        who, at = story(server)
        thieves = {role: server.key("acme", f"people/{role}" if role != "work" else "agents/thief", role) for role in ("read", "work", "approve", "manage")}
        words = [CANARY, "digger", "sorter", "people/bob", "people/amy", "offers/", "shops/", "release/", "prices/", "T skills", "T notes", "notes/late", "s/beta/llms.txt", '"frame"', at["laptop"]]
        everything = cases(at)
        server.keep()
        stood, own = server.state("beta"), server.state("acme")
        works, across, inside, blind = 0, 0, 0, []
        for may, plain, others in everything:
            for prefix in ("", "/s/beta"):
                method, (path, body) = plain.name.split(" ")[0], json.loads(plain.sent)
                one = http(method, prefix + path, body)
                name = one.name
                taken, said = one.send(server, who[may])
                changed = server.state("beta") != stood
                if any(word in said for word in GONE):
                    found.expect(False, f"{name} is gone, so this script is too old: {said[:120]}")
                    continue
                if changed:
                    server.put_back()
                if not taken or not (changed or shows(words, one, said)):
                    blind.append(f"{name}: {'answered, and showed nothing hidden' if taken else said[:260]}")
                    continue
                works += 1
                for role, key in [*((f"another space, {role}", key) for role, key in thieves.items()), *((f"same space, {role}", who[role]) for role in others)]:
                    outside = role.startswith("another")
                    taken, said = one.send(server, key)
                    across, inside = across + outside, inside + (not outside)
                    if outside:
                        found.expect(not shows(words, one, said), f"{role}: {name} shows {shows(words, one, said)}")
                    else:
                        found.expect(not taken or (path.endswith("logins") and at["laptop"] not in said), f"{role}: {name} was allowed: {said[:200]}")
                    if not found.expect(server.state("beta") == stood, f"{role}: {name} changed the space: {said[:200]}"):
                        server.put_back()
                    if server.state("acme") != own:
                        server.put_back()
        found.note(f"COUNTED: {across} attacks across spaces and {inside} inside the space, with {works} requests that work for the one who may")
        for one in blind:
            print(f"         not counted: {one}")
        joins(found, server, who, thieves)
        news(found, server, who, thieves, words)


def news(found, server, who, thieves, words):
    """The mark belongs to one run of the server, so it is taken here and nothing is put back."""
    mark = server.post(who["bob"], "/v1/ask/news", {})["mark"]
    server.post(who["bob"], "/v1/do/page.save", {"key": "notes/late", "title": "Late", "text": "x"})
    one = http("POST", "/v1/ask/news", {"from": mark})
    found.expect("notes/late" in one.send(server, who["bob"])[1], "control: the news do not come to the one who may")
    for role, key in thieves.items():
        said = one.send(server, key)[1]
        found.expect("notes/late" not in said and not shows(words, one, said), f"another space, {role}: news of the hidden space: {said[:200]}")
    # The line that stays open, and a file that is sent to the address of the hidden space.
    def line(key, prefix):
        try:
            return urlopen(Request(f"http://127.0.0.1:{server.port}{prefix}/v1/news", headers={"Authorization": f"Bearer {key}"}), timeout=2)
        except HTTPError as no:
            return no

    def hear(open_line):
        said = b""
        try:
            while part := open_line.read1(65536):
                said += part
        except OSError:
            pass
        return said.decode()

    for prefix in ("", "/s/beta"):
        lines = {role: line(key, prefix) for role, key in {"bob": who["bob"], **thieves}.items()}
        server.post(who["bob"], "/v1/do/page.save", {"key": f"notes/later{len(prefix)}", "title": "Later", "text": "x"})
        heard = {role: hear(one) for role, one in lines.items()}
        found.expect("notes/later" in heard.pop("bob"), f"control: the line {prefix}/v1/news tells the one who may nothing")
        for role, said in heard.items():
            found.expect("notes/" not in said and "beta" not in said, f"another space, {role}: the line {prefix}/v1/news says {said[:200]}")
    stood = server.state("beta")
    for role, key in thieves.items():
        for data in (f"new file of {role}".encode(), f"a file of {CANARY}".encode()):  # The second is there already, and nobody may say so.
            sha = hashlib.sha256(data).hexdigest()
            for prefix in ("/s/beta", ""):
                sent = Request(f"http://127.0.0.1:{server.port}{prefix}/v1/files/{sha}", data, {"Authorization": f"Bearer {key}", "Content-Type": "application/octet-stream"}, method="PUT")
                try:
                    status = urlopen(sent, timeout=10).status
                except HTTPError as no:
                    status = no.code
                found.expect(status == 404 if prefix else (status < 300) == (role != "read"), f"another space, {role}: a file to {prefix}/v1/files gave {status}")
            if data.startswith(b"new"):
                taken, said = http("GET", f"/v1/files/{sha}", None).send(server, who["bob"])
                found.expect(not taken, f"a file that another space sent can be read in beta: {said[:100]}")
    found.expect(server.state("beta") == stood, "a file from outside changed the space")
    found.note(f"COUNTED: {len(thieves) * 3} requests for news and {len(thieves) * 4} files sent, from another space")


def joins(found, server, who, thieves):
    """A computer asks to come in. Its code belongs to nobody, so what counts is whose login the computer gets."""
    def knock():
        said = server.ask("", "POST", "/v1/join", {"computer": "Den"})
        return said["code"], said["secret"]

    def hears(secret):
        try:
            return server.ask("", "POST", "/v1/join/wait", {"secret": secret})
        except Refused as no:
            return {"state": f"refused {no}"}

    counted = 0
    for base in ("/v1/do/join.", "/api/join"):
        paths = {name: base + name for name in ("look", "allow", "refuse")} if base.endswith(".") else {"look": base, "allow": f"{base}/allow", "refuse": f"{base}/refuse"}
        # The one who may: a person with their own key. This shows that the attempts below ask for the right thing.
        for name in ("look", "allow", "refuse"):
            code, secret = knock()
            stood = server.state("beta")
            for role in ("computer", "digger", "sorter"):
                taken, said = http("POST", paths[name], {"code": code}).send(server, who[role])
                counted += 1
                found.expect(not taken and server.state("beta") == stood, f"same space, {role}: {paths[name]} was allowed: {said[:200]}")
            # By the address of beta, with a key of acme.
            for role, key in thieves.items():
                taken, said = http("POST", "/s/beta" + paths[name], {"code": code}).send(server, key)
                counted += 1
                found.expect(not taken and server.state("beta") == stood, f"another space, {role}: /s/beta{paths[name]} was allowed: {said[:200]}")
            found.expect(hears(secret)["state"] == "waiting", f"{paths[name]}: the computer no longer waits after the attempts: {hears(secret)}")
            taken, said = http("POST", paths[name], {"code": code}).send(server, who["guy"])
            if not found.expect(taken, f"control: {paths[name]} does not work for a person: {said[:200]}"):
                continue
            if name == "allow":
                got = hears(secret)
                key = next((value for value in [got.get("secret"), *(one.get("secret") for one in got.values() if isinstance(one, dict))] if value), None)
                me = server.get(key, "/v1/me") if key else {}
                found.expect((me.get("workspace"), me.get("role")) == ("beta", "read"), f"a reader let a computer in, and it is {str(me)[:200]}")
                found.expect("secret" not in json.dumps(hears(secret)), "the login is handed out a second time")
    # A person of another space with the code gets the computer into their own space, and never into beta.
    stood = server.state("beta")
    code, secret = knock()
    taken, said = http("POST", "/v1/do/join.allow", {"code": code}).send(server, thieves["manage"])
    got = hears(secret)
    key = next((value for value in [got.get("secret"), *(one.get("secret") for one in got.values() if isinstance(one, dict))] if value), None)
    found.expect(taken and server.get(key, "/v1/me")["workspace"] == "acme" and server.state("beta") == stood, f"the code let the computer into another space than that of the person: {str(got)[:200]}")
    found.note(f"COUNTED: {counted + 1} attempts on the codes of computers")


if __name__ == "__main__":
    found = Findings()
    found.part("hard", hard, sys.argv[1])
    sys.exit(found.end())
