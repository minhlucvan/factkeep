"""Layer cache for Factkeep tasks and builds.

The cache lives outside a checkout. The layers are:
- provenance: the git tree, dirty and untracked files, and tool versions;
- task results: an opt-in skip for a successful command with an unchanged key;
- shared cargo targets: compiled dependencies shared across worktrees of one
  toolchain.

The contract is scripts/cache/README.md.
"""

from __future__ import annotations

from typing import Optional

CACHE_SCHEMA = 1
CACHE_VERSION = "1"


class CacheError(Exception):
    """A cache command cannot run. The message says what to do next."""

    def __init__(self, message: str, hint: Optional[str] = None, code: int = 1) -> None:
        super().__init__(message)
        self.message = message
        self.hint = hint
        self.code = code
