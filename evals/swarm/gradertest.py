#!/usr/bin/env python3
"""Proves that the grader of part 3 sees the words of a document in whatever form an agent stored them, and still sees what is lost."""

import base64
import hashlib
import json
import sqlite3
import sys
import tempfile
from pathlib import Path

import check


TEXT = "north-1 5\nnorth-2 7"
FILE = hashlib.sha256(TEXT.encode()).hexdigest()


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
    (folder / FILE).write_text(TEXT)
    db.close()
    return check.Check(folder / "facts.db", folder)


def main():
    text = TEXT
    made = lambda body: {"_artifact": {"title": "log", "body": body}}
    file = lambda held: made({"file": {"name": "log", "media": "application/octet-stream", "bytes": held}})
    document = {"_artifact": {"title": "log", "body": {"markdown": text}}}
    cases = [("a document", document, text), ("a plain fact with the words under `markdown`, as in seed 907", {"markdown": text}, text), ("a plain fact that is the words", text, text),
             ("a fact with other things in it", {"lines": 2}, None), ("a number", 7, None), ("an empty document", {"_artifact": {"title": "log", "body": {"markdown": ""}}}, ""),
             ("a file beside the store, as in the trial with seed 1000", file({"outside": {"sha256": FILE, "size": len(text)}}), text), ("a small file in the fact", file({"base64": base64.b64encode(text.encode()).decode()}), text),
             ("a file that is not there", file({"outside": {"sha256": "0" * 64, "size": 5}}), None), ("a file that is no text", file({"base64": "/w=="}), None), ("a folder with main.md", made({"folder": {"main.md": {"sha256": FILE, "size": len(text)}}}), text),
             ("a folder without main.md", made({"folder": {"x.md": {"sha256": FILE, "size": len(text)}}}), None), ("a table", made({"table": {"columns": ["shop", "takings"], "rows": [["north-1", 5]]}}), "| shop | takings |\n| --- | --- |\n| north-1 | 5 |\n"), ("JSON that is words", made({"json": text}), text)]
    wrong = 0
    for name, value, wanted in cases:
        try:
            got = store([document, value]).words("log", 2)
        except Exception as error:
            got = f"the grader failed: {error!r}"
        wrong += got != wanted
        print(f"{'ok  ' if got == wanted else 'FAIL'}  {name}" + ("" if got == wanted else f": {got!r}, and not {wanted!r}"))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
