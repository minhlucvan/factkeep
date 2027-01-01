"""Tests for worktree, fetch, pull, send and bring (GitHub and direct modes)."""

from __future__ import annotations

import json
import unittest
from pathlib import Path

from support import RemoteTestCase, commit_file, git_text, init_repo, run_git, write_file


class WorktreeTests(RemoteTestCase):
    def prepare(self, *, sync_mode: str = "direct", base: str = "main", worktree_root: str = "~/Projects/factkeep-wt", relative: str = "Projects/factkeep.git", auth_mode: str = "none") -> Path:
        self.add_fake_tools()
        self.make_local_repo()
        bare = self.make_remote_bare(relative=relative)
        if base != "main":
            # Record a different base branch and its remote-tracking ref.
            sha = git_text(bare, ["rev-parse", "refs/remotes/origin/main"])
            run_git(bare, ["update-ref", "refs/remotes/origin/%s" % base, sha])
        self.configure_remote_repo(bare, sync_mode=sync_mode, auth_mode=auth_mode, base=base, worktree_root=worktree_root)
        self.set_git_remote(bare)
        extra = "FACTKEEP_REMOTE_BASE_BRANCH=%s\n" % base
        if worktree_root != "~/Projects/factkeep-wt":
            extra += "FACTKEEP_REMOTE_BUILD_1_WORKTREE_ROOT=%s\n" % worktree_root
        if relative != "Projects/factkeep.git":
            extra += "FACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/%s\n" % relative
        self.standard_env(extra=extra)
        return bare

    def test_create_dry_run_apply_idempotent_list_and_remove(self) -> None:
        bare = self.prepare()
        wt = self.home / "Projects" / "factkeep-wt" / "fix-123"
        code, data, err = self.run_cli_json(["worktree", "create", "--task", "fix-123", "--machine", "build-1"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["state"], "planned")
        self.assertEqual((data["machine"], data["selected"]), ("build-1", "explicit"))
        self.assertFalse(wt.exists())
        self.assertFalse((self.home / "Projects" / "factkeep-wt").exists())
        # Apply creates the worktree and branch; no upstream tracking to the base.
        code, data, err = self.run_cli_json(["worktree", "create", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["state"], "created")
        self.assertEqual(data["path"], "~/Projects/factkeep-wt/fix-123")
        self.assertEqual(data["branch"], "rd/build-1/fix-123")
        self.assertEqual(data["from_ref"], "origin/main")
        self.assertTrue(wt.is_dir())
        self.assertEqual(git_text(wt, ["symbolic-ref", "--short", "HEAD"]), "rd/build-1/fix-123")
        upstream = run_git(wt, ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"], check=False)
        self.assertNotEqual(upstream.returncode, 0)
        # Idempotent second create with the matching branch.
        code, data, err = self.run_cli_json(["worktree", "create", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["state"], "already")
        # List shows the linked worktree (bare repo excluded).
        code, data, err = self.run_cli_json(["worktree", "list", "--machine", "build-1"])
        self.assertEqual(code, 0, err)
        self.assertEqual([(w["path"], w["branch"]) for w in data["worktrees"]], [("~/Projects/factkeep-wt/fix-123", "rd/build-1/fix-123")])
        # Remove dry-run does nothing, apply removes without force and keeps the branch.
        commit_file(wt, "work.txt", "work\n", "work")
        code, data, err = self.run_cli_json(["worktree", "remove", "--task", "fix-123", "--machine", "build-1"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["state"], "planned")
        self.assertTrue(wt.is_dir())
        code, data, err = self.run_cli_json(["worktree", "remove", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["state"], "removed")
        self.assertFalse(wt.exists())
        self.assertTrue(git_text(bare, ["show-ref", "--verify", "refs/heads/rd/build-1/fix-123"]))
        # Missing worktree is a clear error.
        code, data, err = self.run_cli_json(["worktree", "remove", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)

    def test_remove_refuses_dirty_worktree(self) -> None:
        bare = self.prepare()
        self.add_remote_worktree(bare, "fix-123", write=False)
        wt = self.home / "Projects" / "factkeep-wt" / "fix-123"
        write_file(wt / "dirty.txt", "uncommitted\n")
        code, out, err = self.run_cli(["worktree", "remove", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("dirty", err)
        self.assertTrue(wt.is_dir())
        self.assertTrue(git_text(bare, ["show-ref", "--verify", "refs/heads/rd/build-1/fix-123"]))

    def test_default_from_uses_recorded_remote_base(self) -> None:
        bare = self.prepare(sync_mode="direct", base="remote-dev")
        code, data, err = self.run_cli_json(["worktree", "create", "--task", "t1", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["from_ref"], "origin/remote-dev")
        self.assertEqual(git_text(bare, ["rev-parse", "refs/remotes/origin/remote-dev"]), data["from_sha"])

    def test_worktree_root_with_space_and_at_is_quoted(self) -> None:
        bare = self.prepare(worktree_root="~/Work Trees@host/wt")
        code, data, err = self.run_cli_json(["worktree", "create", "--task", "t1", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["path"], "~/Work Trees@host/wt/t1")
        self.assertTrue((self.home / "Work Trees@host" / "wt" / "t1").is_dir())
        self.assertEqual(git_text(self.home / "Work Trees@host" / "wt" / "t1", ["symbolic-ref", "--short", "HEAD"]), "rd/build-1/t1")

    def test_create_refuses_existing_branch_or_mismatched_worktree(self) -> None:
        bare = self.prepare()
        # Existing branch without worktree.
        run_git(bare, ["branch", "rd/build-1/taken", "origin/main"])
        code, out, err = self.run_cli(["worktree", "create", "--task", "taken", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("already exists", err)
        # Existing worktree on a different branch.
        wt = self.add_remote_worktree(bare, "t2", branch="rd/build-1/other")
        code, out, err = self.run_cli(["worktree", "create", "--task", "t2", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("expected rd/build-1/t2", err)


class FetchPullTests(RemoteTestCase):
    def prepare(self, *, sync_mode: str = "github", auth_mode: str = "id_gh") -> Path:
        self.add_fake_tools()
        self.make_local_repo()
        self.standard_env()
        mirror = self.tmp / "mirror.git"
        init_repo(mirror, bare=True)
        seed = self.tmp / "mirror-seed"
        init_repo(seed, files={"README.md": "# seed\n"})
        run_git(seed, ["remote", "add", "origin", str(mirror)])
        run_git(seed, ["push", "-q", "origin", "HEAD:refs/heads/main"])
        self.set_git_remote(mirror)
        self.mirror = mirror
        self.seed = seed
        bare = self.home / "Projects" / "factkeep.git"
        init_repo(bare, bare=True)
        run_git(bare, ["remote", "add", "origin", "git@github.com:owner/factkeep.git"])
        self.configure_remote_repo(bare, sync_mode=sync_mode, auth_mode=auth_mode)
        run_git(bare, ["fetch", "-q", str(mirror), "refs/heads/main:refs/remotes/origin/main"])
        self.bare = bare
        return bare

    def test_fetch_github_dry_run_apply_and_direct_skip(self) -> None:
        bare = self.prepare(sync_mode="github")
        old = git_text(bare, ["rev-parse", "refs/remotes/origin/main"])
        new = commit_file(self.seed, "new.txt", "new\n", "new commit")
        run_git(self.seed, ["push", "-q", "origin", "HEAD:refs/heads/main"])
        code, data, err = self.run_cli_json(["fetch", "--machine", "build-1"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "planned")
        self.assertEqual(data["sync_mode"], "github")
        self.assertEqual(data["base_before"], old)
        self.assertEqual(git_text(bare, ["rev-parse", "refs/remotes/origin/main"]), old)
        code, data, err = self.run_cli_json(["fetch", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["base_after"], new)
        self.assertEqual(git_text(bare, ["rev-parse", "refs/remotes/origin/main"]), new)
        # Direct mode: no fetch, explain send/bring (dry-run and apply both no-op).
        self.configure_remote_repo(bare, sync_mode="direct")
        newer = commit_file(self.seed, "newer.txt", "newer\n", "newer")
        run_git(self.seed, ["push", "-q", "origin", "HEAD:refs/heads/main"])
        code, data, err = self.run_cli_json(["fetch", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["skipped"])
        self.assertEqual(data["sync_mode"], "direct")
        self.assertIn("send", data["message"])
        self.assertIn("bring", data["message"])
        self.assertEqual(git_text(bare, ["rev-parse", "refs/remotes/origin/main"]), new)
        self.assertNotEqual(newer, new)

    def test_pull_github_ff_only_and_refusals(self) -> None:
        bare = self.prepare(sync_mode="github")
        wt = self.add_remote_worktree(bare, "fix-123", write=False)
        branch = "rd/build-1/fix-123"
        base_sha = git_text(wt, ["rev-parse", "HEAD"])
        # Set upstream to origin/<branch> and create the remote-tracking ref.
        run_git(wt, ["config", "branch.%s.remote" % branch, "origin"])
        run_git(wt, ["config", "branch.%s.merge" % branch, "refs/heads/%s" % branch])
        run_git(bare, ["update-ref", "refs/remotes/origin/%s" % branch, base_sha])
        # Advance the branch on the GitHub mirror.
        run_git(self.seed, ["checkout", "-q", "-b", branch])
        new_sha = commit_file(self.seed, "remote.txt", "remote\n", "remote commit")
        run_git(self.seed, ["push", "-q", "origin", "HEAD:refs/heads/%s" % branch])
        # Dry run: plans, does not move HEAD.
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "planned")
        self.assertEqual(data["sync_mode"], "github")
        self.assertEqual(data["upstream"], "origin/" + branch)
        self.assertEqual(git_text(wt, ["rev-parse", "HEAD"]), base_sha)
        # Apply: fetches origin then fast-forwards to the new commit.
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "fast-forwarded")
        self.assertEqual(data["head_before"], base_sha)
        self.assertEqual(data["head_after"], new_sha)
        self.assertEqual(git_text(wt, ["rev-parse", "HEAD"]), new_sha)
        # Dirty worktree refuses.
        write_file(wt / "dirty.txt", "dirty\n")
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("dirty", data["error"])
        (wt / "dirty.txt").unlink()
        # No upstream refuses with instructions.
        run_git(wt, ["config", "--unset", "branch.%s.remote" % branch])
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("no upstream", data["error"])
        # Diverged: local commit + different remote commit stops without merging.
        run_git(wt, ["config", "branch.%s.remote" % branch, "origin"])
        run_git(wt, ["config", "branch.%s.merge" % branch, "refs/heads/%s" % branch])
        commit_file(wt, "local.txt", "local\n", "local commit")
        run_git(self.seed, ["checkout", "-q", branch])
        commit_file(self.seed, "diverge.txt", "diverge\n", "diverge")
        run_git(self.seed, ["push", "-q", "origin", "HEAD:refs/heads/%s" % branch])
        local_head = git_text(wt, ["rev-parse", "HEAD"])
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("diverged", data["error"])
        self.assertEqual(git_text(wt, ["rev-parse", "HEAD"]), local_head)

    def test_pull_direct_uses_remote_ref_without_github_fetch(self) -> None:
        bare = self.prepare(sync_mode="direct", auth_mode="none")
        wt = self.add_remote_worktree(bare, "fix-123", write=False)
        branch = "rd/build-1/fix-123"
        base_sha = git_text(wt, ["rev-parse", "HEAD"])
        # No incoming ref yet -> friendly no-op, exit 0.
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "no-incoming")
        self.assertEqual(data["sync_mode"], "direct")
        self.assertEqual(git_text(wt, ["rev-parse", "HEAD"]), base_sha)
        # Simulate a local `send`: update origin/<branch> in the remote bare repo.
        run_git(wt, ["checkout", "-q", "-b", "temp-send"])
        new_sha = commit_file(wt, "sent.txt", "sent\n", "sent")
        run_git(wt, ["checkout", "-q", branch])
        run_git(bare, ["update-ref", "refs/remotes/origin/%s" % branch, new_sha])
        ssh_before = len(self.ssh_invocations())
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["status"], "fast-forwarded")
        self.assertEqual(data["head_after"], new_sha)
        self.assertEqual(git_text(wt, ["rev-parse", "HEAD"]), new_sha)
        # No GitHub fetch was invoked (no git fetch/upload-pack in SSH log).
        new_calls = self.ssh_invocations()[ssh_before:]
        self.assertFalse(any("git-upload-pack" in " ".join(argv) for argv in new_calls), new_calls)
        # Diverged direct -> stops.
        local_sha = commit_file(wt, "local.txt", "local\n", "local")
        commit_file(self.seed, "other.txt", "other\n", "other")
        run_git(bare, ["fetch", "-q", str(self.seed), "refs/heads/main:refs/remotes/seed/main"])
        other = git_text(bare, ["rev-parse", "refs/remotes/seed/main"])
        run_git(bare, ["update-ref", "refs/remotes/origin/%s" % branch, other])
        code, data, err = self.run_cli_json(["pull", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 1)
        self.assertIn("diverged", data["error"])
        self.assertEqual(git_text(wt, ["rev-parse", "HEAD"]), local_sha)


class SendBringTests(RemoteTestCase):
    def prepare(self) -> Path:
        self.add_fake_tools()
        self.make_local_repo()  # local branch main
        bare_path = "My Projects@host/factkeep.git"
        self.write_env(
            "FACTKEEP_REMOTE_MACHINES=build-1=owner@build-1.example.invalid\n"
            "FACTKEEP_REMOTE_REPO_SLUG=owner/factkeep\n"
            "FACTKEEP_REMOTE_DISK_FAIL_GIB=0\nFACTKEEP_REMOTE_DISK_WARN_GIB=0\n"
            "FACTKEEP_REMOTE_BUILD_1_GIT_DIR=~/%s\n"
            "FACTKEEP_REMOTE_BUILD_1_WORKTREE_ROOT=~/Work Trees@host/wt\n" % bare_path
        )
        bare = self.home / bare_path
        init_repo(bare, bare=True)
        run_git(bare, ["remote", "add", "origin", "git@github.com:owner/factkeep.git"])
        self.configure_remote_repo(bare, sync_mode="direct", auth_mode="none")
        run_git(bare, ["fetch", "-q", str(self.repo), "refs/heads/main:refs/remotes/origin/main"])
        self.bare = bare
        self.set_git_remote(bare)
        return bare

    def test_send_construction_quoteds_at_path_and_no_refs_heads_push(self) -> None:
        bare = self.prepare()
        local_sha = commit_file(self.repo, "feature.txt", "feature\n", "feature")
        # Dry run: no push, no remote ref.
        code, data, err = self.run_cli_json(["send", "--task", "fix-123", "--machine", "build-1"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertFalse(data["pushed"])
        self.assertEqual(data["refspec"], "main:refs/remotes/origin/rd/build-1/fix-123")
        self.assertNotIn(":refs/heads/", data["refspec"])
        refs = git_text(bare, ["for-each-ref", "--format=%(refname)"])
        self.assertNotIn("refs/remotes/origin/rd/build-1/fix-123", refs)
        # Apply: updates remote refs/remotes/origin/<task-branch> only.
        code, data, err = self.run_cli_json(["send", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertTrue(data["pushed"])
        self.assertEqual(data["sha"], local_sha)
        self.assertEqual(git_text(bare, ["rev-parse", "refs/remotes/origin/rd/build-1/fix-123"]), local_sha)
        # The task branch ref itself (refs/heads/rd/...) was never created or moved.
        check = run_git(bare, ["show-ref", "--verify", "refs/heads/rd/build-1/fix-123"], check=False)
        self.assertNotEqual(check.returncode, 0)
        # The scp-like URL keeps the ~/path with @ and spaces as one transport argument.
        receive = [argv for argv in self.ssh_invocations() if any("git-receive-pack" in part for part in argv)]
        self.assertTrue(receive)
        self.assertIn("~/My Projects@host/factkeep.git", receive[-1][-1])
        # Explicit --ref is used.
        run_git(self.repo, ["checkout", "-q", "-b", "other"])
        other_sha = commit_file(self.repo, "other.txt", "other\n", "other")
        code, data, err = self.run_cli_json(["send", "--task", "fix-123", "--ref", "other", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["sha"], other_sha)
        self.assertEqual(git_text(bare, ["rev-parse", "refs/remotes/origin/rd/build-1/fix-123"]), other_sha)

    def test_bring_fetches_local_remote_ref_without_merging(self) -> None:
        bare = self.prepare()
        wt = self.add_remote_worktree(bare, "fix-123", branch="rd/build-1/fix-123", write=False)
        remote_sha = commit_file(wt, "remote.txt", "remote\n", "remote work")
        local_main = git_text(self.repo, ["rev-parse", "main"])
        branch = "rd/build-1/fix-123"
        local_ref = "refs/remotes/build-1/%s" % branch
        code, data, err = self.run_cli_json(["bring", "--task", "fix-123", "--machine", "build-1"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertFalse(data["fetched"])
        check = run_git(self.repo, ["rev-parse", "--verify", local_ref], check=False)
        self.assertNotEqual(check.returncode, 0)
        code, data, err = self.run_cli_json(["bring", "--task", "fix-123", "--machine", "build-1", "--apply"])
        self.assertEqual(code, 0, err + json.dumps(data))
        self.assertEqual(data["sha"], remote_sha)
        self.assertEqual(data["local_ref"], local_ref)
        self.assertEqual(git_text(self.repo, ["rev-parse", local_ref]), remote_sha)
        # Local branch untouched; no merge/reset.
        self.assertEqual(git_text(self.repo, ["rev-parse", "main"]), local_main)
        self.assertEqual(git_text(self.repo, ["symbolic-ref", "--short", "HEAD"]), "main")

    def test_send_and_bring_reject_here(self) -> None:
        bare, wt = self.make_bootstrapped_here(task="fix-123", sync_mode="direct", auth_mode="none")
        code, out, err = self.run_cli(["send", "--task", "fix-123", "--here"], cwd=wt)
        self.assertEqual(code, 2)
        code, out, err = self.run_cli(["bring", "--task", "fix-123", "--here"], cwd=wt)
        self.assertEqual(code, 2)


if __name__ == "__main__":
    unittest.main()
