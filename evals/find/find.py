#!/usr/bin/env python3
"""Does a search bring up the page that proves the answer? Needs a built factkeep, and no model.

  find.py PATH             measure `find` of this build, and files with grep beside it
  find.py PATH --out FILE  the same, and keep every answer

It shows only what a search offers. Whether an agent then answers right needs real agents, and is not measured here.

An agent does not send its question as it is, so both are measured: the whole question, and its words. For its words, a
fixed way stands in for the agent, the same for every build: all words that count at once, then each pair, then each
alone, until five pages are there, with at most TRIES searches. Nothing here is tuned to a build.
"""

import itertools
import json
import re
import sys
import time
import unicodedata
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote

sys.dont_write_bytecode = True  # Such a file holds the path of this folder.

HERE = Path(__file__).parent
sys.path += [str(HERE), str(HERE.parent / "enterprise")]

import world  # noqa: E402
from server import Refused, Server, page  # noqa: E402

FIRST = 5
TRIES = 12
AT_ONCE = 4
# Words that carry no question, in the three languages of the data.
COMMON = set("a about after all am an and any are as at be before but by can could did do does each find for from get had has have how i if in into is it its many me much must my need no not of on or our out shall should so some than that the their them there these they this those to today up us was we were what when where which who whom why will with would you your der die das ein eine einen einem einer und oder ist sind war wie was wer wo wann warum welche welcher welches ich wir du sie es mein meine unser im in am an auf aus bei für mit nach von vor zu zum zur den dem des nicht kein keine darf muss kann soll viel viele hat haben habe wird werden có là và của cho khi nào bao nhiêu ai gì ở được không phải tôi em anh chị thì một các những này đó với từ mấy cần làm".split())


def words(text):
    seen = dict.fromkeys(re.findall(r"[^\W_]+(?:[.,-][^\W_]+)*", text.lower()))
    return [word for word in seen if word not in COMMON and (len(word) > 1 or word.isdigit())]


def plain(text):
    text = unicodedata.normalize("NFD", text.lower()).replace("đ", "d")
    return "".join(letter for letter in text if not unicodedata.combining(letter))


def tries(ask):
    all_of_them = words(ask)
    several = [all_of_them] if len(all_of_them) > 2 else []
    pairs = [list(two) for two in itertools.combinations(sorted(all_of_them, key=len, reverse=True)[:4], 2)]
    alone = [[word] for word in sorted(all_of_them, key=len, reverse=True)]
    return (several + pairs + alone)[:TRIES]


def fill(server, entries):
    """Writes every version in order, and says yes to those that were approved, each before the next one."""
    for turn in range(max(len(one["versions"]) for one in entries) + 1):
        writes, yes = [], []
        for one in entries:
            all_of_them = one["versions"] + [{"body": one["body"], "state": one["state"]}]
            if turn >= len(all_of_them):
                continue
            is_newest = turn == len(all_of_them) - 1
            version, more = all_of_them[turn], {"kind": "extracted" if one["source"] else "asserted"}
            if is_newest:
                more["rests_on"] = [{"key": key, "version": number} for key, number in one["rests_on"]]
            if version["state"] == "superseded" and is_newest:
                more["status"] = "superseded"
            if one["source"]:
                more["evidence"] = [{"source": f"{one['source']['name']}:{one['source']['item']}"}]
                if one["source"].get("public"):
                    more["public_at"] = world_day(one["source"]["public"])
            writer = server.ana if one["by"] == "person" else server.connector if one["by"] == "connector" else server.agent
            writes.append((writer, (one["key"], page(one["title"], version["body"]), turn or None, more)))
            # An older version that was replaced had been approved once.
            if version["state"] == "approved" or (version["state"] == "superseded" and not is_newest):
                yes.append((one["key"], turn + 1))
        for who in dict.fromkeys(writer for writer, _ in writes):
            own = [write for writer, write in writes if writer == who]
            for at in range(0, len(own), 50):
                server.commit(who, own[at:at + 50])
        with ThreadPoolExecutor(AT_ONCE) as pool:
            list(pool.map(lambda one: server.decide(server.ana, *one), yes))


def world_day(day):
    return day if "T" in day else f"{day}T00:00:00Z"


def ended(entry):
    until = re.search(r"^(?:until|ends): (\d{4}-\d\d-\d\d)$", entry["body"], re.M)
    return bool(until and until[1] < str(world.TODAY))


