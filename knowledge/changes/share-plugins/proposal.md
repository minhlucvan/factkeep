# People build, share and add plugins as freely as in VS Code

## Why

The owner asked on 29 December 2026 for a platform that is "open enough to be like vscode", so that people build and share agents, connectors, scripts, mandates, views and apps, and the community closes the gaps to Notion, Obsidian and others.

Looked at on 29 December 2026:

| | Open to everybody | Says what a plugin may do, and holds it to that | Runs on your own computer |
| --- | --- | --- | --- |
| VS Code | Yes | [No permission model](https://socket.dev/glossary/ide-extension-security) | Yes |
| Obsidian | Yes, [over 4,000 plugins and themes](https://obsidian.md/blog/future-of-plugins/) | [No, a plugin has the access of the program](https://obsidian.md/help/plugin-security) | Yes |
| Notion | Code runs [on their servers, for credits](https://www.notion.com/blog/introducing-developer-platform) | Partly | No |
| Registries of agent skills | Yes | No. [Hundreds of harmful ones were found](https://unit42.paloaltonetworks.com/openclaw-ai-supply-chain-risk/) | Yes |

**Nobody there has all three, and we already have most of the parts:** versions, one yes for one version, rights for each scope, the runner, and plugin bundles. What is missing is that one plugin can hold everything, and that it goes from one team to another.

## What Changes

- **One plugin can hold any of these:** agents, tools, connectors, mandates, kinds, views, playbooks, and later scripts in the box and apps. It is the folder with `plugin.toml` that is there today, and the folder of [keep-a-space-as-code](../keep-a-space-as-code/proposal.md). There is no second form.
- **Add one from a folder or a Git address:** `factkeep plugin add ADDRESS`, or a button in the app. No account and no server of ours is needed.
- **Before the yes a person reads in plain words** what it brings, what it reads, what it may change, where it may send things, and which parts run as a program on their computer.
- **What it says is what it can do.** Views, kinds, rules and scripts in the box are held to it by the system. A part that runs as a program cannot be held to it fully, so it says so in one plain line and is off until a person turns it on.
- **An update never comes by itself.** It shows what is new, above all new rights, and asks again.
- **Taking one out** leaves the pages of the people as they are.
- **Making one is quick:** `plugin new` gives a working example, `plugin try` runs it in a space that is thrown away, `plugin check` says what is wrong. An agent can do all three.
- **The directory is a list in a public Git repository,** later with a page to search it. Everybody can propose an entry, copy the list, or point their own space to another one, such as the private list of a company.

## Capabilities

### New Capabilities

- `shared-plugins`: what a plugin can hold, how it is added, updated and taken out, what a person is told first, and how others find it

### Modified Capabilities

None yet. `plugin-bundles` and the parts of a space keep what they promise.

## Impact

- **It needs** the views and kinds of 0.3 and `keep-a-space-as-code`. Scripts and apps follow with 0.4.
- **Owner:** the form in `crates/contract`, the rules in `crates/core`, adding and taking out in `crates/team`, Git in `crates/cli`. The server fetches nothing by itself.
- **Going public is a step of its own** and stays with the owner. All but the public directory can be built and tried before.

## Not in this change

- **Paying for plugins, stars and reviews.**
- **A server of ours that everybody depends on.**
- **Counting what people use.** We count nothing that they do not send themselves.
