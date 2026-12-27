#!/usr/bin/env python3
"""What a company expects of its knowledge base, against a built factkeep. The rules and marks stand in RULES.md.

  bench.py PATH            run all
  bench.py PATH security   run what has this word in its area or name

ok = it held. FAIL = it did not. NOT BUILT = what it asks about is not there, which is no pass.
"""

import sys
import time
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True  # Such a file holds the path of this folder.

from checks import CHECKS, NotBuilt
from server import Server

# Each has a server of its own. More at once would only make them wait for the disk.
AT_ONCE = 4


def run(program, one, twist=None):
    area, name, asks, function = one
    begun = time.monotonic()
    try:
        with Server(program, twist) as server:
            function(server)
        said, why = "ok", ""
    except NotBuilt as no:
        said, why = "NOT BUILT", str(no)
    except Exception as no:  # Whatever goes wrong, the others go on, and this is no pass.
        said, why = "FAIL", f"{type(no).__name__}: {no}"
    return area, name, asks, said, why, time.monotonic() - begun


def main(program, word=""):
    chosen = [one for one in CHECKS if word in one[0] or word in one[1]]
    if not chosen:
        raise SystemExit(f"no check has `{word}` in its name")
    with ThreadPoolExecutor(AT_ONCE) as pool:
        results = list(pool.map(lambda one: run(program, one), chosen))
    count = lambda said: sum(one[3] == said for one in results)
    print(f"{count('ok')} ok, {count('FAIL')} FAIL, {count('NOT BUILT')} NOT BUILT")
    for area, name, asks, said, why, took in results:
        print(f"  {said:9} {area:12} {asks} ({name}, {took:.1f} s)" + (f"\n            {why}" if why else ""))
    print("Not here: accessibility is checked by the walks of `cargo xtask verify`, speed by `evals/speed`, finding by `evals/find`.")
    return 0 if count("ok") == len(results) else 1


if __name__ == "__main__":
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    sys.exit(main(*sys.argv[1:]))
