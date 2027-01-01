"""Tests for push gates/auth, run, and agent commands."""

from __future__ import annotations

import json
import os
import re
import unittest
from pathlib import Path

from support import RemoteTestCase, commit_file, git_text, init_repo, make_fake_tool, run_git, write_file

ADDR1 = "owner@build-1.example.invalid"


class PushTests(RemoteTestCase):
    def prepare(self, *, auth_mode: str = "id_gh", key: bool = True, sync_mode: str = "github") -> Path:
        self.add_fake_tools()
        self.make_local_repo()
        self.standard_env()
        mirror = self.tmp / "mirror.git"
        init_repo(mirror, bare=True)
        bare = self.make_remote_bare(with_main=True)
        self.configure_remote_repo(bare, sync_mode=sync_mode, auth_mode=auth_mode)
        self.add_remote_worktree(bare, "fix-123", write=False)
        base = self.home / "Projects" / "factkeep-wt" / "fix-123"
        sha = commit_file(base, "task.txt", "task work\n", "task work")
        self.sha = sha
        self.mirror = mirror
        self.bare = bare
        self.wt = base
        self.set_git_remote(mirror)
        if key:
            key_path = self.home / ".ssh" / "id_gh"
            key_path.write_text("SECRET-KEY-MATERIAL\n")
            key_path.chmod(0o600)
        return bare

    def push_args(self, *extra: str) -> list:
        return ["push", "--task", "fix-123", "--branch", "rd/build-1/fix-123", "--machine", "build-1", "--reason", "owner said go", *extra]

    def mirror_refs(self) -> str:
        return git_text(self.mirror, ["for-each-ref", "--format=%(refname)"])

    def test_push_gate_refusals_missing_or_blank_reason_base_and_namespace(self) -> None:
        self.prepare()
        cases = [
            (["push", "--task", "fix-123", "--branch", "rd/build-1/fix-123", "--machine", "build-1"], "reason", 1),
            (["push", "--task", "fix-123", "--branch", "rd/build-1/fix-123", "--machine", "build-1", "--reason", "   "], "reason", 1),
            (["push", "--task", "fix-123", "--branch", "main", "--machine", "build-1", "--reason", "owner said go"], "base branch", 1),
            (["push", "--task", "fix-123", "--branch", "rd/build-1/other", "--machine", "build-1", "--reason", "owner said go"], "not the task branch", 1),
            (["push", "--task", "fix-123", "--branch", "feature/x", "--machine", "build-1", "--reason", "owner said go"], "not the task branch", 1),
            (["push", "--task", "fix-123", "--machine", "build-1", "--reason", "owner said go"], "branch", 2),
        ]
        for argv, expected, code_expected in cases:
            code, data, err = self.run_cli_json(argv)
            self.assertEqual(code, code_expected, (argv, data, err))
            text = json.dumps(data) + err
            self.assertIn(expected, text, argv)
        self.assertEqual(self.mirror_refs(), "")
        self.assertEqual(self.tool_invocations("ssh-agent"), [])

    def test_push_dry_run_and_apply_identity_dry_run_push_upstream_sha(self) -> None:
        self.prepare()
        code, data, err = self.run_cli_json(self.push_args())
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertFalse(data["apply"])
        self.assertEqual(data["status"], "planned")
        self.assertEqual(data["identity"], "owner")
        self.assertEqual(data["expected_login"] if "expected_login" in data else "owner", "owner")
        self.assertTrue(data["dry_run_ok"])
        self.assertEqual(data["head"], self.sha)
        self.assertEqual(self.mirror_refs(), "")
        self.assertEqual(self.tool_invocations("ssh-agent"), [])
        # Apply: identity, dry-run push, real push, upstream set, SHA verified; throwaway agent killed.
        code, data, err = self.run_cli_json(self.push_args("--apply"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["pushed"])
        self.assertEqual(data["sha"], self.sha)
        self.assertEqual(data["remote_sha"], self.sha)
        self.assertTrue(data["verified"])
        self.assertEqual(data["upstream"], "origin/rd/build-1/fix-123")
        self.assertEqual(data["auth_mode"], "id_gh")
        self.assertEqual(git_text(self.mirror, ["rev-parse", "refs/heads/rd/build-1/fix-123"]), self.sha)
        self.assertEqual(git_text(self.wt, ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]), "origin/rd/build-1/fix-123")
        agents = self.tool_invocations("ssh-agent")
        self.assertTrue(any("-s" in call for call in agents))
        self.assertTrue(any("-k" in call for call in agents))
        self.assertTrue(any("ssh-add" == entry["tool"] for entry in self.read_ssh_log()))
        # The git push argv never contains force/delete/tags/mirror/prune flags.
        ssh_commands = [argv[-1] for argv in self.ssh_invocations() if argv]
        receive = [cmd for cmd in ssh_commands if "git-receive-pack" in cmd]
        self.assertTrue(receive)
        for cmd in receive:
            for forbidden in ("--force", "--delete", "--tags", "--all", "--mirror", "--prune"):
                self.assertNotIn(forbidden, cmd)

    def test_push_identity_mismatch_dirty_and_allow_dirty(self) -> None:
        self.prepare()
        self.env["FAKE_GITHUB_LOGIN"] = "someone-else"
        code, data, err = self.run_cli_json(self.push_args("--apply"))
        self.assertEqual(code, 1)
        self.assertIn("mismatch", data["error"].lower())
        self.assertEqual(self.mirror_refs(), "")
        self.assertEqual(self.tool_invocations("ssh-agent"), [])
        self.env["FAKE_GITHUB_LOGIN"] = "owner"
        # Dirty worktree is refused by default.
        write_file(self.wt / "dirty.txt", "uncommitted\n")
        code, data, err = self.run_cli_json(self.push_args("--apply"))
        self.assertEqual(code, 1)
        self.assertIn("dirty", data["error"])
        self.assertEqual(self.mirror_refs(), "")
        # --allow-dirty pushes the committed HEAD with a warning; uncommitted work is not pushed.
        code, data, err = self.run_cli_json(self.push_args("--apply", "--allow-dirty"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["pushed"])
        self.assertIn("not pushed", data["warning"])
        self.assertEqual(git_text(self.mirror, ["rev-parse", "refs/heads/rd/build-1/fix-123"]), self.sha)
        tree = git_text(self.mirror, ["ls-tree", "--name-only", "refs/heads/rd/build-1/fix-123"])
        self.assertNotIn("dirty.txt", tree)

    def test_push_non_fast_forward_stops_without_force(self) -> None:
        self.prepare()
        other = self.tmp / "other-history"
        init_repo(other, files={"other.txt": "other history\n"})
        run_git(other, ["push", "-q", str(self.mirror), "HEAD:refs/heads/rd/build-1/fix-123"])
        before = git_text(self.mirror, ["rev-parse", "refs/heads/rd/build-1/fix-123"])
        self.assertNotEqual(before, self.sha)
        code, data, err = self.run_cli_json(self.push_args("--apply"))
        self.assertEqual(code, 1)
        self.assertIn("non-fast-forward", data["error"].lower())
        self.assertEqual(git_text(self.mirror, ["rev-parse", "refs/heads/rd/build-1/fix-123"]), before)
        self.assertEqual(self.sha, self.sha)

    def test_push_auto_forwards_when_remote_authmode_is_forward(self) -> None:
        self.prepare(auth_mode="forward", key=False)
        # No --forward-agent flag: the remote factkeep.authMode=forward reconnects with -A.
        code, data, err = self.run_cli_json(self.push_args("--apply"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["pushed"])
        self.assertEqual(data["auth_mode"], "forward")
        self.assertEqual(self.tool_invocations("ssh-agent"), [])
        self.assertEqual(self.tool_invocations("ssh-add"), [])
        transport_calls = [argv for argv in self.ssh_invocations() if "bash" in argv]
        self.assertTrue(transport_calls)
        # The first call reads remote authMode (it cannot know yet); later calls must use -A.
        self.assertTrue(any("-A" in argv for argv in transport_calls), transport_calls)
        self.assertLessEqual(sum(1 for argv in transport_calls if "-A" not in argv), 1, transport_calls)
        self.assertEqual(git_text(self.mirror, ["rev-parse", "refs/heads/rd/build-1/fix-123"]), self.sha)

    def test_push_explicit_forward_agent_skips_key_and_uses_a_everywhere(self) -> None:
        self.prepare(auth_mode="id_gh", key=False)
        code, data, err = self.run_cli_json(self.push_args("--forward-agent", "--apply"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["auth_mode"], "forward")
        self.assertEqual(self.tool_invocations("ssh-add"), [])
        transport_calls = [argv for argv in self.ssh_invocations() if "bash" in argv]
        self.assertTrue(transport_calls)
        for argv in transport_calls:
            self.assertIn("-A", argv, argv)
        self.assertEqual(git_text(self.mirror, ["rev-parse", "refs/heads/rd/build-1/fix-123"]), self.sha)

    def test_push_direct_mode_without_auth_points_to_bring_send_or_forward_agent(self) -> None:
        self.prepare(auth_mode="none", key=False, sync_mode="direct")
        code, data, err = self.run_cli_json(self.push_args())
        self.assertEqual(code, 1)
        text = json.dumps(data) + err
        self.assertIn("bring", text)
        self.assertIn("send", text)
        self.assertIn("--forward-agent", text)
        self.assertEqual(self.mirror_refs(), "")
        # --forward-agent makes temporary GitHub access work even when authMode was none.
        code, data, err = self.run_cli_json(self.push_args("--forward-agent", "--apply"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["auth_mode"], "forward")
        self.assertEqual(git_text(self.mirror, ["rev-parse", "refs/heads/rd/build-1/fix-123"]), self.sha)


class RunTests(RemoteTestCase):
    def setUp(self) -> None:
        super().setUp()
        self.add_fake_tools()
        self.bare, self.wt = self.make_bootstrapped_here(task="fix-123", sync_mode="direct", auth_mode="none")
        self.cwd = self.wt
        self.env["FACTKEEP_REMOTE_DISK_FAIL_GIB"] = "0"
        self.env["FACTKEEP_REMOTE_DISK_WARN_GIB"] = "0"
        self.here = ["--here"]

    def run_args(self, *extra: str) -> list:
        return ["run", "--task", "fix-123", "--here", *extra]

    def test_run_dry_run_does_not_execute_and_apply_returns_output(self) -> None:
        marker = self.tmp / "marker"
        code, data, err = self.run_cli_json(self.run_args("--", "/usr/bin/touch", str(marker)))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "planned")
        self.assertFalse(marker.exists())
        self.assertIsNone(data["output"])
        code, data, err = self.run_cli_json(self.run_args("--apply", "--", "/usr/bin/touch", str(marker)))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(marker.exists())
        self.assertEqual(data["status"], "finished")
        self.assertEqual(data["exit_code"], 0)
        code, data, err = self.run_cli_json(self.run_args("--apply", "--", "/bin/echo", "hello world"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["output"], "hello world\n")
        self.assertFalse(data["truncated"])
        self.assertEqual(data["argv"], ["/bin/echo", "hello world"])
        self.assertIn("hello world", self.run_cli(self.run_args("--apply", "--", "/bin/echo", "hello world"))[1])

    def test_run_uses_explicit_argv_without_shell_interpolation(self) -> None:
        marker = self.tmp / "pwned"
        payload = "$(touch %s)" % marker
        code, data, err = self.run_cli_json(self.run_args("--apply", "--", "/bin/echo", payload, "a b", "it's"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertFalse(marker.exists())
        self.assertIn(payload, data["output"])
        self.assertIn("a b", data["output"])
        self.assertIn("it's", data["output"])

    def test_run_nonzero_exit_is_failure_with_output(self) -> None:
        code, data, err = self.run_cli_json(self.run_args("--apply", "--", "/bin/sh", "-c", "echo nope; exit 3"))
        self.assertEqual(code, 1)
        self.assertEqual(data["exit_code"], 3)
        self.assertEqual(data["output"], "nope\n")
        self.assertEqual(data["status"], "finished")

    def test_run_output_tail_is_bounded(self) -> None:
        script = 'i=0; while [ "$i" -lt 2500 ]; do echo 0123456789; i=$((i+1)); done'
        code, data, err = self.run_cli_json(self.run_args("--apply", "--", "/bin/sh", "-c", script))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["truncated"])
        self.assertGreater(data["output_bytes"], 20000)
        self.assertLessEqual(len(data["output"]), 20000)
        self.assertTrue(data["output"].endswith("0123456789\n"))

    def test_run_timeout(self) -> None:
        code, data, err = self.run_cli_json(self.run_args("--apply", "--timeout-s", "1", "--", "/bin/sleep", "5"))
        self.assertEqual(code, 1)
        self.assertTrue(data["timed_out"])
        self.assertEqual(data["exit_code"], 124)
        self.assertEqual(data["status"], "finished")

    def test_run_detach_uses_tmux_and_never_interpolates(self) -> None:
        code, data, err = self.run_cli_json(self.run_args("--apply", "--detach", "--", "/bin/echo", "hi there"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "detached")
        self.assertEqual(data["session"], "fk-build-1-fix-123-run")
        new_sessions = [call for call in self.tmux_invocations() if call and call[0] == "new-session"]
        self.assertEqual(len(new_sessions), 1)
        call = new_sessions[0]
        self.assertIn("-s", call)
        self.assertIn("fk-build-1-fix-123-run", call)
        self.assertIn("-c", call)
        self.assertIn(str(self.wt), call)
        self.assertIn("FK_ARG_0=/bin/echo", call)
        self.assertIn("FK_ARG_1=hi there", call)
        command = call[-1]
        self.assertTrue(command.startswith("exec "), command)
        self.assertNotIn("hi there", command)  # argv travels via environment, not the shell line
        # Dry-run detach creates no session.
        self.tmux_state.joinpath("fk-build-1-fix-123-run.json").unlink()
        code, data, err = self.run_cli_json(self.run_args("--detach", "--", "/bin/echo", "dry"))
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "planned")
        self.assertFalse((self.tmux_state / "fk-build-1-fix-123-run.json").exists())


    def test_run_script_includes_node24_detection_and_node_bin(self) -> None:
        from factkeep_remote.remote_scripts import NODE_DETECT, run_script as build_run_script

        script = build_run_script(
            git_dir="~/Projects/factkeep.git",
            worktree_root="~/Projects/factkeep-wt",
            task="fix-123",
            argv=["node", "-v"],
            detach=False,
            timeout_s=0,
            apply=True,
            machine_id="build-1",
            disk_fail_kib=0,
            disk_warn_kib=0,
            node_bin="~/node24/bin/node",
        )
        self.assertIn("NODE_CFG='~/node24/bin/node'", script)
        self.assertIn(NODE_DETECT, script)
        self.assertLess(script.index("NODE_CFG="), script.index("ARGV="))
        self.assertIn('export PATH="$MANAGED_PNPM_BIN:$NODE_DIR:$PATH"', script)
        self.assertIn("v24.*", script)

    def test_run_here_prefers_nvm_node24_over_path_node18(self) -> None:
        old_bin = self.tmp / "old-node"
        make_fake_tool(old_bin, "node", 'if [ "$1" = "--version" ] || [ "$1" = "-v" ]; then echo v18.19.1; else echo "$@"; fi')
        nvm_bin = self.home / ".nvm" / "versions" / "node" / "v24.24.0" / "bin"
        make_fake_tool(nvm_bin, "node", 'if [ "$1" = "--version" ] || [ "$1" = "-v" ]; then echo v24.24.0; else echo "$@"; fi')
        make_fake_tool(nvm_bin, "pnpm", "echo 12.28.0")
        self.env["PATH"] = str(old_bin) + os.pathsep + self.env["PATH"]
        self.env.pop("FACTKEEP_REMOTE_BUILD_1_NODE_BIN", None)
        code, data, err = self.run_cli_json(self.run_args("--apply", "--", "/bin/sh", "-c", "command -v node; node -v; pnpm -v"))
        self.assertEqual(code, 0, err + json.dumps(data))
        lines = data["output"].splitlines()
        self.assertEqual(len(lines), 3, data["output"])
        self.assertEqual(lines[0], str(nvm_bin / "node"))
        self.assertEqual(lines[1], "v24.24.0")
        self.assertEqual(lines[2], "12.28.0")
        self.assertNotIn("v18.19.1", data["output"])

    def test_run_machine_mode_honors_configured_node_bin(self) -> None:
        old_bin = self.tmp / "old-node"
        make_fake_tool(old_bin, "node", 'if [ "$1" = "--version" ] || [ "$1" = "-v" ]; then echo v18.19.1; else echo "$@"; fi')
        configured_bin = self.tmp / "configured-node" / "bin"
        make_fake_tool(configured_bin, "node", 'if [ "$1" = "--version" ] || [ "$1" = "-v" ]; then echo v24.24.0; else echo "$@"; fi')
        make_fake_tool(configured_bin, "pnpm", "echo 12.28.0")
        self.env["PATH"] = str(old_bin) + os.pathsep + self.env["PATH"]
        self.env.pop("FACTKEEP_REMOTE_BUILD_1_NODE_BIN", None)
        write_file(
            self.repo / ".env",
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\n"
            "FACTKEEP_REMOTE_BUILD_1_NODE_BIN=%s\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n" % configured_bin,
        )
        code, data, err = self.run_cli_json(
            ["run", "--task", "fix-123", "--machine", "build-1", "--apply", "--", "/bin/sh", "-c", "command -v node; node -v; pnpm -v"]
        )
        self.assertEqual(code, 0, err + json.dumps(data))
        lines = data["output"].splitlines()
        self.assertEqual(len(lines), 3, data["output"])
        self.assertEqual(lines[0], str(configured_bin / "node"))
        self.assertEqual(lines[1], "v24.24.0")
        self.assertEqual(lines[2], "12.28.0")
        self.assertNotIn("v18.19.1", data["output"])


class AgentTests(RemoteTestCase):
    def setUp(self) -> None:
        super().setUp()
        self.add_fake_tools()
        self.bare, self.wt = self.make_bootstrapped_here(task="fix-123", sync_mode="direct", auth_mode="none")
        self.cwd = self.wt
        self.env["FACTKEEP_REMOTE_DISK_FAIL_GIB"] = "0"
        self.env["FACTKEEP_REMOTE_DISK_WARN_GIB"] = "0"

    def test_agent_start_claude_dry_run_apply_and_existing_session_refusal(self) -> None:
        argv = ["agent", "start", "--task", "fix-123", "--here", "--agent", "claude"]
        code, data, err = self.run_cli_json(argv)
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "planned")
        self.assertEqual(data["session"], "fk-build-1-fix-123")
        self.assertFalse((self.tmux_state / "fk-build-1-fix-123.json").exists())
        code, data, err = self.run_cli_json(argv + ["--apply", "--prompt", "please fix it"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "started")
        self.assertEqual(data["agent"], "claude")
        self.assertIsNone(data["log"])
        new_sessions = [call for call in self.tmux_invocations() if call and call[0] == "new-session"]
        self.assertEqual(len(new_sessions), 1)
        call = new_sessions[0]
        self.assertIn("fk-build-1-fix-123", call)
        self.assertIn("PROMPT=please fix it", call)
        command = call[-1]
        self.assertIn("claude", command)
        self.assertIn("--name", command)
        self.assertIn("fix-123", command)
        self.assertNotIn("--bare", command)
        self.assertNotIn("--dangerously-skip-permissions", command)
        # Existing session is refused.
        code, data, err = self.run_cli_json(argv + ["--apply"])
        self.assertEqual(code, 1)
        self.assertIn("already exists", data["error"])
        # Missing worktree is refused.
        code, data, err = self.run_cli_json(["agent", "start", "--task", "missing", "--here", "--agent", "claude", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("no worktree", json.dumps(data))

    def test_agent_start_dsh_prompt_file_log_and_logs(self) -> None:
        argv = ["agent", "start", "--task", "fix-123", "--here", "--agent", "dsh"]
        code, data, err = self.run_cli_json(argv + ["--apply"])
        self.assertEqual(code, 2)
        self.assertIn("prompt", json.dumps(data) + err)
        prompt_file = self.tmp / "prompt.txt"
        write_file(prompt_file, "Find the bug\nand say 'hi' $(x)\n")
        code, data, err = self.run_cli_json(argv + ["--apply", "--prompt-file", str(prompt_file)])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["agent"], "dsh")
        self.assertEqual(data["log"], "~/.local/state/factkeep/remote-dev/logs/build-1/fix-123.log")
        new_sessions = [call for call in self.tmux_invocations() if call and call[0] == "new-session"]
        call = new_sessions[-1]
        self.assertIn("PROMPT=Find the bug\nand say 'hi' $(x)\n", call)
        command = call[-1]
        self.assertIn("--profile headless", command)
        self.assertIn("--json", command)
        self.assertIn(">>", command)
        self.assertNotIn("Find the bug", command)  # prompt via environment, not interpolated
        log = self.home / ".local/state/factkeep/remote-dev/logs/build-1/fix-123.log"
        self.assertTrue(log.is_file())
        write_file(log, "line one\nline two\n")
        code, data, err = self.run_cli_json(["agent", "logs", "--task", "fix-123", "--here"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["exists"])
        self.assertEqual(data["content"], "line one\nline two\n")
        self.assertEqual(data["log"], "~/.local/state/factkeep/remote-dev/logs/build-1/fix-123.log")
        # Missing log -> clear failure.
        code, data, err = self.run_cli_json(["agent", "logs", "--task", "other", "--here"])
        self.assertEqual(code, 1)
        self.assertIn("no log", data["error"])
        # --follow streams and cannot combine with --json.
        code, out, err = self.run_cli(["agent", "logs", "--task", "fix-123", "--here", "--follow", "--json"])
        self.assertEqual(code, 2)

    def test_agent_list_attach_print_and_missing_agent(self) -> None:
        for name in ("fk-build-1-fix-123", "fk-build-2-other", "other-session"):
            (self.tmux_state / (name + ".json")).write_text(json.dumps({"name": name, "created": 1, "attached": 0, "argv": []}))
        code, data, err = self.run_cli_json(["agent", "list", "--here"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual([s["name"] for s in data["sessions"]], ["fk-build-1-fix-123", "fk-build-2-other"])
        # attach --print never connects and prints the alias command on the laptop.
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=%s\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n" % ADDR1)
        code, out, err = self.run_cli(["agent", "attach", "--task", "fix-123", "--machine", "build-1", "--print"])
        self.assertEqual(code, 0, err)
        self.assertEqual(out.strip(), "ssh -t build-1 tmux attach -t fk-build-1-fix-123")
        code, data, err = self.run_cli_json(["agent", "attach", "--task", "fix-123", "--machine", "build-1", "--print"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["command_line"], "ssh -t build-1 tmux attach -t fk-build-1-fix-123")
        code, out, err = self.run_cli(["agent", "attach", "--task", "fix-123", "--here", "--print"])
        self.assertEqual(code, 0, err)
        self.assertEqual(out.strip(), "tmux attach -t fk-build-1-fix-123")
        code, out, err = self.run_cli(["agent", "attach", "--task", "fix-123", "--here", "--json"])
        self.assertEqual(code, 2)
        # Missing agent binary is a clear refusal (use a task with no existing session).
        (self.tmux_state / "fk-build-1-fix-123.json").unlink()
        self.remove_tool("claude")
        self.use_minimal_path()
        code, data, err = self.run_cli_json(["agent", "start", "--task", "fix-123", "--here", "--agent", "claude", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("not found", data["error"])


if __name__ == "__main__":
    unittest.main()