def by_server(server, ask):
    """The hits of the first five pages, and how many searches it took. Also what the answers weigh."""
    hits, size, count = {}, 0, 0
    for tried in ask:
        got = server.get(server.agent, f"/v1/find?limit={FIRST * 2}&words={quote(' '.join(tried) if isinstance(tried, list) else tried)}")
        count, size = count + 1, size + len(json.dumps(got))
        for hit in got.get("approved_found", []) + got["found"]:
            hits.setdefault(hit["key"], hit)
        if len(hits) >= FIRST:
            break
    return list(hits.values())[:FIRST], count, size


def by_grep(texts, ask):
    """Files with the most words of the question first, as someone does who greps for each word."""
    asked = [plain(word) for word in words(ask)]
    score = {key: sum(word in text for word in asked) for key, text in texts.items()}
    best = sorted((key for key in score if score[key]), key=lambda key: (-score[key], key))[:FIRST]
    return [{"key": key} for key in best]


def judge(question, hits, entries):
    keys = [hit["key"] for hit in hits]
    right = [key for key in question["pages"] if key in keys]
    # What the hit itself says against it. A hit that only leaves something out warns nobody.
    warns = lambda hit: hit.get("state") in ("open", "ended") or hit.get("reasons") or (hit.get("checked") or {}).get("look") or ("opens" in hit and not hit.get("checked"))
    bad = [hit["key"] for hit in hits if hit["key"] in question["must_not_rely_on"] and (entries[hit["key"]]["state"] != "approved" or ended(entries[hit["key"]]))]
    silent = [hit["key"] for hit in hits if hit["key"] in bad and not warns(hit)]
    trusted = [hit["key"] for hit in hits if (hit.get("checked") and not hit["checked"]["no_yes"]) or hit.get("state") in ("approved", "rule")]
    return {"id": question["id"], "kind": question["kind"], "hits": keys, "any": bool(right), "all": len(right) == len(question["pages"]), "bad": bad, "silent": silent, "trusted": trusted}


def measure(program):
    entries = world.pages() + world.facts()
    by_key = {one["key"]: one for one in entries}
    questions = json.loads((HERE / "questions.json").read_text())
    texts = {one["key"]: plain(f"{one['key']} {one['title']} {one['body']}") for one in entries}
    results, spent = defaultdict(list), defaultdict(lambda: [0, 0])
    with Server(program) as server:
        server.connector = server.key("acme", "agents/feeds", "work")
        begun = time.monotonic()
        fill(server, entries)
        print(f"{len(entries)} entries stored in {time.monotonic() - begun:.1f} s")
        ways = {"grep": None, "find, whole question": lambda ask: [ask], "find, its words": tries}
        for way, how in ways.items():
            for question in questions:
                hits, count, size = (by_grep(texts, question["ask"]), 1, 0) if how is None else by_server(server, how(question["ask"]))
                results[way].append(judge(question, hits, by_key))
                spent[way][0] += count
                spent[way][1] += size
    return results, spent, len(questions)


def show(results, spent, many):
    kinds = list(Counter(one["kind"] for one in next(iter(results.values()))))
    print(f"\nA page that proves the answer is among the first {FIRST}, in percent (all of them, if several are needed)")
    print(f"  {'':22}" + "".join(f"{kind:>15}" for kind in kinds if kind != "no_answer"))
    for way, all_of_them in results.items():
        cells = []
        for kind in kinds:
            if kind != "no_answer":
                own = [one for one in all_of_them if one["kind"] == kind]
                cells.append(f"{100 * sum(one['any'] for one in own) / len(own):.0f} ({100 * sum(one['all'] for one in own) / len(own):.0f})")
        print(f"  {way:22}" + "".join(f"{cell:>15}" for cell in cells))
    for way, all_of_them in results.items():
        none = [one for one in all_of_them if one["kind"] == "no_answer"]
        clean = sum(not one["trusted"] for one in none)
        said = "files say nothing of a yes" if way == "grep" else f"no_answer without anything approved: {clean} of {len(none)}"
        print(f"  {way}: traps among the hits {sum(len(one['bad']) for one in all_of_them)}, of them without a warning {sum(len(one['silent']) for one in all_of_them)}; {said}; {spent[way][0] / many:.1f} searches and {spent[way][1] / many / 1000:.1f} kB a question")


def main(program, *more):
    results, spent, many = measure(program)
    show(results, spent, many)
    if more and more[0] == "--out":
        Path(more[1]).write_text(json.dumps(results, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    if len(sys.argv) not in (2, 4):
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
