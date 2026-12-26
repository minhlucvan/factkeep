# A login for people and a login for agents

## Why

Today there is one login for all: whoever has a key gives it to `factkeep login`. So a person must make a key for each agent and carry it there by hand. And after a person logs in, their whole key stands on that computer as plain text. An agent that runs there can use it, and then it approves its own work as that person.

The owner asked on 26 December 2026 for two ways: one for people and one for agents. An agent whose owner is already logged in gets its own identity by itself.

The owner accepted this plan on 26 December 2026, with decisions in the browser after a normal login.

## What Changes

- **A person logs in** with their own key, in the browser or with `factkeep login ADDRESS`. The command line does not keep that key. It swaps it for a login of this computer, which has the person's name and at most the role `work`, and ends after 90 days.
- **An agent logs in** with `factkeep login --as agents/researcher`. It needs no key. The login of its owner on this computer vouches for it, and the server gives it a key of its own with at most the role `work`.
- **A name belongs to its first owner.** Another person cannot take it. A person who may manage can.
- **The server knows whose agent it is.** The app and the log show it. When the key of a person ends, every login and agent that came from it ends too.
- **Deciding needs the person.** Approving, refusing, answering and managing work in the browser, or with the person's own key in `FACTKEEP_KEY`, and not with the login of a computer. **This changes what works today:** after `login`, `approve` in the terminal no longer works by itself. It prints the address of the page where one press does it.
- **The page for signing in is for people.** It refuses the key of an agent and says how an agent logs in.

A key that is made by hand works as before, for example for an agent on a computer where its owner never logs in.

## Impact

- Specs: server, team-commands, team-app
- Crates: `server` for keys and who owns them, `cli` for the two logins, `review` for the page
- The file `keys.db` gets a new format. A server updates it at its first start
- Guides: server, agent-team, commands, for-agents, `SECURITY.md`

## Not in this change

- Passwords, and signing in with Google or another company. The key stays what a person signs in with.
- OAuth, which a connector on claude.ai needs.
- A wall between programs of one person. A program that runs as you can read your files and use your browser. This change takes the right to decide out of the files.
