"""Bash remote-helper scripts and their output markers.

Every script is executed with ``bash -s`` (over SSH, or locally for
``--here``). Values are embedded with :func:`q` (``shlex.quote``) or passed as
fixed literal text; no value is ever interpolated unquoted. Scripts print
``key<TAB>value`` records; raw output for ``run``/``agent logs`` is wrapped in
unique markers so Python can bound and report it safely.
"""

from __future__ import annotations

from typing import Dict, Iterable, List, Optional, Sequence

from .common import OUTPUT_TAIL_BYTES, q
from .transport import shell_preamble

OUTPUT_BEGIN = "__FK_OUTPUT_BEGIN__"
OUTPUT_END = "__FK_OUTPUT_END__"


def core_ssh_command_for(key: str) -> str:
    """The repo-local core.sshCommand value pinning id_gh (shell-expanded $HOME)."""
    if key.startswith("~/"):
        return 'ssh -i "$HOME/%s" -o IdentitiesOnly=yes -o BatchMode=yes' % key[2:]
    return "ssh -i %s -o IdentitiesOnly=yes -o BatchMode=yes" % key


def _assign(name: str, value: str) -> str:
    return "%s=%s\n" % (name, q(value))


def _path_header(assignments: Dict[str, str]) -> str:
    text = shell_preamble()
    for name, value in assignments.items():
        text += _assign(name, value)
    text += (
        'BASE_PATH="$PATH"\n'
        'DEFAULT_NODE="$(PATH="$BASE_PATH" command -v node 2>/dev/null || true)"\n'
        'DEFAULT_NODE_VERSION=""\n'
        'if [ -n "$DEFAULT_NODE" ]; then DEFAULT_NODE_VERSION="$("$DEFAULT_NODE" --version 2>/dev/null | first_line)"; fi\n'
        'export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"\n'
    )
    return text


NODE_DETECT = r"""
NODE24=""
NODE24_VERSION=""
NODE24_ERROR=""
MANAGED_PNPM_BIN="$HOME/.local/share/factkeep/remote-dev/pnpm/bin"
if [ -n "$NODE_CFG" ]; then
  cand="$(expand_path "$NODE_CFG")"
  if [ -d "$cand" ]; then cand="$cand/node"; fi
  if [ -x "$cand" ]; then
    v="$("$cand" --version 2>/dev/null | first_line)"
    case "$v" in
      v24.*) NODE24="$cand"; NODE24_VERSION="$v" ;;
      *) NODE24_ERROR="configured node_bin is not Node 24.x ($v)" ;;
    esac
  else
    NODE24_ERROR="configured node_bin is missing or not executable"
  fi
else
  for cand in "$(command -v node 2>/dev/null || true)" "$HOME/.nvm/versions/node"/v24*/bin/node "$HOME/.local/bin/node" "/usr/local/bin/node" "/usr/bin/node"; do
    [ -n "$cand" ] || continue
    [ -x "$cand" ] || continue
    v="$("$cand" --version 2>/dev/null | first_line)"
    case "$v" in
      v24.*) NODE24="$cand"; NODE24_VERSION="$v"; break ;;
    esac
  done
fi
if [ -n "$NODE24" ]; then
  NODE_DIR="$(dirname "$NODE24")"
  export PATH="$MANAGED_PNPM_BIN:$NODE_DIR:$PATH"
fi
"""

WORKTREE_PARSER = r"""
list_worktrees() {
  git -C "$GIT_DIR" worktree list --porcelain 2>/dev/null | {
    p=""; h=""; b=""; f=""
    while IFS= read -r line; do
      case "$line" in
        "worktree "*) p="${line#worktree }" ;;
        "HEAD "*) h="${line#HEAD }" ;;
        "branch "*) b="${line#branch }" ;;
        bare) f="$f,bare" ;;
        detached) f="$f,detached" ;;
        locked*) f="$f,locked" ;;
        prunable*) f="$f,prunable" ;;
        "")
          if [ -n "$p" ]; then printf 'worktree\t%s|%s|%s|%s\n' "$(home_display "$p")" "$h" "$b" "${f#,}"; fi
          p=""; h=""; b=""; f=""
          ;;
      esac
    done
    if [ -n "$p" ]; then printf 'worktree\t%s|%s|%s|%s\n' "$(home_display "$p")" "$h" "$b" "${f#,}"; fi
  }
}

is_registered() {
  git -C "$GIT_DIR" worktree list --porcelain 2>/dev/null | grep -Fqx "worktree $1"
}

in_progress_state() {
  gd="$(git -C "$1" rev-parse --git-dir 2>/dev/null || true)"
  if [ -z "$gd" ]; then return 1; fi
  case "$gd" in
    /*) ;;
    *) gd="$1/$gd" ;;
  esac
  for f in MERGE_HEAD REBASE_HEAD CHERRY_PICK_HEAD REVERT_HEAD BISECT_LOG; do
    if [ -e "$gd/$f" ]; then printf '%s' "$f"; return 0; fi
  done
  if [ -d "$gd/rebase-merge" ] || [ -d "$gd/rebase-apply" ]; then printf 'rebase'; return 0; fi
  if [ -d "$gd/sequencer" ]; then printf 'sequencer'; return 0; fi
  return 1
}

dirty_lines() {
  git -C "$1" status --porcelain=v1 --untracked-files=all 2>/dev/null || true
}

dirty_count_of() {
  d="$(dirty_lines "$1")"
  if [ -z "$d" ]; then printf '0'; else printf '%s\n' "$d" | wc -l | tr -d ' '; fi
}

resolve_git_dir() {
  GIT_DIR="$(expand_path "$GIT_DIR_RAW")"
  WT_ROOT="$(expand_path "$WT_ROOT_RAW")"
}
"""


# ---------------------------------------------------------------------------
# Status / bootstrap check probe
# ---------------------------------------------------------------------------


