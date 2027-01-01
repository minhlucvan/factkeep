#!/usr/bin/env python3
"""Layer cache for Factkeep tasks and builds. Run with --help."""

from __future__ import annotations

import sys

sys.dont_write_bytecode = True

from factkeep_cache.cli import main


if __name__ == "__main__":
    raise SystemExit(main())
