//! Sends the branch of a vault to where other people get it.

use factkeep_contract::{CommitId, StoreError};

use crate::VaultStore;
use crate::git::stderr;

/// What a push did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Pushed {
    /// The name of the remote, and not its address: that can hold a login.
    pub remote: String,
    /// The one branch that was sent.
    pub branch: String,
    /// Whether the other side got anything new.
    pub changed: bool,
}

/// Why nothing was pushed. The copy here is whole all the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotPushed {
    /// Whether the other side has commits that are not here. Trying again does not help then.
    pub moved: bool,
    /// What is wrong, and what to do.
    pub problem: String,
}

impl VaultStore {
    /// Whether this folder is the top of its working copy, so that every commit of the branch is one of the vault.
    pub fn is_whole(&self) -> bool {
        self.git.prefix.is_empty()
    }

    /// The name that Git has for a commit of this store.
    pub fn commit_name(&self, commit: CommitId) -> Result<Option<String>, StoreError> {
        self.git.name(commit.0)
    }

    /// Where a push would go: the remote and the branch. The error says what is missing.
    pub fn goes_to(&self) -> Result<(String, String), String> {
        let said = |error: StoreError| error.to_string();
        let branch =
            self.git.branch().map_err(said)?.ok_or("no branch is checked out: run `git switch BRANCH`")?;
        let remote = self.git.remote(&branch).map_err(said)?.ok_or_else(|| {
            "Git does not know where to push: run `git remote add origin ADDRESS`, with the address of your \
             repository"
                .to_owned()
        })?;
        Ok((remote, branch))
    }

    /// Sends the commits up to this one, with the login that Git has for the remote. The other side only gains
    /// commits. If it has others, nothing is sent, and the error says so.
    pub fn push(&self, upto: CommitId) -> Result<Pushed, NotPushed> {
        let failed = |problem: String| NotPushed { moved: false, problem };
        let (remote, branch) = self.goes_to().map_err(failed)?;
        let commit = self.git.name(upto.0).map_err(|error| failed(error.to_string()))?;
        let commit = commit.ok_or_else(|| failed("there is no commit to push yet".into()))?;
        let output = self.git.push(&remote, &commit, &branch).map_err(|error| failed(error.to_string()))?;
        let said = String::from_utf8_lossy(&output.stdout).into_owned();
        // One line for the one branch: a mark, what goes where, and what happened.
        let line =
            said.lines().find(|line| line.contains(&format!(":refs/heads/{branch}\t"))).unwrap_or_default();
        if output.status.success() {
            return Ok(Pushed { remote, branch, changed: !line.starts_with('=') });
        }
        if line.contains("(non-fast-forward)") || line.contains("(fetch first)") {
            let problem = format!(
                "the branch `{branch}` at `{remote}` has commits that are not here, so nothing was pushed and nothing \
                 was forced. Your copy here is whole. Look at who wrote there: only a copy may write to this branch. \
                 To go on, push to a new branch: `git switch -c NEW-NAME`, then copy again with --push"
            );
            return Err(NotPushed { moved: true, problem });
        }
        let reason = [stderr(&output).as_str(), line].join("\n").trim().to_owned();
        Err(failed(format!(
            "nothing was pushed to `{remote}`, and your copy here is whole. Git said: {reason}"
        )))
    }
}
