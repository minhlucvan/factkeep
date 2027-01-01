"""Behaviour of the task and build cache layers."""

from __future__ import annotations

import os
import subprocess
import sys
import time
import unittest
from pathlib import Path

from support import CACHE_PY, RepoCase


class KeyTests(RepoCase):
    def test_a_key_changes_with_the_working_tree_and_toolchain(self) -> None:
        first = self.task_key()
        self.assertEqual(first, self.task_key(), "the same tree and command give the same key")
        (self.repo / "README.md").write_text("second" + chr(10), encoding="utf-8")
        changed = self.task_key()
        self.assertNotEqual(first, changed, "a tracked change gives another key")
        (self.repo / "new.txt").write_text("untracked", encoding="utf-8")
        self.assertNotEqual(changed, self.task_key(), "an untracked file gives another key")

    def test_an_ignored_file_does_not_change_a_key(self) -> None:
        first = self.task_key()
        (self.repo / "ignored").mkdir()
        (self.repo / "ignored" / "build").write_text("cache", encoding="utf-8")
        self.assertEqual(first, self.task_key(), "an ignored build file is outside provenance")

    def test_the_command_and_repo_root_change_the_key(self) -> None:
        first = self.task_key()
        answer = self.cache_cmd(["key", "--", sys.executable, "-c", "print('another')"])
        self.assertEqual(answer.returncode, 0, answer.stderr)
        other = [line for line in answer.stdout.splitlines() if line.startswith("task: ")][0][6:]
        self.assertNotEqual(first, other, "another command gives another key")

    def test_a_secret_environment_value_is_not_in_the_key_or_the_cache(self) -> None:
        env = self.base_env(MY_SECRET_VALUE="alpha-one")
        first = self.cache_cmd(["key", "--", sys.executable, "-c", "print('x')"], env=env)
        self.assertEqual(first.returncode, 0, first.stderr)
        self.assertNotIn("alpha-one", first.stdout)
        second_env = self.base_env(MY_SECRET_VALUE="beta-two")
        second = self.cache_cmd(["key", "--", sys.executable, "-c", "print('x')"], env=second_env)
        self.assertEqual(first.stdout, second.stdout, "a value outside the build environment is not hashed")

        command = self.counter_command()
        run = self.cache_cmd(["run", "--task-cache", "--", *command], env=env)
        self.assertEqual(run.returncode, 0, run.stderr)
        for path in self.cache.rglob("*"):
            if path.is_file():
                self.assertNotIn("alpha-one", path.read_text(encoding="utf-8", errors="replace"), str(path))

    def test_another_cache_dir_does_not_change_the_key(self) -> None:
        first = self.task_key()
        other = self.base_env(FACTKEEP_CACHE_DIR=str(self.base / "other-cache"))
        answer = self.cache_cmd(["key", "--", "true"], env=other)
        self.assertEqual(answer.returncode, 0, answer.stderr)
        second = [line for line in answer.stdout.splitlines() if line.startswith("task: ")][0][6:]
        self.assertEqual(first, second)


