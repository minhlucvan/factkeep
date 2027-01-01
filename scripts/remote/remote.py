#!/usr/bin/env python3
"""Entry point for the Factkeep remote-development tools.

The repository root is discovered from this script's location:
``Path(__file__).resolve().parents[2]``. Run it from any working directory:

    python3 scripts/remote/remote.py --help

Standard library only (Python 3.9+). Every mutating command is a read-only dry
run unless ``--apply`` is given. No shell is used for local commands.
"""

from __future__ import annotations

import sys
from pathlib import Path

# Keep bytecode caches out of the repository: a .pyc embeds its source file's
# absolute path, which the repository's private-path check must never find.
sys.dont_write_bytecode = True

sys.path.insert(0, str(Path(__file__).resolve().parent))

from factkeep_remote.cli import main  # noqa: E402


def repo_root() -> Path:
    """The repository root, discovered from this script's location."""
    return Path(__file__).resolve().parents[2]


if __name__ == "__main__":
    sys.exit(main(repo_root=repo_root()))
