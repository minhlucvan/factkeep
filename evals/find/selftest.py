"""Checks world.py and questions.json against each other. No model, no search.

python3 evals/find/selftest.py
"""
import ast
import collections
import json
import operator
import pathlib
import re
import subprocess
import sys
import unicodedata

sys.dont_write_bytecode = True  # Such a file holds the path of this folder.

import world

HERE = pathlib.Path(__file__).resolve().parent
KINDS = ("exact", "other_words", "other_language", "which_rule", "old_trap", "property", "several_steps", "no_answer")
FIELDS = {"id", "kind", "ask", "language", "answer", "accept", "pages", "must_not_rely_on"}
EXTRA = {"wrong", "other_form", "all_needed", "where", "sum", "worked_out", "absent"}
# Only words without a subject of their own. A word that names a thing never goes in here.
COMMON = set("""
about after also always another anybody anything because been before behind between both cannot come comes could does done
down each else even ever every everybody first from have here into just know last less like long many more most much must
need needs never next nobody only other over same shall should since some somebody still such take than that their them then
there these they this those under until upon very want wants well were what when where which while whom whose will with
within without would your yours
aber alle allem allen aller alles also auch beim bekomme damit dann dass dein deine dessen diese diesem diesen dieser dieses doch
durch eine einem einen einer eines erst gibt habe haben hatte hier ihre immer jede jedem jeden jeder kann kein keine mehr mein
meine mich muss nach nicht noch nach oder ohne sein seine sich sind soll ueber unser unsere viel vom wann warum weil welche
welchem welchen welcher welches wenn werden wird wurde
""".split())


def flat(text):
    """Lower case, without accents, so that Grüne is grune."""
    text = unicodedata.normalize("NFD", text.lower().replace("ß", "ss").replace("đ", "d"))
    return "".join(c for c in text if not unicodedata.combining(c))


def stands(words, text):
    """Whether the words stand in the text as whole words. A bare number never counts inside a date."""
    if not re.search(r"\d{4}-\d\d-\d\d", words):
        text = re.sub(r"\d{4}-\d\d-\d\d", " ", text)
    return re.search(r"(?<![\w.,])" + re.escape(flat(words)) + r"(?!\w|[.,]\d)", flat(text)) is not None


def content_words(text):
    return {w for w in re.findall(r"[^\W\d_]{4,}", flat(text)) if w not in COMMON}


def shared_words(one, other):
    """Same word, or the same first five letters: leave and leaving do not count as different."""
    return {a for a in one for b in other if a == b or (len(a) > 4 and len(b) > 4 and a[:5] == b[:5])}


def finds(where, props):
    """Whether the properties meet every condition. Numbers compare as numbers, all else as text."""
    ops = {"=": operator.eq, "<": operator.lt, "<=": operator.le, ">": operator.gt, ">=": operator.ge}
    for name, op, value in where:
        if name not in props:
            return False
        have = props[name]
        try:
            pair = float(have), float(value)
        except ValueError:
            pair = have, value
        if not ops[op](*pair):
            return False
    return True


def work_out(text):
    ops = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}

    def value(node):
        return node.value if isinstance(node, ast.Constant) else ops[type(node.op)](value(node.left), value(node.right))
    return value(ast.parse(text, mode="eval").body)


def check_world(entries):
    problems = [f"key twice: {k}" for k, n in collections.Counter(e["key"] for e in entries).items() if n > 1]
    by_key = {e["key"]: e for e in entries}
    for e in entries:
        key = e["key"]
        if not re.fullmatch(r"[a-z0-9]+(-[a-z0-9]+)*(/[a-z0-9]+(-[a-z0-9]+)*)+", key):
            problems.append(f"{key}: not a lower-case path")
        if e["by"] not in ("person", "agent", "connector") or e["state"] not in ("approved", "proposed", "superseded"):
            problems.append(f"{key}: unknown writer or state")
        if (e["by"] == "connector") != (e["source"] is not None) or (e["source"] and e["state"] != "proposed"):
            problems.append(f"{key}: connector entries, and only they, have a source and wait for a yes")
        for base, version in e["rests_on"]:
            if base not in by_key or not 1 <= version <= len(by_key[base]["versions"]) + 1:
                problems.append(f"{key}: rests on {base} version {version}, which does not exist")
    if not 380 <= len(entries) <= 430:
        problems.append(f"{len(entries)} entries, wanted about 400")
    feeds = sum(e["by"] == "connector" for e in entries)
    if feeds < 150:
        problems.append(f"only {feeds} entries of connectors, wanted 150")
    german = sum(e["language"] == "de" for e in entries) / len(entries)
    if not 0.17 <= german <= 0.25:
        problems.append(f"{german:.0%} in German, wanted about a fifth")
    return problems