def status_script(
    *,
    git_dir: str,
    key: str,
    expected_login: str,
    node_bin: str = "",
    sync_env: str = "",
    auth_env: str = "",
    auth_explicit: bool = False,
) -> str:
    """Read-only probe used by ``status`` and as bootstrap's check phase."""
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "KEY_RAW": key,
        "NODE_CFG": node_bin,
        "EXPECTED_LOGIN": expected_login,
        "SYNC_ENV": sync_env,
        "AUTH_ENV": auth_env,
        "AUTH_EXPLICIT": "1" if auth_explicit else "0",
    }
    text = _path_header(assignments)
    text += NODE_DETECT
    text += WORKTREE_PARSER
    text += r"""
GIT_DIR="$(expand_path "$GIT_DIR_RAW")"
KEY="$(expand_path "$KEY_RAW")"
emit key_path "$(home_display "$KEY")"

# --- host / OS / load -------------------------------------------------------
emit user "$(id -un 2>/dev/null || true)"
emit os "$( (if [ -r /etc/os-release ]; then . /etc/os-release 2>/dev/null; printf '%s' "${PRETTY_NAME:-Linux}"; else uname -s; fi) 2>/dev/null || uname -s)"
emit arch "$(uname -m 2>/dev/null || true)"
emit kernel "$(uname -r 2>/dev/null || true)"
load=""
if [ -r /proc/loadavg ]; then
  load="$(cut -d' ' -f1-3 /proc/loadavg 2>/dev/null || true)"
elif command -v sysctl >/dev/null 2>&1; then
  load="$(sysctl -n vm.loadavg 2>/dev/null | tr -d '{}' | sed 's/^ *//;s/ *$//')"
fi
if [ -n "$load" ]; then
  set -- $load
  emit load1 "${1:-}"
  emit load5 "${2:-}"
  emit load15 "${3:-}"
fi
cpus="$( (nproc 2>/dev/null || true) )"
if [ -z "$cpus" ]; then cpus="$(sysctl -n hw.ncpu 2>/dev/null || true)"; fi
if [ -z "$cpus" ]; then cpus="$(getconf _NPROCESSORS_ONLN 2>/dev/null || true)"; fi
emit cpus "$cpus"

# --- disk / inodes ----------------------------------------------------------
emit disk_path "/"
df_line="$(df -Pk / 2>/dev/null | tail -n 1 || true)"
if [ -z "$df_line" ]; then
  emit disk_path "$HOME"
  df_line="$(df -Pk "$HOME" 2>/dev/null | tail -n 1 || true)"
fi
if [ -n "$df_line" ]; then
  set -- $df_line
  emit disk_total_kib "${2:-}"
  emit disk_used_kib "${3:-}"
  emit disk_free_kib "${4:-}"
  emit disk_used_pct "${5:-}"
fi
inode_line="$(df -Pki / 2>/dev/null | tail -n 1 || true)"
if [ -n "$inode_line" ]; then
  set -- $inode_line
  # Linux: fs inodes iused ifree ipct mount; macOS: fs blocks used avail cap iused ifree ipct mount.
  # The field before the mount point is the used percentage on both.
  inode_pct="$(printf '%s' "$inode_line" | awk '{print $(NF-1)}')"
  case "$inode_pct" in
    *%) emit inodes_used_pct "$inode_pct" ;;
  esac
fi

# --- tools ------------------------------------------------------------------
GIT_BIN="$(command -v git 2>/dev/null || true)"
emit git_path "$( [ -n "$GIT_BIN" ] && home_display "$GIT_BIN" || true )"
emit git_version "$( [ -n "$GIT_BIN" ] && version_of "$GIT_BIN" || true )"
TMUX_BIN="$(command -v tmux 2>/dev/null || true)"
emit tmux_path "$( [ -n "$TMUX_BIN" ] && home_display "$TMUX_BIN" || true )"
emit tmux_version "$( [ -n "$TMUX_BIN" ] && "$TMUX_BIN" -V 2>/dev/null | first_line || true )"
CURL_BIN="$(command -v curl 2>/dev/null || true)"
emit curl_path "$( [ -n "$CURL_BIN" ] && home_display "$CURL_BIN" || true )"
RG_BIN="$(command -v rg 2>/dev/null || true)"
emit rg_path "$( [ -n "$RG_BIN" ] && home_display "$RG_BIN" || true )"
emit rg_version "$( [ -n "$RG_BIN" ] && version_of "$RG_BIN" || true )"
BWRAP_BIN="$(command -v bwrap 2>/dev/null || true)"
emit bwrap_path "$( [ -n "$BWRAP_BIN" ] && home_display "$BWRAP_BIN" || true )"
emit bwrap_version "$( [ -n "$BWRAP_BIN" ] && version_of "$BWRAP_BIN" || true )"
if [ -n "$BWRAP_BIN" ]; then
  if bwrap --unshare-user --ro-bind / / --dev /dev --proc /proc true >/dev/null 2>&1; then
    emit bwrap_usable 1
  else
    emit bwrap_usable 0
  fi
fi
CARGO_BIN="$(command -v cargo 2>/dev/null || true)"
emit cargo_path "$( [ -n "$CARGO_BIN" ] && home_display "$CARGO_BIN" || true )"
emit cargo_version "$( [ -n "$CARGO_BIN" ] && version_of "$CARGO_BIN" || true )"
RUSTC_BIN="$(command -v rustc 2>/dev/null || true)"
emit rustc_path "$( [ -n "$RUSTC_BIN" ] && home_display "$RUSTC_BIN" || true )"
emit rustc_version "$( [ -n "$RUSTC_BIN" ] && version_of "$RUSTC_BIN" || true )"
RUSTUP_BIN="$(command -v rustup 2>/dev/null || true)"
emit rustup_path "$( [ -n "$RUSTUP_BIN" ] && home_display "$RUSTUP_BIN" || true )"
emit rustup_version "$( [ -n "$RUSTUP_BIN" ] && version_of "$RUSTUP_BIN" || true )"

emit node_default_path "$( [ -n "$DEFAULT_NODE" ] && home_display "$DEFAULT_NODE" || true )"
emit node_default_version "$DEFAULT_NODE_VERSION"
if [ -n "$NODE24" ]; then
  emit node24_path "$(home_display "$NODE24")"
  emit node24_version "$NODE24_VERSION"
else
  emit node24_error "${NODE24_ERROR:-no Node 24.x found on PATH, under ~/.nvm/versions/node/v24*/bin, or in NODE_BIN}"
fi
NPM_BIN="$(command -v npm 2>/dev/null || true)"
emit npm_path "$( [ -n "$NPM_BIN" ] && home_display "$NPM_BIN" || true )"
emit npm_version "$( [ -n "$NPM_BIN" ] && version_of "$NPM_BIN" || true )"
PNPM_BIN="$(command -v pnpm 2>/dev/null || true)"
emit pnpm_path "$( [ -n "$PNPM_BIN" ] && home_display "$PNPM_BIN" || true )"
emit pnpm_version "$( [ -n "$PNPM_BIN" ] && version_of "$PNPM_BIN" || true )"
CLAUDE_BIN="$(command -v claude 2>/dev/null || true)"
emit claude_path "$( [ -n "$CLAUDE_BIN" ] && home_display "$CLAUDE_BIN" || true )"
emit claude_version "$( [ -n "$CLAUDE_BIN" ] && version_of "$CLAUDE_BIN" || true )"
DSH_BIN="$(command -v dsh 2>/dev/null || true)"
emit dsh_path "$( [ -n "$DSH_BIN" ] && home_display "$DSH_BIN" || true )"
emit dsh_version "$( [ -n "$DSH_BIN" ] && version_of "$DSH_BIN" || true )"

# --- id_gh presence/mode (never contents) -----------------------------------
KEY_PRESENT=0
KEY_READABLE=0
if [ -f "$KEY" ]; then KEY_PRESENT=1; fi
if [ -r "$KEY" ]; then KEY_READABLE=1; fi
emit key_present "$KEY_PRESENT"
emit key_readable "$KEY_READABLE"
key_mode=""
if [ -e "$KEY" ]; then
  if stat -c %a "$KEY" >/dev/null 2>&1; then key_mode="$(stat -c %a "$KEY" 2>/dev/null || true)"; elif stat -f %Lp "$KEY" >/dev/null 2>&1; then key_mode="$(stat -f %Lp "$KEY" 2>/dev/null || true)"; fi
fi
emit key_mode "$key_mode"

# --- remote repository and factkeep config ----------------------------------
REPO_EXISTS=0
if [ -d "$GIT_DIR" ] && git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  REPO_EXISTS=1
fi
emit repo_exists "$REPO_EXISTS"
if [ "$REPO_EXISTS" = 1 ]; then
  emit repo_bare "$(git -C "$GIT_DIR" rev-parse --is-bare-repository 2>/dev/null || true)"
  emit repo_origin "$(git -C "$GIT_DIR" remote get-url origin 2>/dev/null || true)"
  emit repo_base_branch "$(git -C "$GIT_DIR" config --get factkeep.baseBranch 2>/dev/null || true)"
  emit repo_sync_mode "$(git -C "$GIT_DIR" config --get factkeep.syncMode 2>/dev/null || true)"
  emit repo_auth_mode "$(git -C "$GIT_DIR" config --get factkeep.authMode 2>/dev/null || true)"
  emit repo_remote_id "$(git -C "$GIT_DIR" config --get factkeep.remoteId 2>/dev/null || true)"
  emit repo_github_login "$(git -C "$GIT_DIR" config --get factkeep.githubLogin 2>/dev/null || true)"
  emit repo_worktree_root "$(git -C "$GIT_DIR" config --get factkeep.worktreeRoot 2>/dev/null || true)"
  emit repo_ssh_command "$(git -C "$GIT_DIR" config --get core.sshCommand 2>/dev/null || true)"
  emit repo_fetch_refspec "$(git -C "$GIT_DIR" config --get remote.origin.fetch 2>/dev/null || true)"
  emit repo_user_name "$(git -C "$GIT_DIR" config --get user.name 2>/dev/null || true)"
  emit repo_user_email "$(git -C "$GIT_DIR" config --get user.email 2>/dev/null || true)"
  list_worktrees
else
  if [ -e "$GIT_DIR" ]; then emit repo_path_exists_nonrepo 1; fi
fi

# --- effective sync / auth modes --------------------------------------------
SYNC_MODE="$SYNC_ENV"
if [ -z "$SYNC_MODE" ] && [ "$REPO_EXISTS" = 1 ]; then
  SYNC_MODE="$(git -C "$GIT_DIR" config --get factkeep.syncMode 2>/dev/null || true)"
fi
if [ -z "$SYNC_MODE" ]; then SYNC_MODE="github"; fi
emit sync_mode "$SYNC_MODE"

AUTH_MODE="$AUTH_ENV"
if [ "$AUTH_EXPLICIT" = 1 ]; then
  AUTH_MODE="$AUTH_ENV"
elif [ -z "$AUTH_MODE" ] && [ "$REPO_EXISTS" = 1 ]; then
  AUTH_MODE="$(git -C "$GIT_DIR" config --get factkeep.authMode 2>/dev/null || true)"
fi
if [ -z "$AUTH_MODE" ]; then AUTH_MODE="id_gh"; fi
emit auth_mode "$AUTH_MODE"
emit expected_login "$EXPECTED_LOGIN"

# --- GitHub identity via id_gh or forwarded agent ---------------------------
emit github_checked 0
if [ "$AUTH_MODE" = "forward" ]; then
  emit github_checked 1
  out="$(ssh -T -o BatchMode=yes -o ConnectTimeout=10 git@github.com 2>&1 || true)"
  login="$(printf '%s\n' "$out" | sed -n 's/^Hi \([^!]*\)!.*/\1/p' | first_line)"
  if [ -n "$login" ]; then
    emit github_login "$login"
  else
    emit github_error "ssh -T git@github.com via the forwarded agent did not print 'Hi <login>!' (is the local ssh-agent running with a GitHub key? pass --forward-agent or set FACTKEEP_REMOTE_<ID>_FORWARD_AGENT=1)"
  fi
elif [ "$AUTH_MODE" = "none" ]; then
  emit github_error "GitHub access is not configured on this machine (factkeep.authMode=none); add ~/.ssh/id_gh or use --forward-agent"
elif [ "$KEY_PRESENT" = 1 ] && [ "$KEY_READABLE" = 1 ]; then
  emit github_checked 1
  out="$(ssh -F /dev/null -i "$KEY" -o IdentitiesOnly=yes -o BatchMode=yes -o ConnectTimeout=10 -T git@github.com 2>&1 || true)"
  login="$(printf '%s\n' "$out" | sed -n 's/^Hi \([^!]*\)!.*/\1/p' | first_line)"
  if [ -n "$login" ]; then
    emit github_login "$login"
  else
    emit github_error "ssh -T git@github.com with id_gh did not print 'Hi <login>!' (is the key registered with GitHub and the host key known?)"
  fi
else
  emit github_error "id_gh is missing or unreadable at $KEY_RAW; add it on the remote or use --forward-agent"
fi
"""
    return text


# ---------------------------------------------------------------------------
# Small mode reader (sync/auth/key) for push and status fallbacks
# ---------------------------------------------------------------------------


