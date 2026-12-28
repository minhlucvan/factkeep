# Sources stream into the store

## Why

What a team must know keeps arriving somewhere else: in feeds, drives, repositories, other programs, and the sessions in which people work with their agents. Today someone has to notice it and type it in, so most of it never becomes a fact, and nobody sees when its origin has moved.

The owner asked on 27 December 2026 for one component that keeps taking in information through connectors, with Claude sessions as one source among several. The [plugin standard](../../decisions/D-plugin-standard.md) already says what a connector and a processor are. Neither is built.

## What Changes

- **A source is set up once and approved by a person.** It says which connector reads what, how often, and which scope its facts go to.
- **A connector fetches what is new.** It is a small program in a bundle, in any language. It gets its settings, an empty folder and a bookmark, and gives back items and a new bookmark. The runner starts it every few minutes.
- **Items stay in a tray,** a folder on the computer of the runner. The store gets one short entry for each round, and never the content. What looks like a key or a password is held back.
- **A reader turns items into proposed facts.** It is a script or an agent, and it reads many items at once, within a limit for each day. Each fact has a quote, and the runner checks that the item really says it.
- **One yes can cover a source and its facts.** The file of a source can hold a mandate, as [accept-by-mandate](../accept-by-mandate/proposal.md) plans it. Then facts that pass its checks count at once, and a person sees only the exceptions. Without a mandate each fact waits.
- **A fact rests on its item.** If the item changes or goes away, the fact says so.
- **Five connectors:** RSS, Claude sessions, Git, a REST API, and a folder that another tool fills, such as `rclone` from a drive.

## Capabilities

### New Capabilities

- `sources`: how items come in from outside, in rounds that lose and double nothing
- `source-reading`: how items become proposed facts with checked quotes
- `claude-sessions`: what may leave the sessions of a person, and what never does

### Modified Capabilities

None. A workspace without sources works as before.

## Impact

- **Owner of the change:** `crates/cli`, which has the runner, for the tray and for starting programs. The shapes go to `crates/contract`, the pure rules to `crates/core`, and the writing to `crates/team`. The page is in `crates/review`, and the check of who can read a space in `crates/server`.
- **No new crate, no new import rule and no new dependency.** The connectors are scripts in `kits/sources`, and use only what Python brings.
- **It needs `run-plugin-bundles` first:** the runner, the two approvals and the tasks for questions. Part 3 also needs parts 1 and 2 of `accept-by-mandate`.
- **One rule becomes wider:** the runner may start a connector every few minutes. Today it knows only a time of day. The proposed decision is [D-sources-come-in-rounds](../../decisions/D-sources-come-in-rounds.md).

## Not in this change

- **Receiving items that others send,** such as webhooks. It opens a door on the server and needs a key that can do nothing else, so it is a change of its own, after this one.
- **Sharing something from a private source with a team.** Until then, a private source works only in a space that one person has.
- **Reading PDF and Office files.** They can be fetched, and wait until a processor for them exists.
- **Search through the raw items.** Other tools do this well, such as Funes for sessions.
- **Writing back to a source,** and live streams that are faster than one round a minute.
- **Copying code.** Git stays the home of code, and a commit is only an item.