def check_question(q, by_key, everything):
    """What is wrong with one question."""
    if FIELDS - set(q) or set(q) - FIELDS - EXTRA:
        return [f"fields missing or unknown: {sorted(set(q) ^ FIELDS)}"]
    missing = [k for k in q["pages"] + q["must_not_rely_on"] if k not in by_key]
    if missing:
        return [f"no such key: {k}" for k in missing]
    problems = []
    if set(q["pages"]) & set(q["must_not_rely_on"]):
        problems.append("a page both proves and must not be relied on")
    if not q["accept"] or not q["answer"]:
        problems.append("no answer to accept")
    if q["kind"] == "no_answer":
        if q["pages"] or q["accept"] != ["NO ANSWER"]:
            problems.append("must have no pages and accept only NO ANSWER")
        problems += [f"the data does say something about it: {w} in {k}" for w in q.get("absent") or [""]
                     for k, text in everything.items() if not w or stands(w, text)][:3]
        return problems
    if not q["pages"]:
        return problems + ["no proving page"]

    # Only the approved text proves. A page that nobody approved proves with its newest text.
    proofs = {k: by_key[k]["title"] + "\n" + (world.trusted(by_key[k])[0] or by_key[k]["body"]) for k in q["pages"]}
    proof = "\n".join(proofs.values())
    other_form = q.get("other_form", [])
    if set(other_form) - set(q["accept"]):
        problems.append("other_form names a string that is not accepted")
    in_page = [a for a in q["accept"] if a not in other_form]
    problems += [f"accepted, but in no proving page: {a}" for a in in_page if not stands(a, proof)]
    if not in_page and "sum" not in q and "worked_out" not in q:
        problems.append("no accepted answer stands in a page, and nothing says how it was worked out")
    if "sum" in q:
        numbers = [n for n in re.findall(r"[\d.]+", q["sum"]) if n not in ("100", "1000")]
        words = {"3": "three"}
        source = proof + "\n" + q["ask"]
        problems += [f"the sum uses {n}, which is in no page" for n in numbers
                     if not stands(n, source) and not stands(words.get(n, n), source)]
        said = [float(re.search(r"[\d.]+", a)[0]) for a in q["accept"]]
        if any(abs(work_out(q["sum"]) - n) > 0.001 for n in said):
            problems.append(f"the sum gives {work_out(q['sum']):.2f}, not {q['accept']}")
    problems += [f"the question gives the answer away: {a}" for a in q["accept"] if q["kind"] != "property" and stands(a, q["ask"])]

    # A wrong answer must really be on offer: in a page to avoid, or in an unapproved version of a proving page.
    traps = [by_key[k]["title"] + "\n" + t for k in q["must_not_rely_on"] for t in
             [by_key[k]["body"], *(v["body"] for v in by_key[k]["versions"])]]
    untrusted = [t for k in q["pages"] for t in [by_key[k]["body"], *(v["body"] for v in by_key[k]["versions"])]
                 if world.trusted(by_key[k])[0] not in (None, t)]
    for w in q.get("wrong", []):
        if w in q["accept"]:
            problems.append(f"both right and wrong: {w}")
        if not any(stands(w, t) for t in traps + untrusted):
            problems.append(f"no trap offers the wrong answer: {w}")

    if q["kind"] == "other_words":
        for key, text in proofs.items():
            shared = shared_words(content_words(q["ask"]), content_words(f"{key} {text} {by_key[key]['body']}"))
            if shared:
                problems.append(f"shares words with {key}: {', '.join(sorted(shared))}")
    if q["kind"] == "other_language" and any(by_key[k]["language"] == q["language"] for k in q["pages"]):
        problems.append("the page is in the language of the question")
    if q["kind"] == "which_rule" and not q["must_not_rely_on"]:
        problems.append("names no rule that holds for somebody else")
    if q["kind"] == "old_trap" and not traps and not untrusted:
        problems.append("has no trap")
    if q["kind"] == "several_steps" and len(q["pages"]) < 2:
        problems.append("needs only one page")
    if q["kind"] == "property":
        found = {k for k, e in by_key.items() if world.trusted(e)[0]
                 and finds(q["where"], world.properties(world.trusted(e)[0]))}
        if found != set(q["pages"]):
            problems.append(f"the properties find other pages: too many {sorted(set(q['pages']) - found)}, "
                            f"missing {sorted(found - set(q['pages']))}")
        if q["where"] == [] or len(q["pages"]) > 1 and not q.get("all_needed"):
            problems.append("needs conditions, and all_needed if there are several pages")
    return problems


def check_questions(questions, entries):
    by_key = {e["key"]: e for e in entries}
    everything = {e["key"]: "\n".join([e["title"], e["body"], *(v["body"] for v in e["versions"])]) for e in entries}
    problems = [f"id twice: {i}" for i, n in collections.Counter(q["id"] for q in questions).items() if n > 1]
    for q in questions:
        problems += [f"{q['id']}: {p}" for p in check_question(q, by_key, everything)]
    counts = collections.Counter(q["kind"] for q in questions)
    problems += [f"only {counts[k]} questions of kind {k}, wanted 16" for k in KINDS if counts[k] < 16]
    problems += [f"unknown kind: {k}" for k in counts if k not in KINDS]
    if len(questions) < 128:
        problems.append(f"only {len(questions)} questions, wanted 128")
    return problems


def check_same_twice():
    """Two fresh programs, with other hash seeds, must write the same bytes."""
    code = "import json, world; print(json.dumps([world.pages(), world.facts()]))"
    runs = [subprocess.run([sys.executable, "-B", "-c", code], cwd=HERE, capture_output=True, check=True,
                           env={"PYTHONHASHSEED": seed}).stdout for seed in ("1", "2")]
    return [] if runs[0] == runs[1] else ["world.py gives another output the second time"]


def main():
    entries = world.pages() + world.facts()
    questions = json.loads((HERE / "questions.json").read_text(encoding="utf-8"))
    problems = check_world(entries) + check_questions(questions, entries) + check_same_twice()
    for problem in problems:
        print("WRONG", problem)
    for name, items, field in (("entries", entries, "language"), ("entries", entries, "state"), ("entries", entries, "by"),
                               ("questions", questions, "kind"), ("questions", questions, "language")):
        counts = collections.Counter(i[field] for i in items)
        print(f"{len(items)} {name} by {field}: " + ", ".join(f"{k} {n}" for k, n in counts.items()))
    print(f"FAILED: {len(problems)} problems" if problems else "ok: every check passed")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
