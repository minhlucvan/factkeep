"""Tests for managed SSH alias setup, Include placement, backup, idempotence and conflicts."""

from __future__ import annotations

import os
import stat
import subprocess
import unittest
from pathlib import Path

from support import RemoteTestCase, write_file


class AliasTests(RemoteTestCase):
    def ssh_g(self, machine_id: str) -> dict:
        proc = subprocess.run(["ssh", "-G", machine_id], env=self.env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        values = {}
        for line in proc.stdout.splitlines():
            parts = line.split(None, 1)
            if len(parts) == 2:
                values.setdefault(parts[0].lower(), parts[1].strip())
        return values

    def config_path(self) -> Path:
        return self.home / ".ssh" / "config"

    def managed_path(self) -> Path:
        return self.home / ".config" / "factkeep" / "remote-dev" / "ssh_config"

    def test_setup_dry_run_writes_nothing(self) -> None:
        self.standard_env()
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-2=owner@build-2.example.invalid\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
        )
        code, out, err = self.run_cli(["setup"])
        self.assertEqual(code, 0, err)
        self.assertIn("ssh build-1", out)
        self.assertIn("ssh build-2", out)
        self.assertIn("dry run", out)
        self.assertFalse(self.config_path().exists())
        self.assertFalse(self.managed_path().exists())
        self.assertFalse((self.home / ".config").exists())
        self.assertFalse((self.home / ".ssh" / "config.factkeep-remote-dev.bak").exists())
        # Alias state was reported as missing, not silently "configured".
        self.assertIn("missing", out)

    def test_setup_apply_generates_config_include_and_alias(self) -> None:
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-2=owner@build-2.example.invalid\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
        )
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 0, err + out)
        self.assertIn("ssh build-1", out)
        self.assertIn("configured", out)
        managed = self.managed_path()
        self.assertTrue(managed.is_file())
        text = managed.read_text()
        self.assertIn("Host build-1", text)
        self.assertIn("HostName build-1.example.invalid", text)
        self.assertIn("User owner", text)
        self.assertIn("ServerAliveInterval 30", text)
        self.assertIn("ServerAliveCountMax 4", text)
        self.assertNotIn("IdentityFile", text)
        # Second machine follows the list order.
        self.assertLess(text.index("Host build-1"), text.index("Host build-2"))
        config_text = self.config_path().read_text()
        self.assertIn("Include ~/.config/factkeep/remote-dev/ssh_config", config_text)
        values = self.ssh_g("build-1")
        self.assertEqual(values.get("hostname"), "build-1.example.invalid")
        self.assertEqual(values.get("user"), "owner")
        self.assertEqual(values.get("serveraliveinterval"), "30")
        self.assertEqual(values.get("serveralivecountmax"), "4")
        self.assertEqual(self.ssh_g("build-2").get("hostname"), "build-2.example.invalid")
        # No backup when the file did not exist before.
        self.assertFalse((self.home / ".ssh" / "config.factkeep-remote-dev.bak").exists())
        # Idempotent second run: no changes, no duplicate Include, no backup created.
        before = (managed.read_text(), self.config_path().read_text())
        code, out, err = self.run_cli(["setup", "--apply", "--json"])
        self.assertEqual(code, 0, err + out)
        data = __import__("json").loads(out)
        self.assertEqual(data["changes"], [])
        self.assertEqual((managed.read_text(), self.config_path().read_text()), before)
        self.assertEqual(self.config_path().read_text().count("Include "), 1)
        self.assertIsNone(data.get("backup"))
        self.assertEqual(data["machines"][0]["alias_state"], "configured")

    def test_existing_config_is_preserved_with_one_time_backup_and_include_before_host(self) -> None:
        original = (
            "# my ssh config\n"
            "AddKeysToAgent yes\n"
            "\n"
            "Host other\n"
            "    HostName other.example.invalid\n"
            "    User someone\n"
            "\n"
            "Host *\n"
            "    ServerAliveInterval 15\n"
        )
        write_file(self.config_path(), original)
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n")
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 0, err + out)
        new_text = self.config_path().read_text()
        backup = self.home / ".ssh" / "config.factkeep-remote-dev.bak"
        self.assertTrue(backup.is_file())
        self.assertEqual(backup.read_text(), original)
        # Existing content is preserved and the Include is before the first Host/Match.
        for line in original.splitlines():
            if line.strip():
                self.assertIn(line, new_text)
        self.assertLess(new_text.index("Include ~/.config/factkeep/remote-dev/ssh_config"), new_text.index("Host other"))
        self.assertLess(new_text.index("AddKeysToAgent yes"), new_text.index("Include "))
        # Existing aliases still resolve as before; build-1 now resolves to the managed block.
        self.assertEqual(self.ssh_g("other").get("hostname"), "other.example.invalid")
        self.assertEqual(self.ssh_g("build-1").get("hostname"), "build-1.example.invalid")
        # Second apply leaves the one-time backup and the config untouched.
        after_first = self.config_path().read_text()
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 0, err + out)
        self.assertEqual(self.config_path().read_text(), after_first)
        self.assertEqual(backup.read_text(), original)
        self.assertEqual(after_first.count("Include "), 1)

    def test_conflict_with_existing_host_is_a_blocker_and_writes_nothing(self) -> None:
        original = "Host build-1\n    HostName somewhere-else.example.invalid\n    User other\n"
        write_file(self.config_path(), original)
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n")
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("conflict", out.lower() + err.lower())
        self.assertIn("somewhere-else.example.invalid", out + err)
        self.assertEqual(self.config_path().read_text(), original)
        self.assertFalse(self.managed_path().exists())
        self.assertFalse((self.home / ".ssh" / "config.factkeep-remote-dev.bak").exists())
        # machines list reports conflict without modifying anything.
        code, data, err = self.run_cli_json(["machines", "list", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["machines"][0]["alias_state"], "conflict")

    def test_matching_existing_host_is_not_a_conflict(self) -> None:
        original = "Host build-1\n    HostName build-1.example.invalid\n    User owner\n"
        write_file(self.config_path(), original)
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n")
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 0, err + out)
        self.assertIn("configured", out)
        self.assertTrue(self.managed_path().is_file())
        self.assertTrue((self.home / ".ssh" / "config.factkeep-remote-dev.bak").is_file())
        self.assertEqual(self.ssh_g("build-1").get("hostname"), "build-1.example.invalid")

    def test_existing_top_level_include_is_not_duplicated(self) -> None:
        managed = self.managed_path()
        # Pre-create the managed file and a user config that already includes it.
        write_file(
            managed,
            "Host build-1\n    HostName build-1.example.invalid\n    User owner\n",
        )
        original = "# existing\nInclude ~/.config/factkeep/remote-dev/ssh_config\n\nHost other\n    HostName other.example.invalid\n"
        write_file(self.config_path(), original)
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n")
        code, out, err = self.run_cli(["setup", "--apply", "--json"])
        self.assertEqual(code, 0, err + out)
        data = __import__("json").loads(out)
        self.assertFalse(data["will_add_include"])
        self.assertFalse(data["will_backup"])
        self.assertEqual(self.config_path().read_text(), original)
        self.assertEqual(self.config_path().read_text().count("Include "), 1)
        # Managed file is normalized/regenerated (comment header added) and still resolves.
        self.assertEqual(self.ssh_g("build-1").get("hostname"), "build-1.example.invalid")

    def test_removing_a_machine_regenerates_the_managed_file(self) -> None:
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid,build-2=owner@build-2.example.invalid\n"
            "FACTKEEP_REMOTE_DEFAULT=build-1\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
        )
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 0, err + out)
        self.assertIn("Host build-1", self.managed_path().read_text())
        self.assertEqual(self.ssh_g("build-1").get("hostname"), "build-1.example.invalid")
        # Remove build-1 from .env; setup regenerates and drops its Host block.
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-2=owner@build-2.example.invalid\n"
            "FACTKEEP_REMOTE_DEFAULT=build-2\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
        )
        code, out, err = self.run_cli(["setup", "--apply", "--json"])
        self.assertEqual(code, 0, err + out)
        data = __import__("json").loads(out)
        text = self.managed_path().read_text()
        self.assertNotIn("Host build-1", text)
        self.assertIn("Host build-2", text)
        self.assertEqual([m["id"] for m in data["machines"]], ["build-2"])
        self.assertEqual(self.ssh_g("build-2").get("hostname"), "build-2.example.invalid")
        # The removed alias is no longer configured (ssh falls back to defaults).
        self.assertNotEqual(self.ssh_g("build-1").get("hostname"), "build-1.example.invalid")

    def test_include_quotes_home_with_spaces(self) -> None:
        space_home = self.tmp / "home with space@host"
        (space_home / ".ssh").mkdir(parents=True)
        self.home = space_home
        self.env["HOME"] = str(space_home)
        self.env["FAKE_SSH_G_CONFIG"] = str(space_home / ".ssh" / "config")
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n")
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 0, err + out)
        config = (space_home / ".ssh" / "config").read_text()
        self.assertIn('Include "', config)
        self.assertEqual(self.ssh_g("build-1").get("hostname"), "build-1.example.invalid")
        self.assertIn("configured", out)

    def test_unwritable_ssh_dir_is_a_clean_blocker(self) -> None:
        if hasattr(os, "geteuid") and os.geteuid() == 0:
            self.skipTest("permission checks do not apply as root")
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n")
        ssh_dir = self.home / ".ssh"
        ssh_dir.chmod(0o500)
        self.addCleanup(lambda: ssh_dir.chmod(0o700))
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("error:", err)
        self.assertNotIn("Traceback", out + err)
        self.assertIn("could not write", err + out)
        self.assertIn("chmod", (err + out).lower())

    def test_machines_show_alias_state(self) -> None:
        self.standard_env()
        self.write_env("FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\nFACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n")
        code, data, err = self.run_cli_json(["machines", "show", "build-1", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["machine"]["alias_state"], "missing")
        code, out, err = self.run_cli(["setup", "--apply"])
        self.assertEqual(code, 0, err + out)
        code, data, err = self.run_cli_json(["machines", "show", "build-1", "--json"])
        self.assertEqual(code, 0, err)
        self.assertEqual(data["machine"]["alias_state"], "configured")
        self.assertEqual(data["machine"]["ssh"], "ssh build-1")


if __name__ == "__main__":
    unittest.main()
