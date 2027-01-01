"""Tests for the venv-like activate/deactivate lifecycle and active-state selection."""

from __future__ import annotations

import json
import os
import re
import unittest
from pathlib import Path
from unittest import mock

from support import RemoteTestCase, commit_file, git_text, init_repo, run_git, write_file

ADDR1 = "owner@build-1.example.invalid"
ADDR2 = "owner@build-2.example.invalid"


class LifecycleTests(RemoteTestCase):
    def setUp(self) -> None:
        super().setUp()
        self.add_fake_tools()
        self.make_local_repo()
        self.bare = self.make_remote_bare(with_main=True)
        self.configure_remote_repo(self.bare, sync_mode="direct", auth_mode="none")
        self.set_git_remote(self.bare)
        self.standard_env()
        self.env["FACTKEEP_REMOTE_DISK_FAIL_GIB"] = "0"
        self.env["FACTKEEP_REMOTE_DISK_WARN_GIB"] = "0"

    def state_file(self) -> Path:
        return self.home / ".local" / "state" / "factkeep" / "remote-dev" / "active.json"

    def activate_apply(self, *extra: str):
        return self.run_cli_json(["activate", "--machine", "build-1", *extra, "--apply"])

    def test_activate_dry_run_writes_nothing_and_apply_creates_worktree_and_state(self) -> None:
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["dry_run"])
        self.assertEqual(data["task"], "fix-123")
        self.assertEqual(data["task_selected"], "explicit")
        self.assertEqual(data["branch"], "rd/build-1/fix-123")
        self.assertEqual(data["worktree"], "~/Projects/factkeep-wt/fix-123")
        self.assertEqual(data["worktree_state"], "missing")
        self.assertFalse(data["state_written"])
        self.assertFalse(self.state_file().exists())
        self.assertFalse((self.home / "Projects" / "factkeep-wt").exists())
        self.assertEqual([c for c in self.tmux_invocations() if c and c[0] == "new-session"], [])
        # Apply creates the worktree with the safe no-track logic and writes the state file.
        code, data, err = self.activate_apply("--task", "fix-123")
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["state_written"])
        self.assertEqual(data["worktree_state"], "created")
        wt = self.home / "Projects" / "factkeep-wt" / "fix-123"
        self.assertTrue(wt.is_dir())
        self.assertEqual(git_text(wt, ["symbolic-ref", "--short", "HEAD"]), "rd/build-1/fix-123")
        upstream = run_git(wt, ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"], check=False)
        self.assertNotEqual(upstream.returncode, 0)
        state = self.state_file()
        self.assertTrue(state.is_file())
        self.assertEqual(state.stat().st_mode & 0o777, 0o600)
        self.assertEqual(state.parent.stat().st_mode & 0o777, 0o700)
        text = state.read_text()
        recorded = json.loads(text)
        self.assertEqual(set(recorded), {"machine", "task", "branch", "worktree", "agent", "activated_at"})
        self.assertEqual(recorded["machine"], "build-1")
        self.assertEqual(recorded["task"], "fix-123")
        self.assertEqual(recorded["branch"], "rd/build-1/fix-123")
        self.assertEqual(recorded["worktree"], "~/Projects/factkeep-wt/fix-123")
        self.assertIsNone(recorded["agent"])
        self.assertRegex(recorded["activated_at"], r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$")
        self.assertNotIn("owner@", text)
        self.assertNotIn("example.invalid", text)
        self.assertEqual(data["state"]["task"], "fix-123")
        # State file survives a second probe; dry run again does not rewrite/alter it.
        mtime = state.stat().st_mtime_ns
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["worktree_state"], "existing")
        self.assertEqual(state.stat().st_mtime_ns, mtime)

    def test_state_dir_override_is_honored(self) -> None:
        override = self.tmp / "my-state"
        self.env["FACTKEEP_REMOTE_STATE_DIR"] = str(override)
        code, data, err = self.activate_apply("--task", "fix-123")
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue((override / "active.json").is_file())
        self.assertEqual((override / "active.json").stat().st_mode & 0o777, 0o600)
        self.assertFalse(self.state_file().exists())
        self.assertEqual(data["state_file"], str(override / "active.json"))

    def test_task_defaults_to_active_then_work(self) -> None:
        # First activation with no task defaults to `work`.
        code, data, err = self.activate_apply()
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["task"], "work")
        self.assertEqual(data["task_selected"], "default")
        self.assertTrue((self.home / "Projects" / "factkeep-wt" / "work").is_dir())
        # Re-activating without a task uses the active task (selected: active).
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["task"], data["task_selected"]), ("work", "active"))
        # Explicit task overrides and becomes the new active task.
        code, data, err = self.activate_apply("--task", "fix-123")
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["task"], data["task_selected"]), ("fix-123", "explicit"))
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["task"], data["task_selected"]), ("fix-123", "active"))

    def test_active_machine_preferred_explicit_wins_here_unaffected_and_deactivate_restores(self) -> None:
        bare2 = self.make_remote_bare(relative="m2/factkeep.git")
        self.configure_remote_repo(bare2, machine="build-2", sync_mode="direct", auth_mode="none")
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=%s,build-2=%s\n"
            "FACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/Projects/factkeep.git\n"
            "FACTKEEP_REMOTE_BUILD_2_GIT_DIR=~/m2/factkeep.git\n"
            "FACTKEEP_REMOTE_DEFAULT=build-1\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n" % (ADDR1, ADDR2)
        )
        # No active: default build-1 wins.
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "auto"))
        # Activate build-2 explicitly; active state now prefers build-2 over the default.
        code, data, err = self.run_cli_json(["activate", "--machine", "build-2", "--task", "fix-123", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["machine"], data["selected"]), ("build-2", "explicit"))
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual((data["machine"], data["selected"]), ("build-2", "active"))
        code, text, err = self.run_cli(["status"])
        self.assertEqual(code, 0, err)
        self.assertTrue(text.startswith("machine: build-2 (selected: active)"), text[:200])
        self.assertIn("active: machine=build-2 task=fix-123", text)
        # Explicit --machine always wins.
        code, data, err = self.run_cli_json(["status", "--machine", "build-1"])
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "explicit"))
        # Active task is used when --task is omitted, and prints/emits `selected: active`.
        code, data, err = self.run_cli_json(["send", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["machine"], data["selected"]), ("build-2", "active"))
        self.assertEqual((data["task"], data["task_selected"]), ("fix-123", "active"))
        code, text, err = self.run_cli(["send", "--machine", "build-2"])
        self.assertEqual(code, 0, err + text)
        self.assertIn("task: fix-123 (selected: active)", text)
        # Explicit --task overrides active.
        code, data, err = self.run_cli_json(["activate", "--task", "other", "--machine", "build-2"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["task"], data["task_selected"]), ("other", "explicit"))
        # --here ignores active machine selection.
        wt_here = self.add_remote_worktree(self.bare, "here-task", write=False)
        code, data, err = self.run_cli_json(["status", "--here"], cwd=wt_here)
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "here"))
        # Deactivate restores default/auto selection.
        code, data, err = self.run_cli_json(["deactivate"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["cleared"])
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "auto"))

    def test_active_machine_removed_from_env_falls_back_with_warning(self) -> None:
        code, data, err = self.activate_apply("--task", "fix-123")
        self.assertEqual(code, 0, err + json.dumps(data))
        # Remove build-1 from the machine list, keep default build-2.
        self.standard_env(machines="build-2=%s" % ADDR2, default="build-2")
        bare2 = self.make_remote_bare(relative="m2/factkeep.git")
        self.configure_remote_repo(bare2, machine="build-2", sync_mode="direct", auth_mode="none")
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-2=%s\nFACTKEEP_REMOTE_BUILD_2_GIT_DIR=~/m2/factkeep.git\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\nFACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n" % ADDR2
        )
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["machine"], data["selected"]), ("build-2", "auto"))
        self.assertTrue(any("no longer in FACTKEEP_REMOTE_MACHINES" in w for w in data["warnings"]))
        self.assertIn("no longer in FACTKEEP_REMOTE_MACHINES", err)

    def test_activate_shell_non_tty_prints_attach_and_creates_session(self) -> None:
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--shell"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["session"]["action"], "would-create")
        self.assertEqual([c for c in self.tmux_invocations() if c and c[0] == "new-session"], [])
        self.assertFalse(self.state_file().exists())
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--shell", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["session"]["name"], "fk-build-1-fix-123")
        self.assertEqual(data["session"]["action"], "created")
        self.assertEqual(data["attach_command"], "ssh -t build-1 tmux attach -t fk-build-1-fix-123")
        self.assertTrue((self.tmux_state / "fk-build-1-fix-123.json").exists())
        new_sessions = [call for call in self.tmux_invocations() if call and call[0] == "new-session"]
        self.assertEqual(len(new_sessions), 1)
        self.assertIn("-d", new_sessions[0])
        self.assertIn("fk-build-1-fix-123", new_sessions[0])
        self.assertIn(str(self.home / "Projects" / "factkeep-wt" / "fix-123"), new_sessions[0])
        self.assertTrue(self.state_file().is_file())
        # Human non-TTY output prints the exact attach command.
        code, out, err = self.run_cli(["activate", "--machine", "build-1", "--task", "fix-123", "--shell", "--apply"])
        self.assertEqual(code, 0, err + out)
        self.assertIn("ssh -t build-1 tmux attach -t fk-build-1-fix-123", out)
        # Existing session is attached (printed), not recreated.
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--shell", "--apply"])
        self.assertEqual(data["session"]["action"], "attach-existing")
        self.assertEqual(len([call for call in self.tmux_invocations() if call and call[0] == "new-session"]), 1)

    def test_activate_tty_uses_ssh_t_and_attaches(self) -> None:
        # Pre-create the worktree so the TTY path only ensures the session and attaches.
        wt = self.add_remote_worktree(self.bare, "fix-123", write=False)
        with mock.patch("factkeep_remote.commands_lifecycle.stdin_is_tty", return_value=True):
            code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--shell", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["attach_exit_code"], 0)
        self.assertTrue(any("-t" in argv for argv in self.ssh_invocations()), self.ssh_invocations())
        attach_calls = [call for call in self.tmux_invocations() if call and call[0] == "attach"]
        self.assertTrue(attach_calls, self.tmux_invocations())
        self.assertIn("fk-build-1-fix-123", attach_calls[-1])
        self.assertTrue(self.state_file().is_file())

    def test_activate_agent_claude_dsh_and_prompt_rules(self) -> None:
        # --shell and --agent together is a usage error.
        code, out, err = self.run_cli(["activate", "--machine", "build-1", "--task", "fix-123", "--shell", "--agent", "claude", "--apply"])
        self.assertEqual(code, 2)
        # claude: non-TTY starts the session and prints attach; state records agent.
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--agent", "claude", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["agent"], "claude")
        self.assertEqual(data["session"]["action"], "started")
        self.assertEqual(data["attach_command"], "ssh -t build-1 tmux attach -t fk-build-1-fix-123")
        state = json.loads(self.state_file().read_text())
        self.assertEqual(state["agent"], "claude")
        new_sessions = [call for call in self.tmux_invocations() if call and call[0] == "new-session"]
        self.assertEqual(len(new_sessions), 1)
        self.assertIn("claude", new_sessions[0][-1])
        # Second activate --agent claude reuses the existing session without starting again.
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--agent", "claude", "--apply"])
        self.assertEqual(data["session"]["action"], "attach-existing")
        self.assertEqual(len([call for call in self.tmux_invocations() if call and call[0] == "new-session"]), 1)
        # dsh without prompt and no session -> usage error 2.
        code, out, err = self.run_cli(["activate", "--machine", "build-1", "--task", "t-dsh", "--agent", "dsh", "--apply"])
        self.assertEqual(code, 2)
        self.assertIn("prompt", err + out)
        # dsh with a prompt starts a headless one-shot and logs it.
        prompt_file = self.tmp / "p.txt"
        write_file(prompt_file, "do the thing")
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "t-dsh", "--agent", "dsh", "--prompt-file", str(prompt_file), "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["agent"], "dsh")
        self.assertEqual(data["session"]["log"], "~/.local/state/factkeep/remote-dev/logs/build-1/t-dsh.log")
        dsh_calls = [call for call in self.tmux_invocations() if call and call[0] == "new-session" and "fk-build-1-t-dsh" in call]
        self.assertEqual(len(dsh_calls), 1)
        self.assertIn("--profile headless", dsh_calls[0][-1])

    def test_activate_refuses_mismatched_worktree(self) -> None:
        self.add_remote_worktree(self.bare, "fix-123", branch="rd/build-1/other")
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--apply"])
        self.assertEqual(code, 1)
        self.assertTrue(any("expected rd/build-1/fix-123" in b for b in data["blockers"]))
        self.assertFalse(self.state_file().exists())

    def test_activate_agent_existing_session_does_not_need_prompt(self) -> None:
        self.add_remote_worktree(self.bare, "fix-123", write=False)
        (self.tmux_state / "fk-build-1-fix-123.json").write_text(json.dumps({"name": "fk-build-1-fix-123", "created": 1, "attached": 0, "argv": []}))
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--agent", "dsh", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["session"]["action"], "attach-existing")
        self.assertEqual([c for c in self.tmux_invocations() if c and c[0] == "new-session"], [])

    def test_deactivate_clears_state_and_stop_kills_only_active_session(self) -> None:
        self.activate_apply("--task", "work")
        # Create other sessions that must not be touched.
        for name in ("fk-build-1-work", "fk-build-1-other", "fk-build-2-work", "other-session"):
            (self.tmux_state / (name + ".json")).write_text(json.dumps({"name": name, "created": 1, "attached": 0, "argv": []}))
        code, data, err = self.run_cli_json(["deactivate", "--stop"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["cleared"])
        self.assertTrue(data["stop_requested"])
        self.assertTrue(data["stopped"])
        self.assertEqual(data["session"], "fk-build-1-work")
        self.assertFalse(self.state_file().exists())
        self.assertEqual(sorted(p.stem for p in self.tmux_state.iterdir()), ["fk-build-1-other", "fk-build-2-work", "other-session"])
        # No active state -> idempotent, cleared false, exit 0.
        code, data, err = self.run_cli_json(["deactivate"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertFalse(data["cleared"])
        self.assertTrue(any("no active state" in w for w in data["warnings"]))

    def test_deactivate_offline_clears_state_and_warns(self) -> None:
        self.activate_apply("--task", "fix-123")
        (self.tmux_state / "fk-build-1-fix-123.json").write_text(json.dumps({"name": "fk-build-1-fix-123", "created": 1, "attached": 0, "argv": []}))
        self.set_reachable("none")
        code, data, err = self.run_cli_json(["deactivate", "--stop"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["cleared"])
        self.assertFalse(data["stopped"])
        self.assertFalse(self.state_file().exists())
        self.assertTrue(any("cleared local state only" in w for w in data["warnings"]))
        # Worktree and repo are untouched.
        self.assertTrue((self.home / "Projects" / "factkeep-wt" / "fix-123").is_dir())
        self.assertTrue(self.bare.is_dir())

    def test_status_and_machines_show_active_and_status_offline_reports_active(self) -> None:
        self.activate_apply("--task", "fix-123")
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["active"]["machine"], "build-1")
        self.assertEqual(data["active"]["task"], "fix-123")
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "active"))
        code, text, err = self.run_cli(["status"])
        self.assertEqual(code, 0, err)
        self.assertIn("active: machine=build-1 task=fix-123", text)
        code, data, err = self.run_cli_json(["machines", "list"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["active"]["task"], "fix-123")
        self.assertTrue(data["machines"][0]["active"])
        code, text, err = self.run_cli(["machines", "list"])
        self.assertIn("active: machine=build-1 task=fix-123", text)
        code, data, err = self.run_cli_json(["machines", "show", "build-1"])
        self.assertTrue(data["machine"]["active"])
        # Offline: status still reports the local active state and exits 1.
        self.set_reachable("none")
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual(code, 1)
        self.assertFalse(data["ok"])
        self.assertEqual(data["active"]["machine"], "build-1")
        self.assertEqual(data["active"]["task"], "fix-123")
        code, out, err = self.run_cli(["status"])
        self.assertEqual(code, 1)
        self.assertIn("active: machine=build-1 task=fix-123", out)
        self.assertIn("error:", err)

    def test_cleanup_apply_clears_matching_active_state(self) -> None:
        self.activate_apply("--task", "fix-123")
        self.assertTrue(self.state_file().is_file())
        code, data, err = self.run_cli_json(["cleanup", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["active_cleared"])
        self.assertFalse(self.state_file().exists())

    def test_task_scoped_commands_require_task_without_active(self) -> None:
        here_wt = self.add_remote_worktree(self.bare, "work")
        for argv in (
            ["run", "--here", "--apply", "--", "/bin/echo", "hi"],
            ["agent", "attach", "--here", "--print"],
        ):
            code, out, err = self.run_cli(argv, cwd=here_wt)
            self.assertEqual(code, 2, (argv, out, err))
            self.assertIn("--task", err)
        # With an active task, run uses it and reports (selected: active).
        self.activate_apply("--task", "fix-123")
        code, data, err = self.run_cli_json(["run", "--apply", "--", "/bin/echo", "hello"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["task"], data["task_selected"]), ("fix-123", "active"))
        self.assertEqual(data["output"], "hello\n")
        # agent attach --print and agent logs also default --task from the active state.
        code, out, err = self.run_cli(["agent", "attach", "--print"])
        self.assertEqual(code, 0, err + out)
        self.assertEqual(out.strip(), "ssh -t build-1 tmux attach -t fk-build-1-fix-123")
        code, data, err = self.run_cli_json(["agent", "logs"])
        self.assertEqual(code, 1)
        self.assertIn("fix-123", data["error"])
        # push still requires an explicit --branch, even with an active task.
        code, out, err = self.run_cli(["push", "--machine", "build-1", "--reason", "owner said go"])
        self.assertEqual(code, 2, (out, err))
        self.assertIn("--branch", err)

    def test_setup_and_bootstrap_hint_mentions_activate(self) -> None:
        code, out, err = self.run_cli(["setup"])
        self.assertEqual(code, 0, err + out)
        self.assertIn("activate", out)
        code, out, err = self.run_cli(["bootstrap", "--machine", "build-1", "--from-local"])
        self.assertEqual(code, 0, err + out)
        self.assertIn("activate", out)


class TaskDefaultTests(RemoteTestCase):
    def test_pull_and_bring_use_active_task(self) -> None:
        self.add_fake_tools()
        self.make_local_repo()
        bare = self.make_remote_bare(with_main=True)
        self.configure_remote_repo(bare, sync_mode="direct", auth_mode="none")
        self.set_git_remote(bare)
        self.standard_env()
        wt = self.add_remote_worktree(bare, "fix-123", write=False)
        self.env["FACTKEEP_REMOTE_DISK_FAIL_GIB"] = "0"
        self.env["FACTKEEP_REMOTE_DISK_WARN_GIB"] = "0"
        code, data, err = self.run_cli_json(["activate", "--machine", "build-1", "--task", "fix-123", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        # pull without --task uses the active task (direct mode, no incoming yet).
        code, data, err = self.run_cli_json(["pull", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["task"], data["task_selected"]), ("fix-123", "active"))
        self.assertEqual(data["status"], "no-incoming")
        # bring without --task uses the active task and a local remote-tracking ref.
        remote_sha = commit_file(wt, "remote.txt", "remote\n", "remote work")
        code, data, err = self.run_cli_json(["bring", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["task"], data["task_selected"]), ("fix-123", "active"))
        self.assertEqual(data["sha"], remote_sha)
        self.assertEqual(data["local_ref"], "refs/remotes/build-1/rd/build-1/fix-123")


if __name__ == "__main__":
    unittest.main()
