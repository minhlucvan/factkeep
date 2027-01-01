"""Tests for status, auto-selection and bootstrap (direct, GitHub, forward-agent, guards)."""

from __future__ import annotations

import json
import os
import shutil
import unittest
from pathlib import Path

from support import RemoteTestCase, commit_file, git_text, init_repo, run_git, write_file

ADDR1 = "owner@build-1.example.invalid"
ADDR2 = "owner@build-2.example.invalid"


class StatusTests(RemoteTestCase):
    def prepare(self, *, sync_mode: str = "github", auth_mode: str = "id_gh", key: bool = True, relative: str = "Projects/factkeep.git") -> Path:
        self.add_fake_tools()
        self.make_local_repo()
        bare = self.make_remote_bare(with_main=True, relative=relative)
        self.configure_remote_repo(bare, sync_mode=sync_mode, auth_mode=auth_mode)
        self.add_remote_worktree(bare, "fix-123", write=False)
        if key:
            key_path = self.home / ".ssh" / "id_gh"
            key_path.write_text("SECRET-KEY-MATERIAL-DO-NOT-PRINT\n")
            key_path.chmod(0o600)
        self.standard_env()
        return bare

    def test_status_machine_json_fields_and_no_key_material(self) -> None:
        self.prepare()
        code, out, err = self.run_cli(["--json", "status", "--machine", "build-1"])
        self.assertEqual(code, 0, err)
        self.assertNotIn("SECRET-KEY-MATERIAL", out)
        data = json.loads(out)
        self.assertEqual(data["machine"], "build-1")
        self.assertEqual(data["selected"], "explicit")
        self.assertEqual(data["mode"], "machine")
        self.assertEqual(data["address"], ADDR1)
        self.assertEqual(data["host"]["user"], "owner")
        self.assertTrue(data["host"]["os"])
        self.assertIsNotNone(data["disk"]["free_gib"])
        self.assertEqual(data["tools"]["tmux"]["version"], "tmux 3.4")
        self.assertEqual(data["tools"]["node24"]["version"], "v24.24.0")
        self.assertEqual(data["tools"]["pnpm"]["version"], "12.28.0")
        self.assertTrue(data["tools"]["pnpm"]["pinned"])
        self.assertEqual(data["tools"]["cargo"]["version"], "cargo 1.99.0 (fake)")
        self.assertEqual(data["tools"]["rg"]["version"], "ripgrep 14.1.0 (fake)")
        self.assertTrue(data["key"]["present"])
        self.assertEqual(data["key"]["mode"], "600")
        self.assertEqual(data["github"]["expected_login"], "owner")
        self.assertEqual(data["github"]["login"], "owner")
        self.assertTrue(data["github"]["matches"])
        self.assertTrue(data["github"]["checked"])
        self.assertIsNone(data["github"]["error"])
        self.assertEqual(data["repo"]["path"], "~/Projects/factkeep.git")
        self.assertTrue(data["repo"]["exists"])
        self.assertTrue(data["repo"]["bare"])
        self.assertEqual(data["repo"]["origin"], "git@github.com:owner/factkeep.git")
        self.assertEqual(data["repo"]["sync_mode"], "github")
        self.assertEqual(data["repo"]["auth_mode"], "id_gh")
        self.assertEqual(data["repo"]["remote_id"], "build-1")
        self.assertEqual(data["repo"]["github_login"], "owner")
        self.assertEqual([w["branch"] for w in data["worktrees"]], ["rd/build-1/fix-123"])
        self.assertEqual(data["sync_mode"], "github")
        self.assertEqual(data["auth_mode"], "id_gh")
        # Text output never prints the key material and shows the chosen machine first.
        code, text, err = self.run_cli(["status"])
        self.assertEqual(code, 0, err)
        self.assertNotIn("SECRET-KEY-MATERIAL", text)
        self.assertTrue(text.startswith("machine: build-1 (selected: auto)"), text[:200])
        self.assertIn("tmux=tmux 3.4", text)
        self.assertIn("github:", text)
        self.assertIn("repo: ~/Projects/factkeep.git", text)

    def test_status_tmux_version_uses_dash_v(self) -> None:
        self.prepare()
        # Fake tmux only answers -V; --version would produce empty output and show "present".
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=%s\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n" % ADDR1
        )
        code, text, err = self.run_cli(["status", "--machine", "build-1"])
        self.assertEqual(code, 0, err)
        self.assertIn("tmux=tmux 3.4", text)
        tmux_calls = [entry for entry in self.tmux_invocations()]
        self.assertTrue(any(call[:1] == ["-V"] for call in tmux_calls), tmux_calls)

    def test_status_warnings_identity_mismatch_disk_and_missing_key(self) -> None:
        self.prepare(key=False)
        self.env["FAKE_GITHUB_LOGIN"] = "someone-else"
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=%s\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=999999\nFACTKEEP_REMOTE_DISK_WARN_GIB=999999\n" % ADDR1
        )
        code, data, err = self.run_cli_json(["status", "--machine", "build-1"])
        self.assertEqual(code, 0, err)
        self.assertFalse(data["key"]["present"])
        self.assertEqual(data["disk"]["guard"], "fail")
        warnings = "\n".join(data["warnings"])
        self.assertIn("disk free", warnings)
        self.assertIn("id_gh is missing", warnings)
        self.assertIn("fail threshold", warnings)
        # With a key and a mismatching login, status reports the mismatch.
        key = self.home / ".ssh" / "id_gh"
        key.write_text("x\n")
        key.chmod(0o600)
        code, data, err = self.run_cli_json(["status", "--machine", "build-1"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["github"]["login"], "someone-else")
        self.assertFalse(data["github"]["matches"])
        self.assertTrue(any("mismatch" in w for w in data["warnings"]))

    def test_auto_selection_default_first_healthy_and_unreachable(self) -> None:
        self.add_fake_tools()
        self.make_local_repo()
        bare1 = self.make_remote_bare(relative="m1/factkeep.git")
        bare2 = self.make_remote_bare(relative="m2/factkeep.git")
        self.configure_remote_repo(bare1, machine="build-1", auth_mode="id_gh")
        self.configure_remote_repo(bare2, machine="build-2", auth_mode="id_gh")
        key = self.home / ".ssh" / "id_gh"
        key.write_text("x\n")
        key.chmod(0o600)
        extra = (
            "FACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/m1/factkeep.git\n"
            "FACTKEEP_REMOTE_BUILD_2_GIT_DIR=~/m2/factkeep.git\n"
        )
        base = (
            "FACTKEEP_REMOTE_MACHINES=build-1=%s,build-2=%s\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n" % (ADDR1, ADDR2)
        ) + extra
        # Default set and reachable -> auto picks the default.
        self.write_env(base + "FACTKEEP_REMOTE_DEFAULT=build-1\n")
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual(code, 0, err)
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "auto"))
        # First healthy: no default, build-1 unreachable, build-2 reachable -> build-2.
        self.write_env(base)
        self.set_reachable(ADDR2)
        code, text, err = self.run_cli(["status"])
        self.assertEqual(code, 0, err)
        self.assertTrue(text.startswith("machine: build-2 (selected: auto)"), text[:200])
        code, data, err = self.run_cli_json(["status"])
        self.assertEqual((data["machine"], data["selected"]), ("build-2", "auto"))
        # Explicit unreachable fails; it is never silently switched to build-2.
        code, out, err = self.run_cli(["status", "--machine", "build-1"])
        self.assertEqual(code, 1)
        self.assertIn("did not answer", err)
        self.assertNotIn("build-2", err)
        # Configured default unreachable also fails, without falling back to build-2.
        self.write_env(base + "FACTKEEP_REMOTE_DEFAULT=build-1\n")
        code, out, err = self.run_cli(["status"])
        self.assertEqual(code, 1)
        self.assertIn("default machine 'build-1'", err)
        # All unreachable -> fail with the tried IDs and a next step.
        self.write_env(base)
        self.set_reachable("none")
        code, out, err = self.run_cli(["status"])
        self.assertEqual(code, 1)
        self.assertIn("tried: build-1, build-2", err)
        self.assertIn("next:", err)
        # The reachability probe argv is the read-only BatchMode probe.
        probes = [argv for argv in self.ssh_invocations() if argv and argv[-1] == "true"]
        self.assertTrue(probes)
        for argv in probes:
            self.assertIn("BatchMode=yes", argv)
            self.assertIn("ConnectTimeout=5", argv)
            self.assertIn(argv[-2], (ADDR1, ADDR2))

    def test_status_here_and_mode_errors(self) -> None:
        self.add_fake_tools()
        bare, wt = self.make_bootstrapped_here(task="fix-123")
        code, data, err = self.run_cli_json(["status", "--here"], cwd=wt)
        self.assertEqual(code, 0, err)
        self.assertEqual((data["machine"], data["selected"], data["mode"]), ("build-1", "here", "here"))
        self.assertEqual(data["repo"]["path"], "~/Projects/factkeep.git")
        self.assertEqual(data["key"]["path"], "~/.ssh/id_gh")
        self.assertEqual([w["path"] for w in data["worktrees"]], ["~/Projects/factkeep-wt/fix-123"])
        # Outside a checkout -> clear failure.
        code, out, err = self.run_cli(["status", "--here"], cwd=self.tmp)
        self.assertEqual(code, 1)
        self.assertIn("not inside a git checkout", err)
        # A checkout without factkeep.remoteId -> clear failure.
        plain = self.tmp / "plain"
        init_repo(plain, files={"README.md": "# plain\n"})
        code, out, err = self.run_cli(["status", "--here"], cwd=plain)
        self.assertEqual(code, 1)
        self.assertIn("factkeep.remoteId", err)
        # --env-file with --here is a usage error.
        code, out, err = self.run_cli(["status", "--here", "--env-file", str(self.repo / ".env")], cwd=wt)
        self.assertEqual(code, 2)
        self.assertIn("not used with --here", err)