def modes_script(
    *,
    git_dir: str,
    key: str,
    expected_login: str,
    worktree_root: str,
    sync_env: str = "",
    auth_env: str = "",
    auth_explicit: bool = False,
    forward_flag: bool = False,
) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "KEY_RAW": key,
        "EXPECTED_LOGIN": expected_login,
        "WT_ROOT_RAW": worktree_root,
        "SYNC_ENV": sync_env,
        "AUTH_ENV": auth_env,
        "AUTH_EXPLICIT": "1" if auth_explicit else "0",
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += r"""
GIT_DIR="$(expand_path "$GIT_DIR_RAW")"
WT_ROOT="$(expand_path "$WT_ROOT_RAW")"
KEY="$(expand_path "$KEY_RAW")"
REPO_EXISTS=0
if [ -d "$GIT_DIR" ] && git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then REPO_EXISTS=1; fi
emit repo_exists "$REPO_EXISTS"
emit key_present "$( [ -f "$KEY" ] && printf 1 || printf 0 )"
emit key_mode "$( (stat -c %a "$KEY" 2>/dev/null || stat -f %Lp "$KEY" 2>/dev/null || true) )"
SYNC_MODE="$SYNC_ENV"
if [ -z "$SYNC_MODE" ] && [ "$REPO_EXISTS" = 1 ]; then SYNC_MODE="$(git -C "$GIT_DIR" config --get factkeep.syncMode 2>/dev/null || true)"; fi
if [ -z "$SYNC_MODE" ]; then SYNC_MODE="github"; fi
emit sync_mode "$SYNC_MODE"
if [ "$AUTH_EXPLICIT" = 1 ]; then
  AUTH_MODE="$AUTH_ENV"
else
  AUTH_MODE=""
  if [ "$REPO_EXISTS" = 1 ]; then AUTH_MODE="$(git -C "$GIT_DIR" config --get factkeep.authMode 2>/dev/null || true)"; fi
  if [ -z "$AUTH_MODE" ]; then
    if [ "$AUTH_ENV" = "forward" ]; then AUTH_MODE="forward"; else AUTH_MODE="id_gh"; fi
  fi
fi
emit auth_mode "$AUTH_MODE"
if [ "$REPO_EXISTS" = 1 ]; then
  emit repo_bare "$(git -C "$GIT_DIR" rev-parse --is-bare-repository 2>/dev/null || true)"
  emit repo_origin "$(git -C "$GIT_DIR" remote get-url origin 2>/dev/null || true)"
  emit repo_base_branch "$(git -C "$GIT_DIR" config --get factkeep.baseBranch 2>/dev/null || true)"
  emit repo_sync_mode "$(git -C "$GIT_DIR" config --get factkeep.syncMode 2>/dev/null || true)"
  emit repo_auth_mode "$(git -C "$GIT_DIR" config --get factkeep.authMode 2>/dev/null || true)"
  emit repo_remote_id "$(git -C "$GIT_DIR" config --get factkeep.remoteId 2>/dev/null || true)"
  emit repo_github_login "$(git -C "$GIT_DIR" config --get factkeep.githubLogin 2>/dev/null || true)"
  emit repo_worktree_root "$(git -C "$GIT_DIR" config --get factkeep.worktreeRoot 2>/dev/null || true)"
fi
"""
    return text


# ---------------------------------------------------------------------------
# Worktrees
# ---------------------------------------------------------------------------


def worktree_list_script(*, git_dir: str) -> str:
    text = _path_header({"GIT_DIR_RAW": git_dir})
    text += WORKTREE_PARSER
    text += r"""
GIT_DIR="$(expand_path "$GIT_DIR_RAW")"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW; run bootstrap --apply first"
fi
emit repo_exists 1
emit repo_bare "$(git -C "$GIT_DIR" rev-parse --is-bare-repository 2>/dev/null || true)"
list_worktrees
"""
    return text


def worktree_create_script(
    *,
    git_dir: str,
    worktree_root: str,
    machine_id: str,
    task: str,
    branch: str,
    from_ref: str,
    base_branch: str,
    apply: bool,
) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "MACHINE": machine_id,
        "TASK": task,
        "BRANCH": branch,
        "FROM_REF": from_ref,
        "BASE_BRANCH": base_branch,
        "APPLY": "1" if apply else "0",
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += r"""
resolve_git_dir
WT="$WT_ROOT/$TASK"
emit path "$(home_display "$WT")"
emit branch "$BRANCH"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW; run bootstrap --apply first"
fi
if [ -z "$FROM_REF" ]; then
  remote_base="$(git -C "$GIT_DIR" config --get factkeep.baseBranch 2>/dev/null || true)"
  if [ -z "$remote_base" ]; then remote_base="$BASE_BRANCH"; fi
  FROM_REF="origin/$remote_base"
fi
emit from "$FROM_REF"
if [ "$WT" = "$GIT_DIR" ] || [ "$TASK" = "." ] || [ "$TASK" = ".." ]; then
  die "worktree path is not safe: $WT"
fi

if is_registered "$WT"; then
  if [ ! -d "$WT" ]; then
    die "worktree $WT is registered but its directory is missing; restore it or run cleanup/prune manually"
  fi
  cur="$(git -C "$WT" symbolic-ref --short -q HEAD || true)"
  if [ "$cur" != "$BRANCH" ]; then
    die "worktree $WT is on branch ${cur:-detached HEAD}, expected $BRANCH; refusing to reuse it"
  fi
  head="$(git -C "$WT" rev-parse HEAD 2>/dev/null || true)"
  emit status already
  emit current_branch "$cur"
  emit head "$head"
  emit dirty_count "$(dirty_count_of "$WT")"
  exit 0
fi

if [ -e "$WT" ]; then
  die "path $WT exists but is not a registered worktree; refusing to touch it (choose another task)"
fi

if git -C "$GIT_DIR" show-ref --verify --quiet "refs/heads/$BRANCH"; then
  die "branch $BRANCH already exists in the remote repository; choose another task/branch or list worktrees"
fi
if ! git -C "$GIT_DIR" rev-parse --verify --quiet "$FROM_REF^{commit}" >/dev/null 2>&1; then
  die "start ref '$FROM_REF' was not found in the remote repository; run fetch (or send/direct bootstrap) or pass --from <ref>"
fi
from_sha="$(git -C "$GIT_DIR" rev-parse --verify --quiet "$FROM_REF^{commit}")"
emit from_sha "$from_sha"

if [ "$APPLY" != "1" ]; then
  emit status planned
  emit command "git -C $GIT_DIR_RAW worktree add --no-track -b $BRANCH $WT $FROM_REF"
  exit 0
fi

if [ -e "$WT_ROOT" ] && [ ! -d "$WT_ROOT" ]; then
  die "worktree root $WT_ROOT_RAW exists but is not a directory"
fi
mkdir -p "$WT_ROOT" || die "could not create worktree root $WT_ROOT_RAW"
out="$(git -C "$GIT_DIR" worktree add --no-track -b "$BRANCH" "$WT" "$FROM_REF" 2>&1)" || die "git worktree add failed: $(sanitize "$out")"
if [ ! -d "$WT" ]; then die "git worktree add reported success but $WT is missing"; fi
head="$(git -C "$WT" rev-parse HEAD 2>/dev/null || true)"
emit status created
emit head "$head"
emit current_branch "$(git -C "$WT" symbolic-ref --short -q HEAD || true)"
emit dirty_count "0"
"""
    return text


def worktree_remove_script(*, git_dir: str, worktree_root: str, task: str, apply: bool) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "TASK": task,
        "APPLY": "1" if apply else "0",
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += r"""
resolve_git_dir
WT="$WT_ROOT/$TASK"
emit path "$(home_display "$WT")"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW; run bootstrap --apply first"
fi
if ! is_registered "$WT"; then
  die "no registered worktree at $WT; run worktree list to see existing worktrees"
fi
if [ ! -d "$WT" ]; then
  die "worktree $WT is registered but its directory is missing; run cleanup or prune it manually"
fi
cur="$(git -C "$WT" symbolic-ref --short -q HEAD || true)"
if [ -z "$cur" ]; then
  die "worktree $WT is on a detached HEAD; check out its branch before removal"
fi
emit branch "$cur"
emit head "$(git -C "$WT" rev-parse HEAD 2>/dev/null || true)"
ip="$(in_progress_state "$WT" || true)"
if [ -n "$ip" ]; then
  emit in_progress "$ip"
  die "worktree $WT has an operation in progress ($ip); finish or abort it before removal"
fi
dc="$(dirty_count_of "$WT")"
emit dirty_count "$dc"
if [ "$dc" != "0" ]; then
  die "worktree $WT is dirty ($dc entries); commit or remove changes yourself; this tool never cleans or forces"
fi
if git -C "$GIT_DIR" worktree list --porcelain 2>/dev/null | awk -v p="$WT" 'BEGIN{found=0} $0=="worktree "p{found=1;next} $0==""{if(found)exit} found && /^locked/{exit 2}'; then :; else
  die "worktree $WT is locked; unlock it before removal"
fi
if [ "$APPLY" != "1" ]; then
  emit status planned
  exit 0
fi
out="$(git -C "$GIT_DIR" worktree remove "$WT" 2>&1)" || die "git worktree remove failed: $(sanitize "$out")"
if [ -e "$WT" ]; then die "git worktree remove reported success but $WT still exists"; fi
retained=0
if git -C "$GIT_DIR" show-ref --verify --quiet "refs/heads/$cur"; then retained=1; fi
emit status removed
emit branch_retained "$retained"
"""
    return text


# ---------------------------------------------------------------------------
# Fetch / pull / push
# ---------------------------------------------------------------------------


def fetch_script(*, git_dir: str, base_branch: str, sync_env: str = "", apply: bool) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "BASE_BRANCH": base_branch,
        "SYNC_ENV": sync_env,
        "APPLY": "1" if apply else "0",
    }
    text = _path_header(assignments)
    text += r"""
GIT_DIR="$(expand_path "$GIT_DIR_RAW")"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW; run bootstrap --apply first"
fi
SYNC_MODE="$SYNC_ENV"
if [ -z "$SYNC_MODE" ]; then SYNC_MODE="$(git -C "$GIT_DIR" config --get factkeep.syncMode 2>/dev/null || true)"; fi
if [ -z "$SYNC_MODE" ]; then SYNC_MODE="github"; fi
emit sync_mode "$SYNC_MODE"
emit origin "$(git -C "$GIT_DIR" remote get-url origin 2>/dev/null || true)"
before="$(git -C "$GIT_DIR" rev-parse --verify --quiet "refs/remotes/origin/$BASE_BRANCH" 2>/dev/null || true)"
emit base_before "$before"
if [ "$SYNC_MODE" = "direct" ]; then
  emit action skip
  emit skipped 1
  emit message "direct sync mode: GitHub fetch skipped; local changes travel with 'send' and come back with 'bring'"
  exit 0
fi
emit action fetch
if [ "$APPLY" != "1" ]; then
  emit status planned
  exit 0
fi
out="$(git -C "$GIT_DIR" fetch --no-tags --no-recurse-submodules origin 2>&1)" || die "git fetch failed: $(sanitize "$out")"
after="$(git -C "$GIT_DIR" rev-parse --verify --quiet "refs/remotes/origin/$BASE_BRANCH" 2>/dev/null || true)"
emit base_after "$after"
emit status fetched
"""
    return text


