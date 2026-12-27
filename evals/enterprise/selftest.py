#!/usr/bin/env python3
"""Shows that each check can fail: a fault is planted in what the server answers, and the check must turn red.

  selftest.py PATH
"""

import copy
import json
import sys
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True  # Such a file holds the path of this folder.

from bench import AT_ONCE, run
from checks import CHECKS


def on(part, change):
    """Changes the answers of the addresses that have this part."""
    def twist(path, status, said):
        if part in path and status < 300:
            said = copy.deepcopy(said)
            said = change(said) or said
        return status, said
    return lambda: twist


def after(calls, part, change):
    """The same, but only after so many such answers: for a check that compares before and after."""
    def make():
        seen = [0]
        def twist(path, status, said):
            if part in path and status < 300:
                seen[0] += 1
                if seen[0] > calls:
                    said = copy.deepcopy(said)
                    said = change(said) or said
            return status, said
        return twist
    return make


def allows(part, refusal):
    """What was refused with this status is allowed."""
    return lambda: lambda path, status, said: (200, {}) if part in path and status == refusal else (status, said)


def map_with_an_order():
    def twist(path, status, said):
        if path == "/mcp" and ("error" in said or said.get("result", {}).get("isError")):
            return 200, {"result": {"content": [{"text": json.dumps({"rules": ["ZORDER"]})}]}}
        if path == "tool:map":
            return status, {**said, "rules": ["ZORDER"]}
        return status, said
    return twist


def each_hit(change):
    return lambda said: [change(hit) for hit in said["found"]] and None


def drop_a_row(said):
    for group in said["groups"]:
        if group["rows"]:
            group["rows"].pop()
            return


def in_review(name, value):
    return lambda said: said["review"].update({name: value})


def of_pages(change):
    return lambda said: [change(one) for one in said["how_we_work"]["pages"]] and None


FAULTS = {
    "lists_by_properties": [("a page is missing", on("/v1/ask/rows", drop_a_row))],
    "a_property_is_renamed": [
        ("one more version", after(1, "/v1/store/history", lambda said: said["histories"][0].append(said["histories"][0][0]))),
        ("the yes is lost", on("/v1/page?", in_review("standing", "waiting"))),
        ("the old name", on("/v1/ask/rows", lambda said: said["collection"].update(properties=[]))),
    ],
    "links_follow_a_move": [("a link leads nowhere", on("/v1/page?", lambda said: said["text"].update(links={"handbook/leave": {"many": 0}})))],
    "hits_tell_the_truth": [
        ("an older version", on("/v1/find", each_hit(lambda hit: hit.update(version=1)))),
        ("someone else wrote it", on("/v1/find", each_hit(lambda hit: hit.update(by={"person": "people/bo"})))),
        ("a yes that nobody gave", on("/v1/find", each_hit(lambda hit: hit.update(checked={"no_yes": False})))),
        ("a hit is missing", on("/v1/find", lambda said: said["found"].pop() and None)),
    ],
    "hits_tell_the_state": [("open work is called a rule", on("/v1/find", each_hit(lambda hit: hit.update(state="rule"))))],
    "the_past_stays": [("the past has the words of now", on("/v1/store/get", lambda said: json.loads(json.dumps(said).replace("80", "95"))))],
    "a_yes_means_something": [
        ("an agent may approve", allows("page.decide", 403)),
        ("a change keeps the yes", on("/v1/page?", in_review("standing", "approved"))),
    ],
    "rules_reach_the_work": [
        ("no rule comes", on("tool:claim", of_pages(lambda one: one.update(markdown="")))),
        ("a draft comes", on("tool:claim", of_pages(lambda one: one.update(markdown=one["markdown"] + "RULETWO")))),
    ],
    "staleness_climbs": [("only the first step hears it", on("tool:check", lambda said: said.update(facts=said["facts"][:1])))],
    "a_space_is_a_wall": [
        ("a word leaks in the journal", on("/v1/journal", lambda said: said.update(more="Xylograph"))),
        ("a count leaks", on("/v1/find?words=xylograph", lambda said: said.update(total=1))),
        ("a tool leaks", on("tool:find", lambda said: said.update(more="The plan is"))),
    ],
    "an_ended_key_stops": [("the key still works", allows("/v1/me", 401))],
    "orders_are_data": [
        ("a proposal is called approved", on("tool:claim", of_pages(lambda one: one.update(approved=True)))),
        ("the order is in the goal", on("tool:claim", lambda said: said.update(goal="ZORDER"))),
        ("the map gives the order", map_with_an_order),
    ],
    "nothing_leaves": [("a line to another computer", None)],
    "copies_can_go": [("another order", after(4, "/v1/find", lambda said: said["found"].reverse()))],
    "a_backup_is_whole": [
        ("a version is lost", after(1, "/v1/store/history", lambda said: said["histories"][0].pop() and None)),
        ("the yes is lost", after(1, "/v1/page?", in_review("before", None))),
    ],
}


def speaks_away(one):
    """`lsof` is no answer of the server, so its fault is planted in a file that the check reads too."""
    area, name, asks, function = one
    def check(server):
        server.home.joinpath("fault").write_text("factkeep 1 me 9u IPv4 0 0t0 TCP 10.0.0.2:5000->192.0.2.1:443 (ESTABLISHED)\n")
        function(server)
    return area, name, asks, check


def main(program):
    checks = {one[1]: one for one in CHECKS}
    wrong = [f"{name} has no planted fault" for name in checks.keys() - FAULTS.keys()] + [f"there is no check {name}" for name in FAULTS.keys() - checks.keys()]
    work = [(name, fault, make) for name, faults in FAULTS.items() if name in checks for fault, make in faults]
    # An error of the check itself is no proof, so only what it says by `expect` counts.
    test = lambda one: (one, run(program, checks[one[0]], one[2]()) if one[2] else run(program, speaks_away(checks[one[0]])))
    with ThreadPoolExecutor(AT_ONCE) as pool:
        for (name, fault, _), (*_, said, why, _) in pool.map(test, work):
            is_red = said == "FAIL" and why.startswith("AssertionError")
            print(f"  {'ok ' if is_red else 'BAD'} {name}: {fault}: {why or said}"[:170])
            if not is_red:
                wrong.append(f"{name} does not see: {fault}")
    print("\n".join(wrong) or f"each of {len(work)} faults was seen")
    print("SELFTEST FAILED" if wrong else "SELFTEST OK")
    return 1 if wrong else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    sys.exit(main(sys.argv[1]))
