# One agent page, one click — C4 and C6

## Why

The owner read the 0.5 onboarding walk and left C4 and C6 ([the comment log](../../../docs/plans/onboarding-ux-comments.md)): the new-agent UI must be the same page and flow as admin’s; and setting up an agent must be one click — built-in starts at once (asking only for a DeepSeek key that is not saved), Claude opens Claude Code or Cowork with the prompt; no Mac chooser, no terminal, no code, no steps. This change implements them on top of C1 (first screen), C5 (access without profiles) and C7 (sign-in links for people).

## What Changes

- **One agent page for every agent — admin included.** Icon, name, one state line, **With** (Built-in / Claude Code / Claude Cowork / Codex / Another), **Model** (no Profile), one primary action, the same tabs, its handbook on the page. Admin’s handbook, its round and the sentence beside its button are the same frame as every other agent; its separate “Set up admin” UI goes.
- **The handbook is on the page and the click is the yes.** For a new built-in agent, preset or admin, the primary button (“Start researcher”, “Start admin”) is the person’s yes to the handbook and the program; a changed handbook asks for a new yes in the same button. “Read it and decide” / `?setup` three steps are no longer how an agent begins.
- **One-click built-in.** With a DeepSeek key saved in Vault: click → a short Starting… state → Works by itself. With no key: one small dialog (password field, a link to where to get a DeepSeek key, Save and start / Not now), the key sealed in Vault and never shown again. Factkeep prepares the built-in runner with defaults: no question of a computer, a command, a code, a download or the daily limit; the default limit is 5 million tokens a day (editable on the runner’s Mac later, not here). On a browser away from the desktop app, a built-in cannot be prepared: the page says so plainly and offers Claude.
- **One-click Claude.** On an approved Claude agent, the primary button is **Open Claude Code** (or Open Cowork). The server builds a prompt that names the space, the agent, how to join and the waiting work, with no key and no Factkeep secret in it. On the desktop app the app opens Claude Code with the prompt (Cowork gets it on the clipboard and comes forward); in a browser a small dialog shows the prompt with **Copy prompt**.
- **A small add-agent form.** Name, what it should take care of, With; presets researcher, writer and builder are one-click adds; admin is already in every space and is not added again; no Profile and no editor page; it lands on the agent’s page ready for the one click.
- **The setup three-step page goes.** Choose the Mac, the `factkeep runner setup` command and its code, Answer there, and the window paste text leave the normal flow; `factkeep runner setup` stays as the advanced terminal path and keeps its questions.
- **A narrow desktop bridge, without a page calling the shell.** A page only calls its server: it asks the server to start a built-in agent or to open a program with a prompt. The desktop app, which is already signed into its own server, watches for those fixed requests and carries them out with the bundled `factkeep` binary and the system’s program opener. A page still cannot call any shell command; only those fixed actions exist.

## Capabilities

This change has no new capability of its own. It updates in place the open changes that own each promise: `built-in-agents` (`offer-built-in-agents`), `agents-as-pages` (`make-agents-ordinary-pages`), `agent-page` (`give-an-agent-its-page`), `marketplace` (`add-from-a-marketplace`), `agent-onboarding` (`bring-a-team-into-a-space`), `web-pages` (`build-the-app-on-a-client`), `agent-sessions` and `agent-wall` (`run-dsh-agents`), `desktop-app` (`open-in-a-window`). No main spec is edited here; `cargo xtask archive` moves them later.

## Impact

- Server: one-click begin/start/prompt reads and actions, the prompt builder, a small in-memory list of fixed desktop requests, admin’s With before its yes.
- CLI and desktop: a non-interactive runner preparation for the click (privacy and download are the click, the key comes from Vault, default limit), and the desktop watcher that starts it or opens Claude Code/Cowork.
- Web: the agent page (`web/app/agents/*`), the add-agent form (`web/app/people`), the first-steps link (`web/app/space/first-steps.tsx`), the Claude prompt dialog and the key dialog.
- Tests, walks and docs: the red web tests, server/CLI tests, desktop tests, the ignored walks, films, README/CHANGELOG and guides.
- Not in this change: cloud accounts, hosted runners, a Claude marketplace or a new join protocol; a limit editable in Settings; a real Cowork install is not required to test the clipboard path.