def _clean_worktree_checks() -> str:
    """Snippet that validates WT, branch, clean/detached/in-progress; emits facts."""
    return r"""
resolve_git_dir
WT="$WT_ROOT/$TASK"
emit path "$(home_display "$WT")"
emit branch "$BRANCH"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW; run bootstrap --apply first"
fi
if ! is_registered "$WT"; then
  die "no registered worktree at $WT; create it with worktree create --task $TASK --apply"
fi
if [ ! -d "$WT" ]; then
  die "worktree $WT is registered but its directory is missing; restore it or run cleanup"
fi
cur="$(git -C "$WT" symbolic-ref --short -q HEAD || true)"
emit current_branch "$cur"
head_now="$(git -C "$WT" rev-parse HEAD 2>/dev/null || true)"
emit head "$head_now"
if [ -z "$cur" ]; then
  die "worktree $WT is on a detached HEAD; check out $BRANCH first"
fi
if [ "$cur" != "$BRANCH" ]; then
  die "worktree $WT is on branch $cur, expected $BRANCH"
fi
ip="$(in_progress_state "$WT" || true)"
if [ -n "$ip" ]; then
  emit in_progress "$ip"
  die "worktree $WT has an operation in progress ($ip); finish or abort it first"
fi
dc="$(dirty_count_of "$WT")"
emit dirty_count "$dc"
"""


def pull_script(
    *,
    git_dir: str,
    worktree_root: str,
    machine_id: str,
    task: str,
    branch: str,
    sync_env: str = "",
    apply: bool,
) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "MACHINE": machine_id,
        "TASK": task,
        "BRANCH": branch,
        "SYNC_ENV": sync_env,
        "APPLY": "1" if apply else "0",
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += _clean_worktree_checks()
    text += r"""
if [ "$dc" != "0" ]; then
  die "worktree $WT is dirty ($dc entries); commit or remove changes yourself; pull never stashes or cleans"
fi
SYNC_MODE="$SYNC_ENV"
if [ -z "$SYNC_MODE" ]; then SYNC_MODE="$(git -C "$GIT_DIR" config --get factkeep.syncMode 2>/dev/null || true)"; fi
if [ -z "$SYNC_MODE" ]; then SYNC_MODE="github"; fi
emit sync_mode "$SYNC_MODE"
emit head_before "$head_now"

ff_only() {
  target="$1"
  if ! git -C "$WT" rev-parse --verify --quiet "$target^{commit}" >/dev/null 2>&1; then
    return 2
  fi
  counts="$(git -C "$WT" rev-list --left-right --count "HEAD...$target" 2>/dev/null || true)"
  ahead="$(printf '%s' "$counts" | awk '{print $1}')"
  behind="$(printf '%s' "$counts" | awk '{print $2}')"
  emit ahead "${ahead:-0}"
  emit behind "${behind:-0}"
  if [ "${ahead:-0}" != "0" ] && [ "${behind:-0}" != "0" ]; then
    return 1
  fi
  if [ "${behind:-0}" = "0" ]; then
    return 0
  fi
  if [ "$APPLY" != "1" ]; then
    return 3
  fi
  out="$(git -C "$WT" merge --ff-only "$target" 2>&1)" || die "fast-forward failed: $(sanitize "$out")"
  emit head_after "$(git -C "$WT" rev-parse HEAD 2>/dev/null || true)"
  return 0
}

if [ "$SYNC_MODE" = "direct" ]; then
  emit action pull-direct
  target="refs/remotes/origin/$BRANCH"
  if ! git -C "$WT" rev-parse --verify --quiet "$target^{commit}" >/dev/null 2>&1; then
    emit status no-incoming
    emit message "direct sync mode: no incoming updates (origin/$BRANCH is absent); the laptop runs 'send --task $TASK --apply' first"
    exit 0
  fi
  upstream="origin/$BRANCH"
  emit upstream "$upstream"
  ff_only "$target"
  rc=$?
  if [ "$rc" = 1 ]; then
    die "branch $BRANCH and $upstream have diverged; reconcile on a branch yourself; pull never merges or rebases"
  elif [ "$rc" = 2 ]; then
    emit status no-incoming
    emit message "direct sync mode: no incoming updates (origin/$BRANCH is absent)"
    exit 0
  elif [ "$rc" = 3 ]; then
    emit status planned
    emit message "would fast-forward $BRANCH to $upstream (direct mode, no GitHub fetch)"
    exit 0
  fi
  if [ "${behind:-0}" = "0" ]; then
    emit status up-to-date
    emit message "already up to date with $upstream"
  else
    emit status fast-forwarded
    emit message "fast-forwarded $BRANCH from $upstream (direct mode, no GitHub fetch)"
  fi
  exit 0
fi

emit action pull-github
upstream="$(git -C "$WT" rev-parse --abbrev-ref --symbolic-full-name '@{u}' 2>/dev/null || true)"
if [ -z "$upstream" ]; then
  die "branch $BRANCH has no upstream; pull will not guess. In GitHub mode run 'push --task $TASK --branch $BRANCH --reason <owner words> --apply' once to set it; in direct mode the laptop runs 'send --task $TASK --apply'"
fi
emit upstream "$upstream"
if [ "$APPLY" = "1" ]; then
  out="$(git -C "$GIT_DIR" fetch --no-tags --no-recurse-submodules origin 2>&1)" || die "git fetch failed: $(sanitize "$out")"
  emit fetched 1
else
  emit fetched 0
fi
ff_only "@{u}"
rc=$?
if [ "$rc" = 1 ]; then
  die "branch $BRANCH and $upstream have diverged; reconcile on a branch yourself; pull never merges or rebases"
elif [ "$rc" = 2 ]; then
  die "upstream $upstream does not resolve after fetch; run fetch and check the branch"
elif [ "$rc" = 3 ]; then
  emit status planned
  emit message "would fetch origin and fast-forward $BRANCH to $upstream"
  exit 0
fi
if [ "$APPLY" != "1" ]; then
  emit status planned
  emit message "would fetch origin and fast-forward $BRANCH to $upstream if it moved (dry run does not fetch)"
  exit 0
fi
if [ "${behind:-0}" = "0" ]; then
  emit status up-to-date
  emit message "already up to date with $upstream"
else
  emit status fast-forwarded
  emit message "fast-forwarded $BRANCH from $upstream"
fi
"""
    return text


def _identity_snippet(*, auth_mode: str, id_gh: bool, expected_login: str) -> str:
    """Bash that verifies GitHub identity and prints ``identity`` or dies."""
    if auth_mode == "forward":
        return r"""
identity_out="$(ssh -T -o BatchMode=yes -o ConnectTimeout=10 git@github.com 2>&1 || true)"
identity="$(printf '%s\n' "$identity_out" | sed -n 's/^Hi \([^!]*\)!.*/\1/p' | first_line)"
if [ -z "$identity" ]; then
  die "ssh -T git@github.com via the forwarded agent did not print 'Hi <login>!'; is the local ssh-agent running with a GitHub key? (temporary access: use --forward-agent only on trusted/ephemeral machines)"
fi
emit identity "$identity"
if [ "$identity" != "EXPECTED_LOGIN" ]; then
  die "GitHub identity mismatch: authenticated as $identity, expected EXPECTED_LOGIN; aborting before push (do not change global SSH/git config)"
fi
""".replace("EXPECTED_LOGIN", expected_login)
    return r"""
eval "$(ssh-agent -s)" >/dev/null 2>&1 || die "could not start a throwaway ssh-agent"
cleanup_agent() { ssh-agent -k >/dev/null 2>&1 || true; }
trap cleanup_agent EXIT
ssh-add -q "$KEY" </dev/null >/dev/null 2>&1 || die "ssh-add $KEY_REL failed; make sure the remote id_gh exists and is readable (never copy keys from the laptop)"
identity_out="$(ssh -T -o BatchMode=yes -o ConnectTimeout=10 git@github.com 2>&1 || true)"
identity="$(printf '%s\n' "$identity_out" | sed -n 's/^Hi \([^!]*\)!.*/\1/p' | first_line)"
if [ -z "$identity" ]; then
  die "ssh -T git@github.com with id_gh did not print 'Hi <login>!'; aborting (check the key and repo-local core.sshCommand; never change global config)"
fi
emit identity "$identity"
if [ "$identity" != "EXPECTED_LOGIN" ]; then
  die "GitHub identity mismatch: authenticated as $identity, expected EXPECTED_LOGIN; aborting before push (never change global SSH/git config)"
fi
""".replace("EXPECTED_LOGIN", expected_login)


def _preflight_identity_snippet(*, auth_mode: str, expected_login: str) -> str:
    """Read-only GitHub identity check for push preflight (no ssh-agent, no ssh-add)."""
    if auth_mode == "forward":
        return r"""
identity_out="$(ssh -T -o BatchMode=yes -o ConnectTimeout=10 git@github.com 2>&1 || true)"
identity="$(printf '%s\n' "$identity_out" | sed -n 's/^Hi \([^!]*\)!.*/\1/p' | first_line)"
if [ -z "$identity" ]; then
  die "ssh -T git@github.com via the forwarded agent did not print 'Hi <login>!'; is the local ssh-agent running with a GitHub key?"
fi
emit identity "$identity"
if [ "$identity" != "EXPECTED_LOGIN" ]; then
  die "GitHub identity mismatch: authenticated as $identity, expected EXPECTED_LOGIN; aborting before push (do not change global SSH/git config)"
fi
""".replace("EXPECTED_LOGIN", expected_login)
    return r"""
identity_out="$(ssh -F /dev/null -i "$KEY" -o IdentitiesOnly=yes -o BatchMode=yes -o ConnectTimeout=10 -T git@github.com 2>&1 || true)"
identity="$(printf '%s\n' "$identity_out" | sed -n 's/^Hi \([^!]*\)!.*/\1/p' | first_line)"
if [ -z "$identity" ]; then
  die "ssh -T git@github.com with id_gh did not print 'Hi <login>!'; aborting before push (check the key and host key)"
fi
emit identity "$identity"
if [ "$identity" != "EXPECTED_LOGIN" ]; then
  die "GitHub identity mismatch: authenticated as $identity, expected EXPECTED_LOGIN; aborting before push (never change global SSH/git config)"
fi
""".replace("EXPECTED_LOGIN", expected_login)