class TaskCacheTests(RepoCase):
    def test_a_successful_task_runs_once_and_replays_its_output(self) -> None:
        command = self.counter_command()
        first = self.cache_cmd(["run", "--task-cache", "--", *command])
        self.assertEqual(first.returncode, 0, first.stderr)
        self.assertIn("work", first.stdout)
        self.assertEqual(self.count(), 1)
        second = self.cache_cmd(["run", "--task-cache", "--", *command])
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertIn("cache: hit", second.stderr)
        self.assertIn("work", second.stdout, "the cached log is replayed")
        self.assertEqual(self.count(), 1, "the cached task did not run again")

    def test_a_failure_is_not_cached(self) -> None:
        code = (
            "import pathlib, sys; "
            "p = pathlib.Path(sys.argv[1]); "
            "n = int(p.read_text()) if p.exists() else 0; "
            "p.write_text(str(n + 1)); "
            "raise SystemExit(3)"
        )
        command = [sys.executable, "-c", code, str(self.counter)]
        for _ in range(2):
            answer = self.cache_cmd(["run", "--task-cache", "--", *command])
            self.assertEqual(answer.returncode, 3)
            self.assertNotIn("cache: hit", answer.stderr)
        self.assertEqual(self.count(), 2, "a failed task runs again")

    def test_force_runs_the_task_again_and_stores_the_new_result(self) -> None:
        command = self.counter_command()
        self.cache_cmd(["run", "--task-cache", "--", *command])
        self.cache_cmd(["run", "--task-cache", "--", *command])
        forced = self.cache_cmd(["run", "--task-cache", "--force", "--", *command])
        self.assertEqual(forced.returncode, 0, forced.stderr)
        self.assertEqual(self.count(), 2)
        hit = self.cache_cmd(["run", "--task-cache", "--", *command])
        self.assertIn("cache: hit", hit.stderr)
        self.assertEqual(self.count(), 2)

    def test_a_source_change_invalidates_the_task(self) -> None:
        command = self.counter_command()
        self.cache_cmd(["run", "--task-cache", "--", *command])
        (self.repo / "README.md").write_text("changed" + chr(10), encoding="utf-8")
        second = self.cache_cmd(["run", "--task-cache", "--", *command])
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertNotIn("cache: hit", second.stderr)
        self.assertEqual(self.count(), 2)

    def test_a_task_without_the_flag_always_runs(self) -> None:
        command = self.counter_command()
        self.cache_cmd(["run", "--", *command])
        self.cache_cmd(["run", "--", *command])
        self.assertEqual(self.count(), 2)

    def test_disable_bypasses_the_layers(self) -> None:
        command = self.counter_command()
        env = self.base_env(FACTKEEP_CACHE_DISABLE="1")
        for _ in range(2):
            answer = self.cache_cmd(["run", "--task-cache", "--", *command], env=env)
            self.assertEqual(answer.returncode, 0, answer.stderr)
            self.assertNotIn("cache: hit", answer.stderr)
        self.assertEqual(self.count(), 2)


