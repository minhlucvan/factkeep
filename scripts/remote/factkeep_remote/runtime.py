"""Runtime context passed to commands (injectable for tests)."""

from __future__ import annotations

import os
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Callable, Mapping, Optional

from .common import Runner, home_from_env, run_argv


@dataclass
class Runtime:
    env: Mapping[str, str]
    cwd: Path
    home: Path
    runner: Runner
    probe: Optional[Callable[[Any], bool]] = None
    out: Any = field(default_factory=lambda: sys.stdout)
    err: Any = field(default_factory=lambda: sys.stderr)

    @classmethod
    def build(
        cls,
        *,
        env: Optional[Mapping[str, str]] = None,
        cwd: Optional[Path] = None,
        runner: Optional[Runner] = None,
        probe: Optional[Callable[[Any], bool]] = None,
        out: Any = None,
        err: Any = None,
    ) -> "Runtime":
        actual_env = dict(os.environ if env is None else env)
        actual_cwd = Path(cwd) if cwd is not None else Path.cwd()
        return cls(
            env=actual_env,
            cwd=actual_cwd,
            home=home_from_env(actual_env),
            runner=runner or run_argv,
            probe=probe,
            out=out if out is not None else sys.stdout,
            err=err if err is not None else sys.stderr,
        )

    def display_path(self, path: Path) -> str:
        home = str(self.home)
        text = str(path)
        if text == home:
            return "~"
        if text.startswith(home + "/"):
            return "~" + text[len(home):]
        return text