def push_preflight_script(
    *,
    git_dir: str,
    worktree_root: str,
    task: str,
    branch: str,
    key: str,
    expected_login: str,
    auth_mode: str,
    sync_mode: str,
    allow_dirty: bool,
) -> str:
    """Read-only push gates: state, dirty, identity, and a dry-run push."""
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "TASK": task,
        "BRANCH": branch,
        "KEY_RAW": key,
        "EXPECTED_LOGIN": expected_login,
        "AUTH_MODE": auth_mode,
        "SYNC_MODE": sync_mode,
        "ALLOW_DIRTY": "1" if allow_dirty else "0",
        "PIN_SSH_CMD": core_ssh_command_for(key) if auth_mode == "id_gh" else "",
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += _clean_worktree_checks()
    text += r"""
KEY="$(expand_path "$KEY_RAW")"
KEY_REL="$KEY_RAW"
emit sync_mode "$SYNC_MODE"
emit auth_mode "$AUTH_MODE"
if [ "$AUTH_MODE" = "none" ]; then
  die "no GitHub auth is configured for this machine (factkeep.authMode=none); use 'bring'/'send' over SSH, or bootstrap/push with --forward-agent for temporary GitHub access"
fi
if [ "$dc" != "0" ]; then
  if [ "$ALLOW_DIRTY" != "1" ]; then
    die "worktree $WT is dirty ($dc entries); commit first, or pass --allow-dirty (uncommitted work is NOT pushed)"
  fi
  emit warn_dirty "dirty worktree ($dc entries); uncommitted work is not pushed"
fi
"""
    if auth_mode == "forward":
        text += r"""
"""
    else:
        text += r"""
if [ ! -f "$KEY" ] || [ ! -r "$KEY" ]; then
  die "id_gh is missing or unreadable at $KEY_REL; add it on the remote, use temporary access with --forward-agent, or use 'bring'/'send' over SSH"
fi
"""
    text += _preflight_identity_snippet(auth_mode=auth_mode, expected_login=expected_login)
    text += r"""
emit head "$head_now"
emit dry_run_started 1
if [ "$AUTH_MODE" = "id_gh" ]; then
  dry_cmd="$(git -C "$WT" -c core.sshCommand="$PIN_SSH_CMD" push --dry-run --porcelain origin "HEAD:refs/heads/$BRANCH" 2>&1)"
else
  dry_cmd="$(git -C "$WT" push --dry-run --porcelain origin "HEAD:refs/heads/$BRANCH" 2>&1)"
fi
dry_rc=$?
dry_out="$dry_cmd"
if [ "$dry_rc" != "0" ]; then
  if printf '%s' "$dry_out" | grep -qiE 'non-fast-forward|fetch first|rejected|\[rejected\]'; then
    die "push would be rejected (non-fast-forward or remote refused); fetch and reconcile yourself; this tool never forces and suggests 'bring'/'send' for SSH-only sync"
  fi
  die "push --dry-run failed: $(sanitize "$dry_out")"
fi
emit dry_run_ok 1
emit status preflight-ok
"""
    return text


def push_apply_script(
    *,
    git_dir: str,
    worktree_root: str,
    task: str,
    branch: str,
    key: str,
    expected_login: str,
    auth_mode: str,
    sync_mode: str,
    allow_dirty: bool,
) -> str:
    """Owner-gated push: identity, dry-run push, real push, upstream, SHA report."""
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "TASK": task,
        "BRANCH": branch,
        "KEY_RAW": key,
        "EXPECTED_LOGIN": expected_login,
        "AUTH_MODE": auth_mode,
        "SYNC_MODE": sync_mode,
        "ALLOW_DIRTY": "1" if allow_dirty else "0",
        "PIN_SSH_CMD": core_ssh_command_for(key) if auth_mode == "id_gh" else "",
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += _clean_worktree_checks()
    text += r"""
KEY="$(expand_path "$KEY_RAW")"
KEY_REL="$KEY_RAW"
emit sync_mode "$SYNC_MODE"
emit auth_mode "$AUTH_MODE"
if [ "$AUTH_MODE" = "none" ]; then
  die "no GitHub auth is configured for this machine (factkeep.authMode=none); use 'bring'/'send' over SSH, or bootstrap/push with --forward-agent for temporary GitHub access"
fi
if [ "$dc" != "0" ]; then
  if [ "$ALLOW_DIRTY" != "1" ]; then
    die "worktree $WT is dirty ($dc entries); commit first, or pass --allow-dirty (uncommitted work is NOT pushed)"
  fi
  emit warn_dirty "dirty worktree ($dc entries); uncommitted work is not pushed"
fi
"""
    if auth_mode == "forward":
        text += r"""
"""
    else:
        text += r"""
if [ ! -f "$KEY" ] || [ ! -r "$KEY" ]; then
  die "id_gh is missing or unreadable at $KEY_REL; add it on the remote, use temporary access with --forward-agent, or use 'bring'/'send' over SSH"
fi
"""
    text += _identity_snippet(auth_mode=auth_mode, id_gh=auth_mode != "forward", expected_login=expected_login)
    text += r"""
emit head "$head_now"
dry_out="$(git -C "$WT" push --dry-run --porcelain origin "HEAD:refs/heads/$BRANCH" 2>&1)" || {
  if printf '%s' "$dry_out" | grep -qiE 'non-fast-forward|fetch first|rejected|\[rejected\]'; then
    die "push rejected (non-fast-forward or remote refused); fetch and reconcile yourself; this tool never forces"
  fi
  die "push --dry-run failed: $(sanitize "$dry_out")"
}
emit dry_run_ok 1
out="$(git -C "$WT" push --porcelain origin "HEAD:refs/heads/$BRANCH" 2>&1)" || {
  if printf '%s' "$out" | grep -qiE 'non-fast-forward|fetch first|rejected|\[rejected\]'; then
    die "push rejected (non-fast-forward or remote refused); no force was attempted"
  fi
  die "git push failed: $(sanitize "$out")"
}
emit pushed 1
if git -C "$WT" branch --set-upstream-to="origin/$BRANCH" "$BRANCH" >/dev/null 2>&1; then :; else
  git -C "$WT" config "branch.$BRANCH.remote" origin >/dev/null 2>&1 || true
  git -C "$WT" config "branch.$BRANCH.merge" "refs/heads/$BRANCH" >/dev/null 2>&1 || true
fi
upstream="$(git -C "$WT" rev-parse --abbrev-ref --symbolic-full-name '@{u}' 2>/dev/null || true)"
emit upstream "$upstream"
sha="$(git -C "$WT" rev-parse HEAD 2>/dev/null || true)"
emit sha "$sha"
remote_sha="$(git -C "$WT" ls-remote origin "refs/heads/$BRANCH" 2>/dev/null | awk 'NR==1 {print $1}' || true)"
if [ -n "$remote_sha" ]; then
  emit remote_sha "$remote_sha"
  if [ "$remote_sha" != "$sha" ]; then
    die "push reported success but remote refs/heads/$BRANCH is at $remote_sha, expected $sha; investigate before continuing"
  fi
  emit verified 1
else
  emit verified 0
fi
emit status pushed
"""
    return text


# ---------------------------------------------------------------------------
# Cleanup
# ---------------------------------------------------------------------------


def cleanup_script(
    *,
    git_dir: str,
    worktree_root: str,
    machine_id: str,
    state_dir: str,
    remove_repo: bool,
    discard_dirty: bool,
    apply: bool,
) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "MACHINE": machine_id,
        "STATE_RAW": state_dir,
        "REMOVE_REPO": "1" if remove_repo else "0",
        "DISCARD_DIRTY": "1" if discard_dirty else "0",
        "APPLY": "1" if apply else "0",
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += r"""
resolve_git_dir
STATE_DIR="$(expand_path "$STATE_RAW")"
PREFIX="fk-$MACHINE-"
emit prefix "$PREFIX"
emit remove_repo "$REMOVE_REPO"
emit discard_dirty "$DISCARD_DIRTY"

# --- tmux sessions: exact prefix only, individual kill-session (never pkill) --
emit tmux_available "$(command -v tmux >/dev/null 2>&1 && printf 1 || printf 0)"
if command -v tmux >/dev/null 2>&1; then
  tmux list-sessions -F '#{session_name}' 2>/dev/null | while IFS= read -r s; do
    case "$s" in
      "$PREFIX"*) emit tmux_session "$s" ;;
    esac
  done
fi

# --- repository and worktrees -------------------------------------------------
REPO_EXISTS=0
if [ -d "$GIT_DIR" ] && git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then REPO_EXISTS=1; fi
emit repo_exists "$REPO_EXISTS"
if [ "$REPO_EXISTS" = 1 ]; then
  emit repo_bare "$(git -C "$GIT_DIR" rev-parse --is-bare-repository 2>/dev/null || true)"
  emit repo_display "$(home_display "$GIT_DIR")"
elif [ -e "$GIT_DIR" ]; then
  die "path $GIT_DIR_RAW exists but is not a git repository; refusing to remove or touch it"
fi

BLOCK=0
if [ "$REPO_EXISTS" = 1 ]; then
  WT_LIST="$(list_worktrees 2>/dev/null || true)"
  tab="$(printf '\t')"
  while IFS= read -r line; do
    case "$line" in worktree"$tab"*) ;; *) continue ;; esac
    value="${line#worktree"$tab"}"
    IFS='|' read -r wp wh wb wf <<< "$value"
    case ",$wf," in *,bare,*) continue ;; esac
    abs_wp="$(expand_path "$wp")"
    ip="$(in_progress_state "$abs_wp" || true)"
    dc="0"
    if [ -d "$abs_wp" ]; then dc="$(dirty_count_of "$abs_wp")"; fi
    state="clean"
    if [ ! -d "$abs_wp" ]; then state="missing"; elif [ "$dc" != "0" ] || [ -n "$ip" ]; then state="dirty"; fi
    case ",$wf," in *,locked,*) state="locked" ;; esac
    case ",$wf," in *,detached,*) [ "$state" = "clean" ] && state="detached" ;; esac
    emit worktree "$wp|$wb|$state|$dc|${ip:-}"
    if [ "$state" = "dirty" ] && [ "$DISCARD_DIRTY" != "1" ]; then
      emit blocker "worktree $wp is dirty or in progress; commit or pass --discard-dirty (uncommitted work is lost)"
      BLOCK=1
    fi
    if [ "$state" = "locked" ]; then
      emit blocker "worktree $wp is locked; unlock it manually before cleanup"
      BLOCK=1
    fi
  done <<< "$WT_LIST"
fi
if [ -e "$STATE_DIR" ]; then emit state_dir_exists 1; emit state_dir "$(home_display "$STATE_DIR")"; else emit state_dir_exists 0; fi
if [ "$BLOCK" = "1" ]; then
  emit status blocked
  exit 1
fi

if [ "$APPLY" != "1" ]; then
  emit status planned
  exit 0
fi

# --- apply: tmux first, then worktrees, prune, state dir, optional repo -------
if command -v tmux >/dev/null 2>&1; then
  tmux list-sessions -F '#{session_name}' 2>/dev/null | while IFS= read -r s; do
    case "$s" in
      "$PREFIX"*)
        if tmux kill-session -t "=$s" >/dev/null 2>&1; then emit tmux_killed "$s"; else emit tmux_kill_failed "$s"; fi
        ;;
    esac
  done
fi
if [ "$REPO_EXISTS" = 1 ]; then
  WT_LIST="$(list_worktrees 2>/dev/null || true)"
  tab="$(printf '\t')"
  while IFS= read -r line; do
    case "$line" in worktree"$tab"*) ;; *) continue ;; esac
    value="${line#worktree"$tab"}"
    IFS='|' read -r wp wh wb wf <<< "$value"
    case ",$wf," in *,bare,*) continue ;; esac
    abs_wp="$(expand_path "$wp")"
    if [ ! -d "$abs_wp" ]; then
      emit worktree_missing "$wp"
      continue
    fi
    ip="$(in_progress_state "$abs_wp" || true)"
    dc="$(dirty_count_of "$abs_wp")"
    if [ "$dc" != "0" ] || [ -n "$ip" ]; then
      out="$(git -C "$GIT_DIR" worktree remove --force "$abs_wp" 2>&1)" || die "forced removal of dirty worktree $wp failed: $(sanitize "$out")"
      emit worktree_removed "$wp"
      emit worktree_discarded "$wp"
    else
      out="$(git -C "$GIT_DIR" worktree remove "$abs_wp" 2>&1)" || die "git worktree remove failed for $wp: $(sanitize "$out")"
      emit worktree_removed "$wp"
    fi
  done <<< "$WT_LIST"
  git -C "$GIT_DIR" worktree prune >/dev/null 2>&1 || true
  emit pruned 1
fi
if [ -e "$STATE_DIR" ]; then
  rm -rf -- "$STATE_DIR" || die "could not remove state directory $(home_display "$STATE_DIR")"
  emit state_removed "$(home_display "$STATE_DIR")"
fi
if [ "$REMOVE_REPO" = "1" ]; then
  if [ "$REPO_EXISTS" = 1 ]; then
    if [ "$(git -C "$GIT_DIR" rev-parse --is-bare-repository 2>/dev/null || true)" != "true" ]; then
      die "remote repository at $GIT_DIR_RAW is not bare; refusing --remove-repo"
    fi
    rm -rf -- "$GIT_DIR" || die "could not remove bare repository $(home_display "$GIT_DIR")"
    emit repo_removed "$(home_display "$GIT_DIR")"
  fi
fi
if [ -d "$WT_ROOT" ]; then rmdir "$WT_ROOT" 2>/dev/null && emit worktree_root_removed "$(home_display "$WT_ROOT")" || true; fi
emit status cleaned
"""
    return text