class BootstrapTests(RemoteTestCase):
    def local_fixture(self) -> Path:
        self.add_fake_tools()
        self.make_local_repo()
        self.standard_env()
        return self.home / "Projects" / "factkeep.git"

    def test_direct_dry_run_plans_without_mutating(self) -> None:
        remote_bare = self.local_fixture()
        self.set_git_remote(remote_bare)
        code, out, err = self.run_cli(["bootstrap", "--machine", "build-1", "--from-local"])
        self.assertEqual(code, 0, err + out)
        self.assertFalse(remote_bare.exists())
        self.assertFalse((self.home / ".config").exists())
        self.assertFalse((self.home / ".ssh" / "config").exists())
        self.assertIn("init bare repository", out)
        self.assertIn("local direct push", out)
        self.assertIn("dry run", out)
        self.assertEqual(self.tool_invocations("ssh-agent"), [])
        self.assertEqual(self.tool_invocations("ssh-add"), [])

    def test_direct_apply_config_refs_and_idempotence(self) -> None:
        remote_bare = self.local_fixture()
        self.set_git_remote(remote_bare)
        local_sha = git_text(self.repo, ["rev-parse", "HEAD"])
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["ok"])
        self.assertEqual((data["sync_mode"], data["auth_mode"]), ("direct", "none"))
        self.assertEqual(data["direct"]["base"], "main")
        self.assertEqual(data["direct"]["sha"], local_sha)
        self.assertIn("initialized bare repository at ~/Projects/factkeep.git", data["applied"])
        self.assertTrue(any("verified refs/heads/main" in item for item in data["applied"]))
        self.assertEqual(data["blockers"], [])
        self.assertIn("no id_gh on the remote", "\n".join(data["warnings"]))
        self.assertIn("SSH alias sync", " ".join(step["step"] for step in data["plan"]))
        # Repo config and refs were created exactly as specified.
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.syncMode"]), "direct")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.authMode"]), "none")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.remoteId"]), "build-1")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.githubLogin"]), "owner")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.baseBranch"]), "main")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.worktreeRoot"]), "~/Projects/factkeep-wt")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "user.name"]), "Owner Name")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "user.email"]), "owner@example.invalid")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "remote.origin.fetch"]), "+refs/heads/*:refs/remotes/origin/*")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "remote.origin.url"]), "git@github.com:owner/factkeep.git")
        core = run_git(remote_bare, ["config", "--get", "core.sshCommand"], check=False)
        self.assertNotEqual(core.returncode, 0)
        self.assertEqual(git_text(remote_bare, ["rev-parse", "refs/heads/main"]), local_sha)
        self.assertEqual(git_text(remote_bare, ["rev-parse", "refs/remotes/origin/main"]), local_sha)
        # Alias was synced and is configured.
        self.assertIn("Host build-1", (self.home / ".config/factkeep/remote-dev/ssh_config").read_text())
        self.assertIn("Include ~/.config/factkeep/remote-dev/ssh_config", (self.home / ".ssh/config").read_text())
        # Idempotent second run: no alias/config changes; refs still there.
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["alias"]["changes"], [])
        self.assertFalse(any(step["step"] == "config factkeep.remoteId" and step["status"] == "apply" for step in data["plan"]))
        self.assertTrue(any(step["step"] == "config factkeep.remoteId" and step["status"] == "already" for step in data["plan"]))
        self.assertTrue(any("verified refs/heads/main" in item for item in data["applied"]))
        self.assertEqual(git_text(remote_bare, ["rev-parse", "refs/heads/main"]), local_sha)
        self.assertEqual(len(self.tool_invocations("ssh-add")), 0)

    def test_direct_base_follows_pushed_branch_and_respects_base_and_commit(self) -> None:
        remote_bare = self.local_fixture()
        run_git(self.repo, ["checkout", "-q", "-b", "remote-dev"])
        sha = git_text(self.repo, ["rev-parse", "HEAD"])
        self.set_git_remote(remote_bare)
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["direct"]["ref"], data["direct"]["base"]), ("remote-dev", "remote-dev"))
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.baseBranch"]), "remote-dev")
        self.assertEqual(git_text(remote_bare, ["rev-parse", "refs/heads/remote-dev"]), sha)
        self.assertEqual(git_text(remote_bare, ["rev-parse", "refs/remotes/origin/remote-dev"]), sha)
        missing = run_git(remote_bare, ["rev-parse", "--verify", "refs/heads/main"], check=False)
        self.assertNotEqual(missing.returncode, 0)
        # worktree create default uses the recorded base, not the configured default main.
        code, data, err = self.run_cli_json(["worktree", "create", "--task", "t1", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["from_ref"], "origin/remote-dev")
        # Explicit --base keeps that branch even when a branch ref is pushed.
        remote2 = self.home / "Projects" / "other.git"
        self.set_git_remote(remote2)
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=%s\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n"
            "FACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/Projects/other.git\n" % ADDR1
        )
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--base", "trunk", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["direct"]["base"], "trunk")
        self.assertEqual(git_text(remote2, ["rev-parse", "refs/heads/trunk"]), sha)
        # A commit SHA ref keeps the configured base.
        remote3 = self.home / "Projects" / "third.git"
        self.set_git_remote(remote3)
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=%s\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n"
            "FACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/Projects/third.git\n" % ADDR1
        )
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--ref", sha, "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["direct"]["ref"], data["direct"]["base"]), (sha, "main"))
        self.assertEqual(git_text(remote3, ["rev-parse", "refs/heads/main"]), sha)

    def test_forward_agent_direct_bootstrap_adds_a_skips_key_and_records_mode(self) -> None:
        remote_bare = self.local_fixture()
        self.set_git_remote(remote_bare)
        code, data, err = self.run_cli_json(
            ["bootstrap", "--machine", "build-1", "--from-local", "--forward-agent", "--apply"]
        )
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["sync_mode"], data["auth_mode"]), ("direct", "forward"))
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.authMode"]), "forward")
        core = run_git(remote_bare, ["config", "--get", "core.sshCommand"], check=False)
        self.assertNotEqual(core.returncode, 0)
        self.assertFalse((self.home / ".ssh" / "id_gh").exists())
        self.assertEqual(self.tool_invocations("ssh-agent"), [])
        self.assertEqual(self.tool_invocations("ssh-add"), [])
        transport_calls = [argv for argv in self.ssh_invocations() if "bash" in argv]
        self.assertTrue(transport_calls)
        for argv in transport_calls:
            self.assertIn("-A", argv, argv)
        self.assertIn("temporary GitHub access", "\n".join(data["warnings"]))
        # The remote origin and fetch refspec are still recorded for later GitHub use.
        self.assertEqual(git_text(remote_bare, ["config", "--get", "remote.origin.url"]), "git@github.com:owner/factkeep.git")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "remote.origin.fetch"]), "+refs/heads/*:refs/remotes/origin/*")

    def test_github_bootstrap_apply_pins_id_gh_and_fetches(self) -> None:
        self.add_fake_tools()
        self.make_local_repo()
        self.standard_env()
        key = self.home / ".ssh" / "id_gh"
        key.write_text("fake-key-never-read\n")
        key.chmod(0o600)
        mirror = self.tmp / "mirror.git"
        init_repo(mirror, bare=True)
        seed = self.tmp / "mirror-seed"
        init_repo(seed, files={"README.md": "# mirror\n"})
        run_git(seed, ["remote", "add", "origin", str(mirror)])
        run_git(seed, ["push", "-q", "origin", "HEAD:refs/heads/main"])
        main_sha = git_text(seed, ["rev-parse", "HEAD"])
        self.set_git_remote(mirror)
        remote_bare = self.home / "Projects" / "factkeep.git"
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual((data["sync_mode"], data["auth_mode"]), ("github", "id_gh"))
        self.assertEqual(git_text(remote_bare, ["config", "--get", "core.sshCommand"]), 'ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -o BatchMode=yes')
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.authMode"]), "id_gh")
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.syncMode"]), "github")
        self.assertEqual(git_text(remote_bare, ["rev-parse", "refs/remotes/origin/main"]), main_sha)
        self.assertTrue(any("fetched origin" in item for item in data["applied"]))
        self.assertTrue(any("verified refs/remotes/origin/main" in item for item in data["applied"]))
        self.assertEqual(data["blockers"], [])
        # Idempotent second run keeps config and succeeds.
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["alias"]["changes"], [])
        self.assertTrue(any(step["step"] == "core.sshCommand" and step["status"] == "already" for step in data["plan"]))

    def test_github_bootstrap_requires_key_and_matching_login(self) -> None:
        remote_bare = self.local_fixture()
        mirror = self.tmp / "mirror.git"
        init_repo(mirror, bare=True)
        self.set_git_remote(mirror)
        # Missing key -> blocker, no remote repo created.
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertTrue(data.get("blockers"))
        self.assertIn("id_gh", "\n".join(data["blockers"]))
        self.assertFalse(remote_bare.exists())
        # Key present but wrong login -> blocker.
        key = self.home / ".ssh" / "id_gh"
        key.write_text("x\n")
        key.chmod(0o600)
        self.env["FAKE_GITHUB_LOGIN"] = "someone-else"
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("mismatch", "\n".join(data["blockers"]).lower())
        self.assertFalse(remote_bare.exists())

    def test_disk_guard_and_alias_conflict_block_apply(self) -> None:
        remote_bare = self.local_fixture()
        self.set_git_remote(remote_bare)
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=%s\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=999999\nFACTKEEP_REMOTE_DISK_WARN_GIB=999999\n" % ADDR1
        )
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("disk guard", "\n".join(data["blockers"]))
        self.assertFalse(remote_bare.exists())
        # Alias conflict blocks before any remote work and leaves the user's alias alone.
        original = "Host build-1\n    HostName elsewhere.example.invalid\n    User other\n"
        write_file(self.home / ".ssh" / "config", original)
        self.standard_env()
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--apply"])
        self.assertEqual(code, 1)
        self.assertTrue(any("conflict" in b for b in data["blockers"]))
        self.assertFalse(remote_bare.exists())
        self.assertEqual((self.home / ".ssh" / "config").read_text(), original)

    def test_missing_node_is_a_blocker(self) -> None:
        remote_bare = self.local_fixture()
        self.set_git_remote(remote_bare)
        # Missing Node 24 -> blocker. Remove fake node/pnpm and use a PATH without Node.
        if Path("/usr/bin/node").exists() or Path("/usr/local/bin/node").exists():
            self.skipTest("a system Node is present, so missing Node cannot be simulated portably")
        self.remove_tool("node")
        self.remove_tool("pnpm")
        self.use_minimal_path()
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local"])
        self.assertEqual(code, 1)
        self.assertIn("Node 24", "\n".join(data["blockers"]))
        self.assertFalse(remote_bare.exists())

    def test_pnpm_missing_is_planned_and_installed_from_fake_npm(self) -> None:
        self.add_fake_tools(pnpm=False)
        self.make_local_repo()
        self.use_minimal_path()
        node_dir = self.tmp / "fake-node"
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=%s\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n"
            "FACTKEEP_REMOTE_BUILD_1_NODE_BIN=%s\n" % (ADDR1, node_dir)
        )
        remote_bare = self.home / "Projects" / "factkeep.git"
        self.set_git_remote(remote_bare)
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(any(step["step"] == "install pnpm 12.28.0 under Node 24" and step["status"] == "apply" for step in data["plan"]))
        self.assertFalse((node_dir / "pnpm").exists())
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue((node_dir / "pnpm").exists())
        self.assertTrue(any("installed pnpm 12.28.0" in item for item in data["applied"]))
        self.assertEqual(git_text(remote_bare, ["config", "--get", "factkeep.syncMode"]), "direct")

    def test_install_rust_only_with_flag_plan(self) -> None:
        remote_bare = self.local_fixture()
        self.set_git_remote(remote_bare)
        self.remove_tool("cargo")
        self.remove_tool("rustc")
        self.remove_tool("rustup")
        self.use_minimal_path()
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertIn("Rust/cargo is missing", "\n".join(data["warnings"]))
        self.assertFalse(any("rustup" in step["step"] for step in data["plan"]))
        code, data, err = self.run_cli_json(["bootstrap", "--machine", "build-1", "--from-local", "--install-rust"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(any("install rustup (user space)" in step["step"] for step in data["plan"]))

    def test_bootstrap_auto_selects_and_prints_machine(self) -> None:
        remote_bare = self.local_fixture()
        self.set_git_remote(remote_bare)
        code, out, err = self.run_cli(["bootstrap", "--from-local"])
        self.assertEqual(code, 0, err + out)
        self.assertTrue(out.startswith("machine: build-1 (selected: auto)"), out[:200])
        code, data, err = self.run_cli_json(["bootstrap", "--from-local"])
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "auto"))


if __name__ == "__main__":
    unittest.main()
