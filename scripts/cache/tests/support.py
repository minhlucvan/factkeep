"""Test support: a fresh git repository and a cache directory outside it."""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import List, Optional, Sequence

sys.dont_write_bytecode = True

TESTS_DIR = Path(__file__).resolve().parent
CACHE_DIR = TESTS_DIR.parent
REPO_ROOT = CACHE_DIR.parents[1]
CACHE_PY = CACHE_DIR / "cache.py"


class RepoCase(unittest.TestCase):
    def setUp(self) -> None:
        self._temp = tempfile.TemporaryDirectory(prefix="fk-cache-test-")
        self.base = Path(self._temp.name)
        self.repo = self.base / "repo"
        self.cache = self.base / "cache"
        self.counter = self.base / "counter.txt"
        self.repo.mkdir()
        self.env = self.base_env()
        self.git("init", "-q")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        (self.repo / ".gitignore").write_text("ignored/" + chr(10), encoding="utf-8")
        (self.repo / "README.md").write_text("first" + chr(10), encoding="utf-8")
        self.git("add", ".gitignore", "README.md")
        self.git("commit", "-q", "-m", "first")

    def tearDown(self) -> None:
        self._temp.cleanup()

    def git(self, *args: str) -> None:
        answer = subprocess.run(["git", "-C", str(self.repo), *args], capture_output=True, text=True, env=self.env)
        if answer.returncode != 0:
            raise AssertionError("git " + " ".join(args) + " failed: " + answer.stderr)

    def base_env(self, **changes: Optional[str]) -> dict:
        env = dict(os.environ)
        for name in list(env):
            if name.startswith("FACTKEEP_CACHE_") or name in (
                "CARGO_TARGET_DIR",
                "CARGO_BUILD_JOBS",
                "FACTKEEP_CACHE_DIR",
                "FACTKEEP_CACHE_DISABLE",
                "FACTKEEP_CACHE_SHARED_TARGET",
            ):
                env.pop(name, None)
        env["FACTKEEP_CACHE_DIR"] = str(self.cache)
        env["PYTHONDONTWRITEBYTECODE"] = "1"
        env["GIT_CONFIG_GLOBAL"] = os.devnull
        env["GIT_CONFIG_NOSYSTEM"] = "1"
        for name, value in changes.items():
            if value is None:
                env.pop(name, None)
            else:
                env[name] = value
        return env

    def cache_cmd(self, args: Sequence[str], env: Optional[dict] = None, cwd: Optional[Path] = None) -> subprocess.CompletedProcess:
        answer = subprocess.run(
            [sys.executable, "-B", str(CACHE_PY), *args],
            cwd=str(cwd or self.repo),
            env=env or self.env,
            capture_output=True,
            text=True,
            timeout=90,
        )
        return answer

    def counter_command(self) -> List[str]:
        code = (
            "import pathlib, sys; "
            "p = pathlib.Path(sys.argv[1]); "
            "n = int(p.read_text()) if p.exists() else 0; "
            "p.write_text(str(n + 1)); "
            "print('work')"
        )
        return [sys.executable, "-c", code, str(self.counter)]

    def count(self) -> int:
        return int(self.counter.read_text()) if self.counter.exists() else 0

    def task_key(self, *extra: str) -> str:
        answer = self.cache_cmd(["key", *extra, "--", "true"])
        self.assertEqual(answer.returncode, 0, answer.stderr)
        for line in answer.stdout.splitlines():
            if line.startswith("task: "):
                return line[len("task: "):]
        self.fail("no task key in: " + answer.stdout)