# ---------------------------------------------------------------------------
# run
# ---------------------------------------------------------------------------


def run_script(
    *,
    git_dir: str,
    worktree_root: str,
    task: str,
    argv: Sequence[str],
    detach: bool,
    timeout_s: int,
    apply: bool,
    machine_id: str,
    disk_fail_kib: int,
    disk_warn_kib: int,
    node_bin: str = "",
) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "TASK": task,
        "BRANCH": "rd/%s/%s" % (machine_id, task),
        "SESSION": "fk-%s-%s-run" % (machine_id, task),
        "DETACH": "1" if detach else "0",
        "TIMEOUT": str(int(timeout_s)),
        "APPLY": "1" if apply else "0",
        "DISK_FAIL_KIB": str(int(disk_fail_kib)),
        "DISK_WARN_KIB": str(int(disk_warn_kib)),
        "TAIL_BYTES": str(int(OUTPUT_TAIL_BYTES)),
        "NODE_CFG": node_bin,
    }
    text = _path_header(assignments)
    # The command may run node/pnpm/tests; pin Node 24.x first on PATH exactly like
    # status/agent/bootstrap, so a default Node 18 on non-interactive SSH is not used.
    text += NODE_DETECT
    text += WORKTREE_PARSER
    text += _clean_worktree_checks()
    text += r"""
if [ "$dc" != "0" ]; then
  emit warn_dirty "worktree is dirty ($dc entries); the command may change tracked or untracked files"
fi
# Disk guard before running a possibly expensive command.
df_line="$(df -Pk / 2>/dev/null | tail -n 1 || true)"
if [ -z "$df_line" ]; then df_line="$(df -Pk "$HOME" 2>/dev/null | tail -n 1 || true)"; fi
free_kib=""
if [ -n "$df_line" ]; then
  set -- $df_line
  free_kib="${4:-}"
fi
emit disk_free_kib "$free_kib"
if [ -n "$free_kib" ]; then
  case "$free_kib" in
    ''|*[!0-9]*) ;;
    *)
      if [ "$free_kib" -lt "$DISK_FAIL_KIB" ]; then
        die "disk free is below the fail threshold ({free_kib} KiB); clean caches or lower FACTKEEP_REMOTE_DISK_FAIL_GIB"
      elif [ "$free_kib" -lt "$DISK_WARN_KIB" ]; then
        emit warn_disk "$free_kib"
      fi
      ;;
  esac
fi
"""
    # Build the explicit argv array as quoted bash words.
    argv_words = " ".join(q(part) for part in argv)
    text += "ARGV=( %s )\n" % argv_words
    text += r"""
cd "$WT" || die "could not enter worktree $WT"

if [ "$DETACH" = "1" ]; then
  if ! command -v tmux >/dev/null 2>&1; then
    die "tmux is not installed on the remote; install it or run without --detach"
  fi
  if tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION"; then
    die "tmux session $SESSION already exists; attach with 'agent attach' or use another task"
  fi
  emit session "$SESSION"
  emit status planned
  if [ "$APPLY" != "1" ]; then exit 0; fi
  TMUX_ARGS=(-d -s "$SESSION" -c "$WT")
  i=0
  for a in "${ARGV[@]}"; do
    TMUX_ARGS+=(-e "FK_ARG_$i=$a")
    i=$((i+1))
  done
  cmd="exec"
  i=0
  while [ "$i" -lt "${#ARGV[@]}" ]; do
    cmd="$cmd \"\$FK_ARG_$i\""
    i=$((i+1))
  done
  tmux new-session "${TMUX_ARGS[@]}" "$cmd" || die "tmux new-session failed for $SESSION"
  tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION" || die "tmux session $SESSION was not created"
  emit status detached
  exit 0
fi

if [ "$APPLY" != "1" ]; then
  emit status planned
  exit 0
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/fk-run.XXXXXX")" || die "could not create a private temp directory"
cleanup_run() { rm -rf -- "$TMP"; }
trap cleanup_run EXIT
emit status running
timed_out=0
if [ "$TIMEOUT" -gt 0 ]; then
  if command -v timeout >/dev/null 2>&1; then
    timeout -k 5 "$TIMEOUT" "${ARGV[@]}" >"$TMP/out" 2>&1
    rc=$?
    if [ "$rc" = "124" ] || [ "$rc" = "137" ]; then timed_out=1; fi
  else
    "${ARGV[@]}" >"$TMP/out" 2>&1 &
    pid=$!
    ( sleep "$TIMEOUT"; : > "$TMP/timedout"; kill -TERM "$pid" 2>/dev/null || true; sleep 2; kill -KILL "$pid" 2>/dev/null || true ) &
    watcher=$!
    wait "$pid"; rc=$?
    kill "$watcher" 2>/dev/null || true
    wait "$watcher" 2>/dev/null || true
    if [ -f "$TMP/timedout" ]; then timed_out=1; rc=124; fi
  fi
else
  "${ARGV[@]}" >"$TMP/out" 2>&1
  rc=$?
fi
emit exit_code "$rc"
emit timed_out "$timed_out"
size="$(wc -c < "$TMP/out" | tr -d ' ')"
emit output_bytes "$size"
if [ "$size" -gt "$TAIL_BYTES" ]; then
  tail -c "$TAIL_BYTES" "$TMP/out" > "$TMP/tail"
  emit truncated 1
else
  cp "$TMP/out" "$TMP/tail"
  emit truncated 0
fi
printf '%s\n' "__FK_OUTPUT_BEGIN__"
cat "$TMP/tail"
printf '\n%s\n' "__FK_OUTPUT_END__"
emit status finished
"""
    return text


# ---------------------------------------------------------------------------
# agent start / list / logs / follow
# ---------------------------------------------------------------------------


def agent_start_script(
    *,
    git_dir: str,
    worktree_root: str,
    machine_id: str,
    task: str,
    agent: str,
    prompt: str,
    node_bin: str,
    apply: bool,
) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "MACHINE": machine_id,
        "TASK": task,
        "AGENT": agent,
        "PROMPT": prompt,
        "NODE_CFG": node_bin,
        "SESSION": "fk-%s-%s" % (machine_id, task),
        "LOG_DIR_RAW": "~/.local/state/factkeep/remote-dev/logs/%s" % machine_id,
        "APPLY": "1" if apply else "0",
    }
    text = _path_header(assignments)
    text += NODE_DETECT
    text += WORKTREE_PARSER
    text += r"""
resolve_git_dir
WT="$WT_ROOT/$TASK"
LOG_DIR="$(expand_path "$LOG_DIR_RAW")"
LOG="$LOG_DIR/$TASK.log"
emit path "$(home_display "$WT")"
emit agent "$AGENT"
emit session "$SESSION"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW; run bootstrap --apply first"
fi
if ! is_registered "$WT" || [ ! -d "$WT" ]; then
  die "no worktree at $(home_display "$WT"); create it with worktree create --task $TASK --apply"
fi
if ! command -v tmux >/dev/null 2>&1; then
  die "tmux is not installed on the remote; install tmux before starting an agent"
fi
if tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION"; then
  die "tmux session $SESSION already exists; attach to it (agent attach --task $TASK) or choose another task"
fi
AGENT_BIN="$(command -v "$AGENT" 2>/dev/null || true)"
if [ -z "$AGENT_BIN" ]; then
  die "agent '$AGENT' was not found on the remote PATH; install it (usually under ~/.local/bin) or check PATH"
fi
emit agent_bin "$(home_display "$AGENT_BIN")"
if [ "$AGENT" = "dsh" ]; then
  if [ -z "$PROMPT" ]; then
    die "dsh headless needs a prompt; pass --prompt <text> or --prompt-file <path>"
  fi
fi

emit prompt_chars "$(printf '%s' "$PROMPT" | wc -c | tr -d ' ')"
if [ "$AGENT" = "dsh" ]; then
  emit log "$(home_display "$LOG")"
  if [ "$APPLY" = "1" ]; then
    mkdir -p "$LOG_DIR" || die "could not create log directory $(home_display "$LOG_DIR")"
    : >> "$LOG" || die "could not create log file $(home_display "$LOG")"
  fi
fi

if [ "$APPLY" != "1" ]; then
  emit status planned
  exit 0
fi

if [ "$AGENT" = "claude" ]; then
  if [ -n "$PROMPT" ]; then
    cmd="$(printf '%q' "$AGENT_BIN") --name $(printf '%q' "$TASK") \"\$PROMPT\""
  else
    cmd="$(printf '%q' "$AGENT_BIN") --name $(printf '%q' "$TASK")"
  fi
  tmux new-session -d -s "$SESSION" -c "$WT" -e "PROMPT=$PROMPT" "$cmd" || die "tmux new-session failed for $SESSION"
else
  cmd="$(printf '%q' "$AGENT_BIN") --profile headless --json \"\$PROMPT\" >> $(printf '%q' "$LOG") 2>&1"
  tmux new-session -d -s "$SESSION" -c "$WT" -e "PROMPT=$PROMPT" "$cmd" || die "tmux new-session failed for $SESSION"
fi
tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION" || die "tmux session $SESSION was not created"
emit status started
"""
    return text


