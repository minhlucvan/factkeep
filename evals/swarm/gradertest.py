#!/usr/bin/env python3
"""Proves that the grader of part 3 sees the words of a document in whatever form an agent stored them, and still sees what is lost."""

import json
import sqlite3
import sys
import tempfile
from pathlib import Path

import check


def store(values):
    """A store that holds the key `log` with these values, one version after the other."""
    folder = Path(tempfile.mkdtemp(prefix="grader-"))
    db = sqlite3.connect(folder / "facts.db")
    db.execute("CREATE TABLE commits (id INTEGER, recorded_at INTEGER, author TEXT)")
    db.execute("CREATE TABLE versions (id INTEGER PRIMARY KEY, key TEXT, version INTEGER, commit_id INTEGER, fact TEXT)")
    for i, value in enumerate(values, 1):
        db.execute("INSERT INTO commits VALUES (?, ?, ?)", (i, i, json.dumps({"agent": "agents/counter"})))
        db.execute("INSERT INTO versions (key, version, commit_id, fact) VALUES ('log', ?, ?, ?)", (i, i, json.dumps({"value": value, "kind": "derived", "status": "proposed"})))
    db.commit()
    db.close()
    return check.Check(folder / "facts.db", folder)


def main():
    text = "north-1 5\nnorth-2 7"
    document = {"_artifact": {"title": "log", "body": {"markdown": text}}}
    cases = [("a document", document, text), ("a plain fact with the words under `markdown`, as in seed 907", {"markdown": text}, text), ("a plain fact that is the words", text, text),
             ("a fact with other things in it", {"lines": 2}, None), ("a number", 7, None), ("an empty document", {"_artifact": {"title": "log", "body": {"markdown": ""}}}, "")]
    wrong = 0
    for name, value, wanted in cases:
        got = store([document, value]).words("log", 2)
        wrong += got != wanted
        print(f"{'ok  ' if got == wanted else 'FAIL'}  {name}" + ("" if got == wanted else f": {got!r}, and not {wanted!r}"))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
