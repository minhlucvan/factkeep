"""Tests for cleanup, CLI usage/exit codes, help, and the private-literal guard."""

from __future__ import annotations

import json
import os
import unittest
from pathlib import Path

from support import REMOTE_DIR, REPO_ROOT, RemoteTestCase, commit_file, git_text, run_git, write_file


class CleanupTests(RemoteTestCase):
    def prepare(self) -> Path:
        self.add_fake_tools()
        self.make_local_repo()
        self.standard_env()
        bare = self.make_remote_bare(with_main=True)
        self.configure_remote_repo(bare, sync_mode="direct", auth_mode="none")
        clean = self.add_remote_worktree(bare, "fix-123", write=False)
        commit_file(clean, "a.txt", "clean\n", "clean")
        dirty = self.add_remote_worktree(bare, "t2", write=False)
        commit_file(dirty, "b.txt", "base\n", "base")
        write_file(dirty / "dirty.txt", "uncommitted\n")
        state = self.home / ".local" / "state" / "factkeep" / "remote-dev" / "logs" / "build-1"
        state.mkdir(parents=True)
        write_file(state / "fix-123.log", "log\n")
        for name in ("fk-build-1-fix-123", "fk-build-1-t2-run", "fk-build-2-other", "other-session"):
            (self.tmux_state / (name + ".json")).write_text(json.dumps({"name": name, "created": 1, "attached": 0, "argv": []}))
        self.set_git_remote(bare)
        self.bare = bare
        self.clean_wt = clean
        self.dirty_wt = dirty
        return bare

    def test_cleanup_dry_run_is_read_only_and_reports_plan(self) -> None:
        self.prepare()
        code, data, err = self.run_cli_json(["cleanup", "--machine", "build-1"])
        self.assertEqual(code, 1)  # dirty worktree is a blocker
        self.assertFalse(data["ok"])
        self.assertTrue(any("dirty" in b for b in data["blockers"]))
        self.assertEqual(sorted(p.stem for p in self.tmux_state.iterdir()), ["fk-build-1-fix-123", "fk-build-1-t2-run", "fk-build-2-other", "other-session"])
        self.assertTrue(self.clean_wt.exists() and self.dirty_wt.exists())
        self.assertTrue((self.home / ".local/state/factkeep/remote-dev").exists())
        self.assertTrue(self.bare.exists())
        # Dry run on a clean machine (temporarily discard dirty) exits 0 and still changes nothing.
        (self.dirty_wt / "dirty.txt").unlink()
        code, data, err = self.run_cli_json(["cleanup", "--machine", "build-1"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "planned")
        self.assertEqual(data["tmux_sessions"], ["fk-build-1-fix-123", "fk-build-1-t2-run"])
        self.assertTrue(self.clean_wt.exists() and self.dirty_wt.exists())
        self.assertEqual(len(list(self.tmux_state.iterdir())), 4)

    def test_cleanup_apply_kills_prefix_only_keeps_repo_and_removes_clean_worktrees(self) -> None:
        self.prepare()
        (self.dirty_wt / "dirty.txt").unlink()
        code, data, err = self.run_cli_json(["cleanup", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "cleaned")
        self.assertEqual(sorted(data["tmux_killed"]), ["fk-build-1-fix-123", "fk-build-1-t2-run"])
        self.assertEqual(sorted(p.stem for p in self.tmux_state.iterdir()), ["fk-build-2-other", "other-session"])
        self.assertFalse(self.clean_wt.exists() or self.dirty_wt.exists())
        self.assertTrue(data["prune"])
        self.assertFalse((self.home / ".local/state/factkeep/remote-dev").exists())
        self.assertTrue(self.bare.exists())
        self.assertIsNone(data["repo_removed"])
        self.assertEqual(git_text(self.bare, ["rev-parse", "refs/heads/rd/build-1/fix-123"]), git_text(self.bare, ["rev-parse", "refs/heads/rd/build-1/fix-123"]))
        self.assertTrue(any("bare repository kept" in w for w in data["warnings"]))
        self.assertEqual(git_text(self.bare, ["worktree", "list", "--porcelain"]).count("worktree "), 1)

    def test_cleanup_dirty_refusal_and_discard_dirty(self) -> None:
        self.prepare()
        code, data, err = self.run_cli_json(["cleanup", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertTrue(any("dirty" in b for b in data["blockers"]))
        # Nothing was changed while blocked.
        self.assertTrue(self.dirty_wt.exists())
        self.assertEqual(len(list(self.tmux_state.iterdir())), 4)
        self.assertTrue(self.bare.exists())
        code, data, err = self.run_cli_json(["cleanup", "--machine", "build-1", "--apply", "--discard-dirty"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["worktrees_discarded"], ["~/Projects/factkeep-wt/t2"])
        self.assertFalse(self.dirty_wt.exists())
        self.assertTrue(any("--discard-dirty" in w for w in data["warnings"]))
        self.assertTrue(self.bare.exists())

    def test_cleanup_remove_repo_and_auto_select(self) -> None:
        self.prepare()
        (self.dirty_wt / "dirty.txt").unlink()
        code, data, err = self.run_cli_json(["cleanup", "--apply", "--remove-repo"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "auto"))
        self.assertFalse(self.bare.exists())
        self.assertEqual(data["repo_removed"], "~/Projects/factkeep.git")
        # --here is a usage error for cleanup.
        code, out, err = self.run_cli(["cleanup", "--here"])
        self.assertEqual(code, 2)


class CliTests(RemoteTestCase):
    def test_help_lists_the_command_surface(self) -> None:
        proc = self.run_subprocess(["--help"])
        self.assertEqual(proc.returncode, 0, proc.stderr)
        for command in ("machines", "setup", "status", "bootstrap", "fetch", "worktree", "pull", "push", "send", "bring", "run", "agent", "cleanup"):
            self.assertIn(command, proc.stdout)
        for command in ("setup", "bootstrap", "status", "push", "run", "agent", "cleanup"):
            proc = self.run_subprocess([command, "--help"])
            self.assertEqual(proc.returncode, 0, proc.stderr)
            self.assertIn("usage:", proc.stdout)
        proc = self.run_subprocess(["push", "--help"])
        self.assertIn("--reason", proc.stdout)
        self.assertIn("--allow-dirty", proc.stdout)
        proc = self.run_subprocess(["bootstrap", "--help"])
        self.assertIn("--from-local", proc.stdout)
        self.assertIn("--forward-agent", proc.stdout)
        self.assertIn("--base", proc.stdout)
        proc = self.run_subprocess(["run", "--help"])
        self.assertIn("--timeout-s", proc.stdout)

    def test_usage_errors_exit_2_with_json_document(self) -> None:
        self.standard_env()
        cases = [
            ["worktree", "create", "--task", "Bad", "--machine", "build-1"],
            ["send", "--task", "Bad"],
            ["status", "--machine", "build-1", "--here"],
            ["run", "--task", "fix-123", "--here", "--apply"],
            ["agent", "start", "--task", "fix-123", "--agent", "codex"],
            ["machines", "list", "--machine", "build-1"],
            ["machines"],
            ["worktree"],
            ["bootstrap", "--here"],
            ["--json", "worktree", "create", "--task", "Bad", "--machine", "build-1"],
        ]
        for argv in cases:
            code, out, err = self.run_cli(argv)
            self.assertEqual(code, 2, (argv, out, err))
            if "--json" not in argv:
                self.assertIn("error:", err, argv)
                self.assertIn("next:", err, argv)
            self.assertNotIn("Traceback", err)
        for argv in (["--json", "worktree", "create", "--task", "Bad", "--machine", "build-1"], ["--json", "status", "--machine", "build-1", "--here"]):
            code, out, err = self.run_cli(argv)
            self.assertEqual(code, 2, (argv, out, err))
            data = json.loads(out)
            self.assertFalse(data["ok"])
            self.assertEqual(data["exit_code"], 2)
            self.assertIn("error", data)

    def test_json_errors_and_unknown_machine(self) -> None:
        self.standard_env()
        code, data, err = self.run_cli_json(["status", "--machine", "build-9"])
        self.assertEqual(code, 1)
        self.assertFalse(data["ok"])
        self.assertIn("unknown machine", data["error"])
        self.assertEqual(data["exit_code"], 1)
        self.assertIn("configured machines", data.get("hint", ""))
        # Config errors are also one JSON document with --json.
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1\n")
        code, data, err = self.run_cli_json(["machines", "list"])
        self.assertEqual(code, 1)
        self.assertFalse(data["ok"])
        self.assertIn("no address", data["error"])

    def test_json_flag_before_and_after_command(self) -> None:
        self.standard_env()
        for argv in (["--json", "machines", "list"], ["machines", "list", "--json"]):
            code, out, err = self.run_cli(argv)
            self.assertEqual(code, 0, (argv, err))
            data = json.loads(out)
            self.assertTrue(data["ok"])
            self.assertEqual(data["command"], "machines list")


class PrivateLiteralTests(unittest.TestCase):
    def forbidden_needles(self):
        return [("/" + "Us" + "ers/").encode("utf-8"), ("/" + "ho" + "me/").encode("utf-8")]

    def test_no_home_folder_literal_in_scripts_remote_or_env_example(self) -> None:
        needles = self.forbidden_needles()
        offenders = []
        files = 0
        roots = [REMOTE_DIR, REPO_ROOT / ".env.example"]
        for root in roots:
            paths = [root] if root.is_file() else [p for p in sorted(root.rglob("*")) if p.is_file() and not p.is_symlink()]
            for path in paths:
                if "__pycache__" in path.parts or path.suffix == ".pyc":
                    continue
                files += 1
                data = path.read_bytes()
                for needle in needles:
                    if needle in data:
                        offenders.append(str(path))
                        break
        self.assertGreater(files, 10)
        self.assertEqual(offenders, [], "home-folder literal found; use ~/... or build needles at runtime")

    def test_gitignore_covers_bytecode(self) -> None:
        gitignore = REMOTE_DIR / ".gitignore"
        self.assertTrue(gitignore.is_file())
        text = gitignore.read_text()
        for entry in ("__pycache__/", "*.pyc", ".pytest_cache/"):
            self.assertIn(entry, text)

    def test_env_example_is_invented_and_documents_addons(self) -> None:
        example = (REPO_ROOT / ".env.example").read_text()
        self.assertIn("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid", example)
        self.assertIn("FACTKEEP_REMOTE_DEFAULT", example)
        self.assertIn("_SYNC", example)
        self.assertIn("_FORWARD_AGENT", example)
        self.assertIn("FACTKEEP_REMOTE_STATE_DIR", example)
        self.assertNotIn("dnpc", example.lower())
        self.assertTrue((REMOTE_DIR / "README.md").is_file())

    def test_no_bytecode_left_in_scripts_remote(self) -> None:
        bad = [str(p) for p in REMOTE_DIR.rglob("*.pyc")] + [str(p) for p in REMOTE_DIR.rglob("__pycache__")]
        self.assertEqual(bad, [])


if __name__ == "__main__":
    unittest.main()