def agent_list_script(*, git_dir: str) -> str:
    assignments = {"GIT_DIR_RAW": git_dir}
    text = _path_header(assignments)
    text += r"""
emit tmux_available "$(command -v tmux >/dev/null 2>&1 && printf 1 || printf 0)"
if command -v tmux >/dev/null 2>&1; then
  tmux list-sessions -F '#{session_name}|#{session_created}|#{session_attached}|#{session_windows}' 2>/dev/null | while IFS= read -r line; do
    name="${line%%|*}"
    case "$name" in
      fk-*) emit session "$line" ;;
    esac
  done
fi
"""
    return text


def agent_logs_script(*, machine_id: str, task: str, tail_bytes: int = OUTPUT_TAIL_BYTES) -> str:
    assignments = {
        "LOG_DIR_RAW": "~/.local/state/factkeep/remote-dev/logs/%s" % machine_id,
        "TASK": task,
        "TAIL_BYTES": str(int(tail_bytes)),
    }
    text = _path_header(assignments)
    text += r"""
LOG_DIR="$(expand_path "$LOG_DIR_RAW")"
LOG="$LOG_DIR/$TASK.log"
emit log "$(home_display "$LOG")"
if [ ! -f "$LOG" ]; then
  emit exists 0
  die "no log for task $TASK at $(home_display "$LOG"); start a dsh agent (agent start --agent dsh --apply) or check the task name"
fi
emit exists 1
size="$(wc -c < "$LOG" | tr -d ' ')"
emit bytes "$size"
if [ "$size" -gt "$TAIL_BYTES" ]; then
  emit truncated 1
  printf '%s\n' "__FK_OUTPUT_BEGIN__"
  tail -c "$TAIL_BYTES" "$LOG"
  printf '\n%s\n' "__FK_OUTPUT_END__"
else
  emit truncated 0
  printf '%s\n' "__FK_OUTPUT_BEGIN__"
  cat "$LOG"
  printf '\n%s\n' "__FK_OUTPUT_END__"
fi
emit status ok
"""
    return text


def agent_follow_script(*, machine_id: str, task: str) -> str:
    assignments = {
        "LOG_DIR_RAW": "~/.local/state/factkeep/remote-dev/logs/%s" % machine_id,
        "TASK": task,
    }
    text = _path_header(assignments)
    text += r"""
LOG_DIR="$(expand_path "$LOG_DIR_RAW")"
LOG="$LOG_DIR/$TASK.log"
if [ ! -f "$LOG" ]; then
  printf 'error: no log for task %s at %s; start a dsh agent first\n' "$TASK" "$(home_display "$LOG")" >&2
  exit 1
fi
exec tail -n 50 -f "$LOG"
"""
    return text


# ---------------------------------------------------------------------------
# Bootstrap apply and post-checks
# ---------------------------------------------------------------------------


def bootstrap_apply_script(
    *,
    machine_id: str,
    git_dir: str,
    worktree_root: str,
    key: str,
    github_login: str,
    base_branch: str,
    repo_slug: str,
    local_name: str,
    local_email: str,
    sync_mode: str,
    auth_mode: str,
    install_rust: bool,
    install_pnpm: bool,
    origin_action: str,
    node_bin: str = "",
    core_ssh_command: str = "",
) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "KEY_RAW": key,
        "MACHINE": machine_id,
        "GITHUB_LOGIN": github_login,
        "BASE_BRANCH": base_branch,
        "REPO_SLUG": repo_slug,
        "LOCAL_NAME": local_name,
        "LOCAL_EMAIL": local_email,
        "SYNC_MODE": sync_mode,
        "AUTH_MODE": auth_mode,
        "INSTALL_RUST": "1" if install_rust else "0",
        "INSTALL_PNPM": "1" if install_pnpm else "0",
        "ORIGIN_ACTION": origin_action,
        "NODE_CFG": node_bin,
        "CORE_SSH_CMD": core_ssh_command,
    }
    text = _path_header(assignments)
    text += NODE_DETECT
    text += r"""
GIT_DIR="$(expand_path "$GIT_DIR_RAW")"
WT_ROOT="$(expand_path "$WT_ROOT_RAW")"
KEY="$(expand_path "$KEY_RAW")"
EXPECTED_ORIGIN="git@github.com:$REPO_SLUG.git"
emit expected_origin "$EXPECTED_ORIGIN"
emit sync_mode "$SYNC_MODE"
emit auth_mode "$AUTH_MODE"

# --- bare repository ---------------------------------------------------------
if [ -d "$GIT_DIR" ] && git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  bare="$(git -C "$GIT_DIR" rev-parse --is-bare-repository 2>/dev/null || true)"
  if [ "$bare" != "true" ]; then
    die "$GIT_DIR_RAW exists but is not a bare git repository; refusing to touch it"
  fi
  emit repo_state existing
else
  if [ -e "$GIT_DIR" ]; then
    die "$GIT_DIR_RAW exists but is not a git repository; refusing to touch it"
  fi
  parent="$(dirname "$GIT_DIR")"
  mkdir -p "$parent" || die "could not create parent directory $(home_display "$parent")"
  out="$(git init --bare "$GIT_DIR" 2>&1)" || die "git init --bare failed: $(sanitize "$out")"
  emit repo_state initialized
fi

current_origin="$(git -C "$GIT_DIR" remote get-url origin 2>/dev/null || true)"
if [ -z "$current_origin" ]; then
  git -C "$GIT_DIR" remote add origin "$EXPECTED_ORIGIN" || die "could not add origin"
  emit origin_action added
elif [ "$current_origin" != "$EXPECTED_ORIGIN" ]; then
  if [ "$ORIGIN_ACTION" != "set-url" ]; then
    die "remote origin is $current_origin, expected $EXPECTED_ORIGIN; refusing to rewrite an unexpected remote"
  fi
  git -C "$GIT_DIR" remote set-url origin "$EXPECTED_ORIGIN" || die "could not update origin url"
  emit origin_action updated
else
  emit origin_action kept
fi
git -C "$GIT_DIR" config remote.origin.fetch '+refs/heads/*:refs/remotes/origin/*' || die "could not set remote.origin.fetch"
emit fetch_refspec "+refs/heads/*:refs/remotes/origin/*"

set_config() {
  key="$1"; value="$2"
  old="$(git -C "$GIT_DIR" config --get "$key" 2>/dev/null || true)"
  if [ "$old" != "$value" ]; then
    git -C "$GIT_DIR" config "$key" "$value" || die "could not set $key"
    emit config_changed "$key"
  fi
}

set_config user.name "$LOCAL_NAME"
set_config user.email "$LOCAL_EMAIL"
set_config factkeep.remoteId "$MACHINE"
set_config factkeep.githubLogin "$GITHUB_LOGIN"
set_config factkeep.worktreeRoot "$WT_ROOT_RAW"
set_config factkeep.baseBranch "$BASE_BRANCH"
set_config factkeep.syncMode "$SYNC_MODE"
set_config factkeep.authMode "$AUTH_MODE"

# --- durable auth wiring ------------------------------------------------------
if [ "$AUTH_MODE" = "id_gh" ]; then
  set_config core.sshCommand "$CORE_SSH_CMD"
  emit core_ssh_command "$(git -C "$GIT_DIR" config --get core.sshCommand 2>/dev/null || true)"
elif [ "$AUTH_MODE" = "forward" ]; then
  old_ssh="$(git -C "$GIT_DIR" config --get core.sshCommand 2>/dev/null || true)"
  if [ -n "$old_ssh" ]; then
    git -C "$GIT_DIR" config --unset core.sshCommand || die "could not unset core.sshCommand"
    emit config_changed "core.sshCommand (unset for forward-agent auth)"
  fi
  emit core_ssh_command ""
else
  emit core_ssh_command ""
fi

# --- optional user-space Rust install ----------------------------------------
if [ "$INSTALL_RUST" = "1" ] && ! command -v cargo >/dev/null 2>&1; then
  tmp_rust="$(mktemp -d "${TMPDIR:-/tmp}/fk-rust.XXXXXX")" || die "could not create a private temp directory for rustup-init"
  arch="$(uname -m)"
  case "$arch" in
    x86_64|amd64) triple="x86_64-unknown-linux-gnu" ;;
    aarch64|arm64) triple="aarch64-unknown-linux-gnu" ;;
    *) die "unsupported architecture for user-space rustup: $arch" ;;
  esac
  url="https://static.rust-lang.org/rustup/dist/$triple/rustup-init"
  if command -v curl >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSfL "$url" -o "$tmp_rust/rustup-init" || die "could not download rustup-init from $url"
  elif command -v wget >/dev/null 2>&1; then
    wget -q "$url" -O "$tmp_rust/rustup-init" || die "could not download rustup-init from $url"
  else
    die "neither curl nor wget is available to download rustup-init"
  fi
  chmod +x "$tmp_rust/rustup-init" || die "could not make rustup-init executable"
  "$tmp_rust/rustup-init" -y --default-toolchain none --profile minimal --no-modify-path || die "rustup-init failed"
  rm -rf -- "$tmp_rust"
  export PATH="$HOME/.cargo/bin:$PATH"
  emit rust_installed 1
  emit rustup_version "$(command -v rustup >/dev/null 2>&1 && rustup --version 2>/dev/null | first_line || true)"
else
  emit rust_installed 0
fi

# --- pnpm 12.28.0 under Node 24 ----------------------------------------------
if [ "$INSTALL_PNPM" = "1" ]; then
  if [ -z "$NODE24" ]; then
    die "cannot install pnpm: ${NODE24_ERROR:-no Node 24.x found}; set FACTKEEP_REMOTE_<ID>_NODE_BIN or install Node 24"
  fi
  NODE_DIR="$(dirname "$NODE24")"
  if ! command -v npm >/dev/null 2>&1; then
    die "cannot install pnpm: npm was not found next to Node 24 ($NODE_DIR)"
  fi
  tmp_npm="$(mktemp -d "${TMPDIR:-/tmp}/fk-pnpm.XXXXXX")" || die "could not create a private temp directory for pnpm"
  if ! PATH="$NODE_DIR:$PATH" npm install --global --no-fund --no-audit pnpm@12.28.0 >"$tmp_npm/npm.log" 2>&1; then
    if ! PATH="$NODE_DIR:$PATH" npm install --global --prefix "$HOME/.local/share/factkeep/remote-dev/pnpm" --no-fund --no-audit pnpm@12.28.0 >"$tmp_npm/npm.log" 2>&1; then
      tail -n 20 "$tmp_npm/npm.log" >&2 || true
      die "could not install pnpm 12.28.0 under Node 24 (npm install --global failed; user-space fallback prefix failed too)"
    fi
  fi
  rm -rf -- "$tmp_npm"
  pnpm_path="$(command -v pnpm 2>/dev/null || true)"
  pnpm_version=""
  if [ -n "$pnpm_path" ]; then pnpm_version="$("$pnpm_path" --version 2>/dev/null | first_line || true)"; fi
  emit pnpm_path "$( [ -n "$pnpm_path" ] && home_display "$pnpm_path" || true )"
  emit pnpm_version "$pnpm_version"
  if [ "$pnpm_version" != "12.28.0" ]; then
    die "pnpm activation failed: found '${pnpm_version:-none}', expected 12.28.0 under Node 24"
  fi
  emit pnpm_installed 1
else
  emit pnpm_installed 0
fi

# --- github-mode fetch (direct mode seeds refs from the laptop afterwards) ---
if [ "$SYNC_MODE" = "github" ]; then
  out="$(git -C "$GIT_DIR" fetch --no-tags --no-recurse-submodules origin 2>&1)" || die "git fetch failed (GitHub mode): $(sanitize "$out")"
  emit fetched 1
else
  emit fetched 0
  emit direct_note "direct mode: GitHub fetch skipped; seed refs with the local ref push"
fi
emit status applied
"""
    return text


