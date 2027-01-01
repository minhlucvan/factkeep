"""Tests for .env parsing/precedence/validation and value/path/argv validation."""

from __future__ import annotations

import json
import re
import unittest
from pathlib import Path

from support import RemoteTestCase, write_file

from factkeep_remote.common import (
    CliError,
    UsageError,
    q,
    redact_url,
    validate_address,
    validate_branch,
    validate_machine_id,
    validate_ref,
    validate_remote_path,
    validate_task,
)
from factkeep_remote.config import load_config, parse_env_file, parse_slug_from_url
from factkeep_remote.localgit import scp_like_url
from factkeep_remote.remote_scripts import core_ssh_command_for, push_apply_script, push_preflight_script, worktree_create_script


class ConfigTests(RemoteTestCase):
    def test_list_inline_and_bare_addresses(self) -> None:
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid, build-2\n"
            "FACTKEEP_REMOTE_BUILD_2_ADDRESS=owner@build-2.example.invalid\n"
            "FACTKEEP_REMOTE_DEFAULT=build-2\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
        )
        code, data, err = self.run_cli_json(["machines", "list", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual([m["id"] for m in data["machines"]], ["build-1", "build-2"])
        self.assertEqual(data["machines"][0]["address"], "owner@build-1.example.invalid")
        self.assertEqual(data["machines"][1]["address"], "owner@build-2.example.invalid")
        self.assertEqual(data["default"], "build-2")
        self.assertTrue(data["machines"][1]["default"])
        self.assertEqual(data["base_branch"], "main")
        self.assertEqual(data["repo_slug"], "owner/factkeep")

    def test_whitespace_around_entries_and_inline_at(self) -> None:
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=  build-1 = owner@build-1.example.invalid , build-2=owner@build-2.example.invalid  \n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
        )
        code, data, err = self.run_cli_json(["machines", "list", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual([m["id"] for m in data["machines"]], ["build-1", "build-2"])
        self.assertEqual(data["machines"][0]["address"], "owner@build-1.example.invalid")

    def test_duplicate_ids_are_errors(self) -> None:
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-1\n")
        code, out, err = self.run_cli(["machines", "list"])
        self.assertEqual(code, 1)
        self.assertIn("more than once", err)
        self.assertNotIn("owner@build-1.example.invalid", err)

    def test_empty_entry_is_an_error(self) -> None:
        for machines in ("build-1=owner@build-1.example.invalid,", ",build-1=owner@build-1.example.invalid", " , "):
            self.write_env("FACTKEEP_REMOTE_MACHINES=%s\n" % machines)
            code, out, err = self.run_cli(["machines", "list"])
            self.assertEqual(code, 1, machines)
            self.assertIn("empty", err.lower())

    def test_bare_entry_requires_address(self) -> None:
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-2\n")
        code, out, err = self.run_cli(["machines", "list"])
        self.assertEqual(code, 1)
        self.assertIn("no address", err)
        self.assertIn("FACTKEEP_REMOTE_BUILD_2_ADDRESS", err)

    def test_invalid_id_address_default_and_agent(self) -> None:
        cases = [
            ("FACTKEEP_REMOTE_MACHINES=Build_1=owner@build-1.example.invalid\n", "not a valid ID"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner\n", "not valid"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=-owner@host.example.invalid\n", "starts with"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_DEFAULT=build-9\n", "not in FACTKEEP_REMOTE_MACHINES"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_DEFAULT=\n", "empty"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_BUILD_1_AGENT=codex\n", "not supported"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_BUILD_1_SYNC=both\n", "github"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_BUILD_1_FORWARD_AGENT=maybe\n", "must be 1 or 0"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_BUILD_1_GIT_DIR=relative/path\n", "must be absolute"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/../escape\n", "may not contain"),
            ("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_BUILD_1_AGENT=claude\nFACTKEEP_REMOTE_REPO_SLUG=not-a-slug\n", "not valid"),
        ]
        for text, expected in cases:
            self.write_env(text)
            code, out, err = self.run_cli(["machines", "list"])
            self.assertEqual(code, 1, text)
            self.assertIn(expected, err, text)

    def test_env_file_parsing_quotes_comments_and_export(self) -> None:
        path = self.tmp / "sample.env"
        write_file(
            path,
            "# comment\n"
            "export FACTKEEP_REMOTE_REPO_SLUG=\"owner/factkeep\"\n"
            "FACTKEEP_REMOTE_MACHINES='build-1=owner@build-1.example.invalid'\n"
            "OTHER=value # trailing comment\n"
            "FACTKEEP_REMOTE_BASE_BRANCH=main # comment\n"
            "NOT_A_KEY\n",
        )
        values = parse_env_file(path)
        self.assertEqual(values["FACTKEEP_REMOTE_REPO_SLUG"], "owner/factkeep")
        self.assertEqual(values["FACTKEEP_REMOTE_MACHINES"], "build-1=owner@build-1.example.invalid")
        self.assertEqual(values["FACTKEEP_REMOTE_BASE_BRANCH"], "main")
        self.assertEqual(values["OTHER"], "value")
        self.assertNotIn("NOT_A_KEY", values)

    def test_env_file_flag_and_process_env_precedence(self) -> None:
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_DEFAULT=build-1\n")
        alt = self.tmp / "alt.env"
        write_file(alt, "FACTKEEP_REMOTE_MACHINES=build-2=owner@build-2.example.invalid\nFACTKEEP_REMOTE_DEFAULT=build-2\n")
        code, data, err = self.run_cli_json(["--env-file", str(alt), "machines", "list", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual([m["id"] for m in data["machines"]], ["build-2"])
        self.assertEqual(data["default"], "build-2")
        code, data, err = self.run_cli_json(["machines", "list", "--env-file", str(alt), "--json"])
        self.assertEqual(code, 0, err)
        # Process environment overrides the file's default and machine list.
        self.env["FACTKEEP_REMOTE_DEFAULT"] = "build-1"
        code, data, err = self.run_cli_json(["machines", "list", "--env-file", str(alt), "--json"])
        self.assertEqual(code, 1)  # default build-1 is not in the alt list
        self.assertIn("not in FACTKEEP_REMOTE_MACHINES", self.run_cli(["machines", "list", "--env-file", str(alt)])[2])
        # A process-level machine list replaces the file's list.
        self.env["FACTKEEP_REMOTE_MACHINES"] = "build-3=owner@build-3.example.invalid"
        self.env["FACTKEEP_REMOTE_DEFAULT"] = "build-3"
        code, data, err = self.run_cli_json(["machines", "list", "--env-file", str(alt), "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual([m["id"] for m in data["machines"]], ["build-3"])

    def test_missing_env_is_a_clear_error(self) -> None:
        code, out, err = self.run_cli(["machines", "list"])
        self.assertEqual(code, 1)
        self.assertIn("no .env", err)
        self.assertIn(".env.example", err)

    def test_missing_explicit_env_file_is_an_error(self) -> None:
        code, out, err = self.run_cli(["--env-file", str(self.tmp / "missing.env"), "machines", "list"])
        self.assertEqual(code, 1)
        self.assertIn("does not exist", err)

    def test_sync_and_forward_fields_and_defaults(self) -> None:
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_BUILD_1_SYNC=direct\n"
            "FACTKEEP_REMOTE_BUILD_1_FORWARD_AGENT=1\n"
            "FACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/My Projects@host/factkeep.git\n"
            "FACTKEEP_REMOTE_BUILD_1_WORKTREE_ROOT=~/Work Trees@host/wt\n"
        )
        code, data, err = self.run_cli_json(["machines", "show", "build-1", "--json"])
        self.assertEqual(code, 0, err)
        machine = data["machine"]
        self.assertEqual(machine["sync"], "direct")
        self.assertTrue(machine["forward_agent"])
        self.assertEqual(machine["git_dir"], "~/My Projects@host/factkeep.git")
        self.assertEqual(machine["worktree_root"], "~/Work Trees@host/wt")
        self.assertEqual(machine["key"], "~/.ssh/id_gh")
        self.assertEqual(machine["agent"], "claude")

    def test_repo_slug_derived_from_local_origin(self) -> None:
        self.make_local_repo(origin="https://github.com/owner/factkeep.git")
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\n")
        code, data, err = self.run_cli_json(["machines", "list", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["repo_slug"], "owner/factkeep")
        code, data, err = self.run_cli_json(["machines", "show", "build-1", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["machine"]["github_login"], "owner")

    def test_base_branch_thresholds_and_defaults(self) -> None:
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\n"
            "FACTKEEP_REMOTE_BASE_BRANCH=release\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=7\n"
            "FACTKEEP_REMOTE_DISK_WARN_GIB=9\n"
        )
        config = load_config(self.repo, env=self.env)
        self.assertEqual(config.base_branch, "release")
        self.assertEqual(config.disk_fail_gib, 7)
        self.assertEqual(config.disk_warn_gib, 9)
        self.assertIsNone(config.default)
        self.assertIsNone(config.machines[0].sync)
        self.assertFalse(config.machines[0].forward_agent)

    def test_invalid_thresholds(self) -> None:
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_DISK_FAIL_GIB=bad\n")
        code, out, err = self.run_cli(["machines", "list"])
        self.assertEqual(code, 1)
        self.assertIn("whole number", err)
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_DISK_WARN_GIB=-1\n")
        code, out, err = self.run_cli(["machines", "list"])
        self.assertEqual(code, 1)
        self.assertIn("negative", err)

    def test_unknown_machine_is_a_clear_error(self) -> None:
        self.standard_env()
        code, out, err = self.run_cli(["machines", "show", "build-9"])
        self.assertEqual(code, 1)
        self.assertIn("unknown machine", err)
        self.assertIn("build-1", err)


class ValidationTests(unittest.TestCase):
    def test_machine_ids(self) -> None:
        for good in ("build-1", "a1", "vps-2", "x" * 32):
            self.assertEqual(validate_machine_id(good), good)
        for bad in ("", "a", "Build-1", "build_1", "build.1", "build/1", "-build", "local", "ssh-build", "x" * 33):
            with self.assertRaises(CliError):
                validate_machine_id(bad)

    def test_task_slugs(self) -> None:
        for good in ("a", "0", "fix-123", "a" * 32, "1abc"):
            self.assertEqual(validate_task(good), good)
        for bad in ("", "A", "fix_1", "fix 1", "-fix", "../x", "a" * 33, "fix.1"):
            with self.assertRaises(UsageError):
                validate_task(bad)

    def test_branch_and_ref_names(self) -> None:
        for good in ("main", "rd/build-1/fix-123", "feature/one", "origin/main", "v1.2"):
            self.assertEqual(validate_branch(good), good)
        for bad in ("", "-main", "a..b", "a//b", "a/", "a.lock", "a b", "a:b"):
            with self.assertRaises(UsageError):
                validate_branch(bad)
        self.assertEqual(validate_ref("origin/main", "--from"), "origin/main")
        self.assertEqual(validate_ref("abc123", "--ref"), "abc123")
        for bad in ("-x", "a..b", "a b", "a:b", "a\nb"):
            with self.assertRaises(UsageError):
                validate_ref(bad)

    def test_remote_paths_allow_at_and_space_and_reject_danger(self) -> None:
        for good in ("~/Projects/factkeep.git", "~/My Projects@host/factkeep.git", "/srv/factkeep.git", "~"):
            self.assertEqual(validate_remote_path(good), good)
        for bad in ("", "relative/path", "~/../escape", "/srv/../escape", "/srv/a\nb", '/srv/a"b', "/srv/a$b", "/srv/a`b", "/srv/a\\b", "~user/x"):
            with self.assertRaises(CliError):
                validate_remote_path(bad)

    def test_addresses(self) -> None:
        self.assertEqual(validate_address("owner@build-1.example.invalid"), "owner@build-1.example.invalid")
        for bad in ("", "owner", "@host", "owner@", "-owner@host", "owner@host name", "owner@host,other", "owner@host/other", "owner@host=other"):
            with self.assertRaises(CliError):
                validate_address(bad)

    def test_shell_quoting_helper(self) -> None:
        self.assertEqual(q("plain"), "plain")
        self.assertEqual(q("a b"), "'a b'")
        self.assertEqual(q("it's"), "'it'\"'\"'s'")
        self.assertTrue(q("$(touch pwn)").startswith("'"))
        self.assertEqual(q("a;b"), "'a;b'")

    def test_slug_parsing_and_redaction(self) -> None:
        self.assertEqual(parse_slug_from_url("git@github.com:owner/factkeep.git"), "owner/factkeep")
        self.assertEqual(parse_slug_from_url("https://github.com/owner/factkeep.git"), "owner/factkeep")
        self.assertEqual(parse_slug_from_url("https://user:token@github.com/owner/factkeep"), "owner/factkeep")
        self.assertEqual(parse_slug_from_url("ssh://git@github.com/owner/factkeep.git"), "owner/factkeep")
        self.assertIsNone(parse_slug_from_url("git@example.com:owner/factkeep.git"))
        self.assertIsNone(parse_slug_from_url("not a url"))
        self.assertNotIn("token", redact_url("https://user:token@github.com/owner/factkeep.git"))
        self.assertEqual(redact_url("git@github.com:owner/factkeep.git"), "git@github.com:owner/factkeep.git")

    def test_scripts_do_not_contain_force_push_tokens(self) -> None:
        for script in (
            push_preflight_script(
                git_dir="~/Projects/factkeep.git",
                worktree_root="~/Projects/factkeep-wt",
                task="fix-123",
                branch="rd/build-1/fix-123",
                key="~/.ssh/id_gh",
                expected_login="owner",
                auth_mode="id_gh",
                sync_mode="github",
                allow_dirty=False,
            ),
            push_apply_script(
                git_dir="~/Projects/factkeep.git",
                worktree_root="~/Projects/factkeep-wt",
                task="fix-123",
                branch="rd/build-1/fix-123",
                key="~/.ssh/id_gh",
                expected_login="owner",
                auth_mode="id_gh",
                sync_mode="github",
                allow_dirty=False,
            ),
        ):
            for forbidden in ("--force", "--force-with-lease", "--delete", "--tags", "--all", "--mirror", "--prune", "+HEAD"):
                self.assertIsNone(re.search(re.escape(forbidden) + r"(?<![-\w])|" + re.escape(forbidden) + r"(?![-\w])", script), forbidden)
            self.assertIn("HEAD:refs/heads/$BRANCH", script)
            self.assertIn("--dry-run", script)
            self.assertNotIn("refs/heads/rd/build-1/fix-123:refs", script)

    def test_forward_push_script_has_no_agent_wrapper(self) -> None:
        script = push_apply_script(
            git_dir="~/Projects/factkeep.git",
            worktree_root="~/Projects/factkeep-wt",
            task="fix-123",
            branch="rd/build-1/fix-123",
            key="~/.ssh/id_gh",
            expected_login="owner",
            auth_mode="forward",
            sync_mode="direct",
            allow_dirty=False,
        )
        self.assertNotIn("ssh-agent -s", script)
        self.assertNotIn("ssh-agent -k", script)
        self.assertNotIn("ssh-add", script)
        self.assertIn("ssh -T", script)
        self.assertIn("Hi", script)

    def test_core_ssh_command_and_scp_like_url(self) -> None:
        self.assertEqual(
            core_ssh_command_for("~/.ssh/id_gh"),
            'ssh -i "$HOME/.ssh/id_gh" -o IdentitiesOnly=yes -o BatchMode=yes',
        )
        self.assertEqual(core_ssh_command_for("/keys/id_gh"), "ssh -i /keys/id_gh -o IdentitiesOnly=yes -o BatchMode=yes")
        url = scp_like_url("owner@build-1.example.invalid", "~/My Projects@host/factkeep.git")
        self.assertEqual(url, "owner@build-1.example.invalid:~/My Projects@host/factkeep.git")
        script = worktree_create_script(
            git_dir="~/My Projects@host/factkeep.git",
            worktree_root="~/Work Trees@host/wt",
            machine_id="build-1",
            task="fix-123",
            branch="rd/build-1/fix-123",
            from_ref="",
            base_branch="main",
            apply=False,
        )
        self.assertIn("'~/My Projects@host/factkeep.git'", script)
        self.assertIn("'~/Work Trees@host/wt'", script)
        self.assertIn("factkeep.baseBranch", script)


if __name__ == "__main__":
    unittest.main()
