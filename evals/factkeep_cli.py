"""The only file that knows how to call the Factkeep command line.

ASSUMED, written before the command line existed: the names come from the lead's list, the options are guesses.
When the real build differs, change this file and nothing else.
"""

import json
import os
import subprocess

UNKNOWN = ("unexpected argument", "unrecognized subcommand", "unknown command", "unknown option", "invalid choice")


class NotSupported(Exception):
    """The build does not know this command or option. That is neither a pass nor a failure."""


def call(binary, folder, *args, env=None, timeout=60):
    done = subprocess.run([binary, *map(str, args)], cwd=folder, capture_output=True, text=True, timeout=timeout,
                          env={**os.environ, **(env or {})})
    if done.returncode and any(word in done.stderr.lower() for word in UNKNOWN):
        raise NotSupported(f"{' '.join(map(str, args[:2]))}: {done.stderr.strip().splitlines()[0]}")
    return done


def must(binary, folder, *args, **more):
    done = call(binary, folder, *args, **more)
    if done.returncode:
        raise RuntimeError(f"factkeep {' '.join(map(str, args))} failed: {done.stderr.strip()[:400]}")
    return done.stdout


def init(binary, folder):
    must(binary, folder, "init")


def write_args(value, kind="quoted", text="", source="", quote="", public=None, rests=()):
    args = [str(value), "--kind", kind, "--status", "supported"]
    for option, given in (("--text", text), ("--source", source), ("--quote", quote), ("--public", public)):
        if given:
            args += [option, given]
    for key in rests:
        args += ["--rests-on", key]
    return args


def _write(binary, folder, command, fact, version):
    kind = "derived" if fact.rests else "quoted"
    text = f"{fact.title}{', in ' + fact.unit if fact.unit else ''}." + (f" {fact.how}" if fact.how else "")
    more = write_args(version.value, kind, text, version.source, version.quote, version.published, fact.rests)
    must(binary, folder, command, fact.key, *more)


def seed(binary, folder, facts):
    """First versions first, so that a later version makes stale what rests on the first."""
    init(binary, folder)
    for fact in facts:
        if not fact.rests:
            _write(binary, folder, "add", fact, fact.versions[0])
    waiting, done = [f for f in facts if f.rests], {f.key for f in facts if not f.rests}
    while waiting:
        ready = [f for f in waiting if set(f.rests) <= done]
        for fact in ready:
            _write(binary, folder, "add", fact, fact.versions[0])
        done |= {f.key for f in ready}
        waiting = [f for f in waiting if f not in ready]
    for fact in facts:
        for version in fact.versions[1:]:
            _write(binary, folder, "set", fact, version)


def get(binary, folder, key, *options):
    """The fact as a dictionary, or None if there is none."""
    done = call(binary, folder, "get", key, "--json", *options)
    if done.returncode:
        return None
    found = json.loads(done.stdout or "null")
    return found[0] if isinstance(found, list) and found else found or None


def read(binary, folder, keys):
    return {key: (get(binary, folder, key) or {}).get("value") for key in keys}
