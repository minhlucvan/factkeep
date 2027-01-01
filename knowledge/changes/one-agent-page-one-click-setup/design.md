# Design

## One page for every agent

`web/app/agents/front.tsx` is the only agent page. `Run` (a plugin runs it) and `InWindow` (a person opens it) keep supplying the facts of how it runs, but the header, properties and actions are one template: face, name, one state line, **With**, **Model**, the primary action, tabs, handbook. `With` has four words: **Built-in** (`plugins/dsh`), **Claude Code** (`claude-code`), **Claude Cowork** (`cowork`), **Codex** (`codex`); anything else is **Another**. Admin is Built-in: its seed folder has `window = true` (so an old space keeps working) but the page reads it as Built-in because admin becomes the kit’s built-in agent at its first yes (`offered::begin` → `renew`). A read tells the page that an agent will run built-in before the yes; it does not pretend the harness, round or skill are approved yet.

The primary button follows the state: **Start <name>** when the handbook is not approved yet (admin, preset, custom); **Open Claude Code** / **Open Cowork** for a window agent that is approved; **Start it** for a built-in approved agent whose runner is not ready; **Works by itself** when it runs. A changed handbook turns the primary button into **Start <name>** again: the click is the new yes. An approver or a manager only; a reader sees the facts and no button. Choosing Claude or Cowork for a new agent is a With choice in the small add-agent form.

## One click

For a built-in agent the server checks the person’s yes with the same rules as before (`agent.begin`: own person key, approve or manage, the folder version that was read). The click is that yes; nothing starts before it, no background job starts an agent, and the version check is kept (`as_read`). Before the yes the page asks the agent’s access (`/v1/agent/access`): when `key_ready` is false it opens the DeepSeek key dialog first — password field, link to <https://platform.deepseek.com/api_keys>, **Save and start** / **Not now**. Save uses the vault’s add action for the DeepSeek provider, then the same click continues. Not now leaves the agent as it was and the page says **Needs a DeepSeek key**. The key is sealed in Vault, never in a page response or log; the router keeps adding it, so the agent never holds it.

After the yes the page asks the server to start the agent: `POST /v1/do/agent.start` records a fixed request for this server’s desktop app (`runner-start`, agent). The desktop app watches with `GET /v1/desktop/next` (its own server, its own window session). On a request it runs the bundled `factkeep runner setup <agent> <address>` in a new non-interactive form: privacy and the download are covered by the click, the key is read from the agent’s model and Vault (`runner/access.rs`), the daily limit is the default 5,000,000 tokens, walls are tried, `runner.toml` and the LaunchAgent are written as before, and no question is asked. It reports through `POST /v1/do/desktop.done` (`ok`, or the plain sentence why not). A request is remembered only while the desktop is there; if no desktop has been seen for a few seconds, `agent.start` says so and the page says plainly that a built-in agent runs by itself in the Factkeep app on a Mac and offers Claude. A browser away from the app cannot prepare a runner and does not pretend to.

The start request and the desktop’s presence live in the server’s memory: a restart loses a pending request (the page offers Start again) and nothing secret is stored. Requests expire after a minute; the desktop marks each done so one click starts one thing. The endpoint takes only fixed actions: `runner-start` for a built-in agent and `open` for a program with a prompt. The desktop opens only a fixed set of programs (Claude Code, Claude Cowork, Codex) and runs only the bundled `factkeep`; a page still calls no shell command, so `desktop-app` “A page calls the shell” stays true. A page may ask the server to record a request, which a signed-in person of that workspace asked for — never an arbitrary command or path.

## Claude: the prompt

`POST /v1/do/agent.prompt` (approve or manage, own person key) returns the prompt text and records an `open` request when a desktop is there. For a window agent that is not approved yet the page first makes the same one-click yes the old window flow made (`agent.window`, version-checked) and then asks for the prompt. The server builds the prompt in `start.rs`; it names the space and its address, the agent (`agents/<name>`), how to join with the existing command (`factkeep login <space address> --as agents/<name>`, with what to do if a code is shown), the waiting work (`Set up this space` when C3 creates it, or the agent’s waiting tasks) and to read the handbook first. It holds no Factkeep key, no provider key and no person’s name. The desktop opens Claude Code with the prompt (or puts it on the clipboard and brings Cowork forward); the browser dialog shows the same text with **Copy prompt**, and says that Claude works while its window is open and that what it reads goes to Claude’s maker.

## The add-agent form and first steps

**New agent** (from Members, the palette, or Settings → Agents) is one small form: **Name**, **What should it take care of?**, **With** (Built-in / Claude Code / Cowork; Codex and Another under With). The presets researcher, writer and builder are one-click adds that make the agent and land on its page, ready for Start. Admin is already in every space and is not offered again. The old editor page, its Profile field and “Let admin write its handbook” run leave the normal way; “One that I already have” stays a way into the form. The space’s first-steps list points at admin’s page for Start instead of carrying its own Set up admin form; the join-code page `/start` stays for `factkeep login` and the advanced path. Today’s “Set up this space” link stays.

## What stays

Every rule about access (C5), the wall, the daily limit held outside the agent, the provider key never reaching an agent, a tools-only secret staying out of its environment, a person saying yes before an agent starts, a used agent keeping what it had, the admin round at 06:00 UTC, and the advanced `factkeep runner setup` questions. Old window agents stay window agents; old built-in agents stay built-in; a space that already said yes to admin keeps its approval and its person-edited words.

## Rejected

- **Letting a page call the desktop directly.** It would reverse `desktop-app` “A page calls the shell”. The desktop watches fixed server requests instead, signed in as itself.
- **Starting the runner from the server process.** The server crate does not run programs, and the runner must keep running when the app quits; the desktop (with the bundled CLI) owns it.
- **Asking the download, privacy or limit in the click.** The click is the yes to all of it; the page says plainly what is read and where it goes beside the button. The advanced command keeps asking.
- **Keeping a Profile row or a Mac chooser.** C5 removed profiles; C6 removed the Mac chooser.
- **A fresh join protocol for Claude.** This change reuses `factkeep login` / `factkeep start agent`; the prompt says what to do if a code is shown. A code-free join for a computer is a later change.

## Open risks

- The desktop watcher and the non-interactive runner setup are the biggest engineering move; the download of the harness can take minutes. The page shows Starting…, keeps the request, and offers Start again after a failure with the plain sentence.
- A desktop app that is not running leaves a built-in agent unstartable from the browser; the page says so and offers Claude. A CLI-started local server on the Mac is treated like a browser for built-in.
- The daily limit is not editable in Settings yet; the runner keeps the 5M default and the runner’s Mac settings remain the one place to change it (advanced).
- `cowork` is treated as a window program whose prompt goes on the clipboard and whose app the desktop opens; a missing app gives a plain sentence and Copy prompt. Codex stays under With as before.
