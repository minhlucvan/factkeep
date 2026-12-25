"""The only file that knows how to call the Factkeep command line. Fitted to the help text of commit 089c7e0."""

import json
import os
import subprocess

STORES = {"vault": "vault://./notes", "sqlite": "sqlite://./facts.db"}
UNKNOWN = ("unexpected argument", "unrecognized subcommand")
# For an existing vault whose notes say `source` where Factkeep says `evidence`.
VAULT_SETTINGS = '[fields]\nevidence = "source"\n'


class NotSupported(Exception):
    """The build does not know this command or option. That is neither a pass nor a failure."""


def call(binary, folder, *args, env=None, timeout=60, text=None):
    done = subprocess.run([binary, *map(str, args)], cwd=folder, capture_output=True, text=True, timeout=timeout,
                          input=text or "", env={**os.environ, **(env or {})})
    if done.returncode and any(word in done.stderr.lower() for word in UNKNOWN):
        raise NotSupported(f"{' '.join(map(str, args[:2]))}: {done.stderr.strip().splitlines()[0]}")
    return done


def must(binary, folder, *args, **more):
    done = call(binary, folder, *args, **more)
    if done.returncode:
        raise RuntimeError(f"factkeep {' '.join(map(str, args))[:200]} failed: {done.stderr.strip()[:400]}")
    return done.stdout


def git(folder, *args, day=None):
    """Git with an invented author. `day` dates the commit."""
    when = {"GIT_AUTHOR_DATE": f"{day}T12:00:00Z", "GIT_COMMITTER_DATE": f"{day}T12:00:00Z"} if day else {}
    subprocess.run(["git", *args], cwd=folder, check=True, capture_output=True, env={**os.environ, **when})


def start_git(folder):
    git(folder, "init", "-q", "-b", "main")
    git(folder, "config", "user.name", "Keeper")
    git(folder, "config", "user.email", "keeper@example.com")
    git(folder, "config", "commit.gpgsign", "false")


def init(binary, folder, store="vault"):
    if store == "vault" and not (folder / ".git").exists():
        start_git(folder)
    must(binary, folder, "init", "--store", STORES[store])


def write_args(value, kind="extracted", status="supported", text="", source="", quote="", public=None, rests=(), saw=None):
    args = ["--value", json.dumps(value), "--kind", kind, "--status", status]
    if kind != "derived":
        args += ["--source", source or "a test"]
    for option, given in (("--saw", saw), ("--text", text), ("--quote", quote), ("--public", public)):
        if given:
            args += [option, str(given)]
    for key in rests:
        args += ["--rests-on", key]
    return args


def _change(fact, version, saw=None):
    text = f"{fact.title}{', in ' + fact.unit if fact.unit else ''}." + (f" {fact.how}" if fact.how else "") + (f" {version.why}" if version.why else "")
    fields = {"value": version.value, "kind": "derived" if fact.rests else "extracted", "status": "supported", "text": text}
    if version.source:
        fields["evidence"] = [{"source": version.source, "quote": version.quote}]
    if version.published:
        fields["public_at"] = f"{version.published}T23:59:59Z"  # `apply` refuses a plain day in this build
    if fact.rests:
        fields["rests_on"] = [{"key": key} for key in fact.rests]
    return {"key": fact.key, **({"saw": saw} if saw else {}), "set": fields}


def seed(binary, folder, facts):
    """First versions in one batch, later versions in the next, so that what rests on the first becomes stale."""
    init(binary, folder)
    rounds = max((len(f.versions) for f in facts), default=0)
    for number in range(rounds):
        batch = [_change(f, f.versions[number], number) for f in facts if len(f.versions) > number]
        must(binary, folder, "apply", "-", text=json.dumps(batch))


def get(binary, folder, key, *options):
    """The fact as one flat dictionary, or None if there is none."""
    done = call(binary, folder, "get", key, "--json", *options)
    if done.returncode:
        return None
    found = json.loads(done.stdout)["facts"]
    return _flat(found[0]) if found else None


def _flat(record):
    return {**record["fact"], "key": record["key"], "version": record["version"], "recorded": record["recorded_at"]}


def history(binary, folder, key):
    return [_flat(v) for v in json.loads(must(binary, folder, "history", key, "--json"))["versions"]]


def read(binary, folder, keys):
    return {key: (get(binary, folder, key) or {}).get("value") for key in keys}