class TargetLayerTests(RepoCase):
    def _env_command(self) -> list:
        code = (
            "import os; "
            "print(os.environ.get('CARGO_TARGET_DIR', '')); "
            "print(os.environ.get('CARGO_BUILD_JOBS', ''))"
        )
        return [sys.executable, "-c", code]

    def test_shared_target_is_set_for_cargo_and_can_be_forced(self) -> None:
        command = self._env_command()
        answer = self.cache_cmd(["run", "--shared-target", "--jobs", "2", "--", *command])
        self.assertEqual(answer.returncode, 0, answer.stderr)
        lines = answer.stdout.splitlines()
        self.assertEqual(len(lines), 2, answer.stdout)
        self.assertTrue(lines[0].startswith(str(self.cache.resolve() / "cargo-target")), lines[0])
        self.assertTrue(Path(lines[0]).is_dir())
        self.assertEqual(lines[1], "2")
        self.assertIn("cache: shared cargo target", answer.stderr)
        again = self.cache_cmd(["run", "--shared-target", "--", *command])
        self.assertEqual(again.stdout.splitlines()[0], lines[0], "one toolchain shares one target")

    def test_no_shared_target_leaves_the_target_alone(self) -> None:
        command = self._env_command()
        answer = self.cache_cmd(["run", "--no-shared-target", "--", *command])
        self.assertEqual(answer.returncode, 0, answer.stderr)
        self.assertEqual(answer.stdout.splitlines()[0], "")

    def test_an_explicit_target_dir_is_respected_unless_forced(self) -> None:
        command = self._env_command()
        mine = self.base / "mine-target"
        env = self.base_env(CARGO_TARGET_DIR=str(mine))
        answer = self.cache_cmd(["run", "--", *command], env=env)
        self.assertEqual(answer.returncode, 0, answer.stderr)
        self.assertEqual(answer.stdout.splitlines()[0], str(mine))
        forced = self.cache_cmd(["run", "--shared-target", "--", *command], env=env)
        self.assertTrue(forced.stdout.splitlines()[0].startswith(str(self.cache.resolve() / "cargo-target")))

    def test_the_shared_target_runs_one_command_at_a_time(self) -> None:
        started = self.base / "started"
        hold = (
            "import pathlib, sys, time; "
            "pathlib.Path(sys.argv[1]).write_text('started'); "
            "time.sleep(1.0); "
            "pathlib.Path(sys.argv[1]).write_text('done')"
        )
        first = subprocess.Popen(
            [sys.executable, "-B", str(CACHE_PY), "run", "--shared-target", "--", sys.executable, "-c", hold, str(started)],
            cwd=str(self.repo),
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        deadline = time.time() + 10
        while not started.exists() and time.time() < deadline:
            time.sleep(0.02)
        self.assertTrue(started.exists(), "the first command did not start")
        second = self.cache_cmd(["run", "--shared-target", "--", sys.executable, "-c", "print('second')"])
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertIn("waiting for another cargo command", second.stderr)
        self.assertIn("second", second.stdout)
        _out, err = first.communicate(timeout=20)
        self.assertEqual(first.returncode, 0, err)

    def test_the_shared_target_is_used_for_a_cargo_named_command(self) -> None:
        # A fake cargo executable, so no real build is needed to exercise the default choice.
        fake_bin = self.base / "bin"
        fake_bin.mkdir()
        fake = fake_bin / "cargo"
        fake.write_text(
            "#!/bin/sh" + chr(10) + "printf '%s' \"$CARGO_TARGET_DIR\"" + chr(10),
            encoding="utf-8",
        )
        fake.chmod(0o755)
        answer = self.cache_cmd(["run", "--", str(fake), "check"], env=self.env)
        self.assertEqual(answer.returncode, 0, answer.stderr)
        self.assertTrue(answer.stdout.startswith(str(self.cache.resolve() / "cargo-target")), answer.stdout)


class SafetyTests(RepoCase):
    def test_a_cache_inside_the_repository_is_refused(self) -> None:
        env = self.base_env(FACTKEEP_CACHE_DIR=str(self.repo / ".cache"))
        answer = self.cache_cmd(["run", "--", "true"], env=env)
        self.assertEqual(answer.returncode, 1)
        self.assertIn("inside the repository", answer.stderr)
        self.assertFalse((self.repo / ".cache").exists())

    def test_status_lists_layers_and_space(self) -> None:
        command = self._env_command()
        self.cache_cmd(["run", "--shared-target", "--", *command])
        answer = self.cache_cmd(["status"])
        self.assertEqual(answer.returncode, 0, answer.stderr)
        self.assertIn("cache:", answer.stdout)
        self.assertIn("tasks:", answer.stdout)
        self.assertIn("cargo targets: 1 directories", answer.stdout)

    def _env_command(self) -> list:
        return [sys.executable, "-c", "import os; print(os.environ.get('CARGO_TARGET_DIR', ''))"]


class PruneTests(RepoCase):
    def test_prune_is_a_dry_run_until_apply_and_keeps_the_repository(self) -> None:
        command = self.counter_command()
        self.cache_cmd(["run", "--task-cache", "--shared-target", "--", *command])
        tasks = self.cache / "tasks"
        targets = self.cache / "cargo-target"
        self.assertTrue(list(tasks.glob("*.json")), "a task result was stored")
        self.assertTrue(targets.is_dir())
        time.sleep(0.02)
        dry = self.cache_cmd(["prune", "--task-days", "0", "--target-days", "0"])
        self.assertEqual(dry.returncode, 0, dry.stderr)
        self.assertIn("dry run", dry.stdout)
        self.assertTrue(list(tasks.glob("*.json")), "dry run removed nothing")
        self.assertTrue(any(targets.iterdir()), "dry run removed no target")
        applied = self.cache_cmd(["prune", "--task-days", "0", "--target-days", "0", "--apply"])
        self.assertEqual(applied.returncode, 0, applied.stderr)
        self.assertFalse(list(tasks.glob("*.json")), "task result removed")
        self.assertFalse(any(targets.iterdir()), "shared target removed")
        self.assertTrue((self.repo / "README.md").is_file(), "the repository is untouched")

    def test_a_recent_entry_is_kept(self) -> None:
        command = self.counter_command()
        self.cache_cmd(["run", "--task-cache", "--shared-target", "--", *command])
        answer = self.cache_cmd(["prune", "--task-days", "14", "--target-days", "30", "--apply"])
        self.assertEqual(answer.returncode, 0, answer.stderr)
        self.assertTrue(list((self.cache / "tasks").glob("*.json")))
        self.assertTrue(any((self.cache / "cargo-target").iterdir()))


if __name__ == "__main__":
    unittest.main()