def verify_refs_script(*, git_dir: str, base_branch: str, expect_heads: bool = True) -> str:
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "BASE_BRANCH": base_branch,
        "EXPECT_HEADS": "1" if expect_heads else "0",
    }
    text = _path_header(assignments)
    text += r"""
GIT_DIR="$(expand_path "$GIT_DIR_RAW")"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW"
fi
emit repo_origin "$(git -C "$GIT_DIR" remote get-url origin 2>/dev/null || true)"
emit repo_bare "$(git -C "$GIT_DIR" rev-parse --is-bare-repository 2>/dev/null || true)"
emit sync_mode "$(git -C "$GIT_DIR" config --get factkeep.syncMode 2>/dev/null || true)"
emit auth_mode "$(git -C "$GIT_DIR" config --get factkeep.authMode 2>/dev/null || true)"
emit remote_id "$(git -C "$GIT_DIR" config --get factkeep.remoteId 2>/dev/null || true)"
emit github_login "$(git -C "$GIT_DIR" config --get factkeep.githubLogin 2>/dev/null || true)"
emit base_branch "$(git -C "$GIT_DIR" config --get factkeep.baseBranch 2>/dev/null || true)"
emit worktree_root "$(git -C "$GIT_DIR" config --get factkeep.worktreeRoot 2>/dev/null || true)"
emit ssh_command "$(git -C "$GIT_DIR" config --get core.sshCommand 2>/dev/null || true)"
emit user_name "$(git -C "$GIT_DIR" config --get user.name 2>/dev/null || true)"
emit user_email "$(git -C "$GIT_DIR" config --get user.email 2>/dev/null || true)"
emit fetch_refspec "$(git -C "$GIT_DIR" config --get remote.origin.fetch 2>/dev/null || true)"
head_ref="$(git -C "$GIT_DIR" rev-parse --verify --quiet "refs/heads/$BASE_BRANCH" 2>/dev/null || true)"
remote_ref="$(git -C "$GIT_DIR" rev-parse --verify --quiet "refs/remotes/origin/$BASE_BRANCH" 2>/dev/null || true)"
emit head_ref "$head_ref"
emit remote_ref "$remote_ref"
if [ "$EXPECT_HEADS" = "1" ] && [ -z "$head_ref" ]; then
  die "remote refs/heads/$BASE_BRANCH is missing after bootstrap; check the local direct push"
fi
if [ -z "$remote_ref" ]; then
  emit warn "refs/remotes/origin/$BASE_BRANCH is absent; worktree create --from origin/$BASE_BRANCH may fail"
fi
emit status ok
"""
    return text

# ---------------------------------------------------------------------------
# Activation probe, shell session and stop-session helpers
# ---------------------------------------------------------------------------


def activation_probe_script(
    *,
    git_dir: str,
    worktree_root: str,
    machine_id: str,
    task: str,
    agent: str = "",
    prompt_needed: bool = False,
) -> str:
    """Read-only probe: repo/worktree state, existing tmux session and agent binary."""
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "MACHINE": machine_id,
        "TASK": task,
        "BRANCH": "rd/%s/%s" % (machine_id, task),
        "AGENT": agent,
        "SESSION": "fk-%s-%s" % (machine_id, task),
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += r"""
resolve_git_dir
WT="$WT_ROOT/$TASK"
emit path "$(home_display "$WT")"
emit branch "$BRANCH"
emit session_name "$SESSION"
REPO_EXISTS=0
if [ -d "$GIT_DIR" ] && git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then REPO_EXISTS=1; fi
emit repo_exists "$REPO_EXISTS"
state="missing"
current_branch=""
if [ "$REPO_EXISTS" = 1 ]; then
  if is_registered "$WT"; then
    if [ ! -d "$WT" ]; then
      state="prunable"
    else
      current_branch="$(git -C "$WT" symbolic-ref --short -q HEAD || true)"
      if [ -z "$current_branch" ]; then
        state="detached"
      elif [ "$current_branch" = "$BRANCH" ]; then
        state="match"
      else
        state="mismatch"
      fi
    fi
  elif [ -e "$WT" ]; then
    state="unregistered"
  fi
fi
emit worktree_state "$state"
emit current_branch "$current_branch"
emit tmux_available "$(command -v tmux >/dev/null 2>&1 && printf 1 || printf 0)"
session_exists=0
if command -v tmux >/dev/null 2>&1; then
  if tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION"; then session_exists=1; fi
fi
emit session_exists "$session_exists"
agent_path=""
if [ -n "$AGENT" ]; then
  agent_path="$(command -v "$AGENT" 2>/dev/null || true)"
fi
emit agent_path "$( [ -n "$agent_path" ] && home_display "$agent_path" || true )"
emit agent "$AGENT"
"""
    return text


def activate_shell_script(*, git_dir: str, worktree_root: str, machine_id: str, task: str) -> str:
    """Create a detached tmux shell session in the task worktree if one does not exist."""
    assignments = {
        "GIT_DIR_RAW": git_dir,
        "WT_ROOT_RAW": worktree_root,
        "MACHINE": machine_id,
        "TASK": task,
        "BRANCH": "rd/%s/%s" % (machine_id, task),
        "SESSION": "fk-%s-%s" % (machine_id, task),
    }
    text = _path_header(assignments)
    text += WORKTREE_PARSER
    text += r"""
resolve_git_dir
WT="$WT_ROOT/$TASK"
emit path "$(home_display "$WT")"
emit session "$SESSION"
if [ ! -d "$GIT_DIR" ] || ! git -C "$GIT_DIR" rev-parse --git-dir >/dev/null 2>&1; then
  die "remote repository is missing at $GIT_DIR_RAW; run bootstrap --apply first"
fi
if ! is_registered "$WT" || [ ! -d "$WT" ]; then
  die "no worktree at $(home_display "$WT"); create it with worktree create --task $TASK --apply"
fi
if ! command -v tmux >/dev/null 2>&1; then
  die "tmux is not installed on the remote; install tmux to use --shell or agents"
fi
if tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION"; then
  emit session_existed 1
  emit session_created 0
else
  tmux new-session -d -s "$SESSION" -c "$WT" || die "tmux new-session failed for $SESSION"
  tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION" || die "tmux session $SESSION was not created"
  emit session_existed 0
  emit session_created 1
fi
emit status ok
"""
    return text


def stop_session_script(*, machine_id: str, task: str) -> str:
    """Stop ONLY the exact session fk-<machine>-<task>; report instead of failing when absent."""
    assignments = {
        "SESSION": "fk-%s-%s" % (machine_id, task),
        "MACHINE": machine_id,
        "TASK": task,
    }
    text = _path_header(assignments)
    text += r"""
emit session "$SESSION"
if ! command -v tmux >/dev/null 2>&1; then
  emit tmux_available 0
  emit stopped 0
  emit reason "tmux is not installed"
  exit 0
fi
emit tmux_available 1
if tmux list-sessions -F '#{session_name}' 2>/dev/null | grep -Fqx "$SESSION"; then
  if tmux kill-session -t "=$SESSION" >/dev/null 2>&1; then
    emit stopped 1
  else
    emit stopped 0
    emit reason "tmux kill-session failed"
  fi
else
  emit stopped 0
  emit reason "session was not running"
fi
"""
    return text

