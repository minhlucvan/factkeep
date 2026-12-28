# Design

## What is there today

I read this in the code at `3774503`. The last three lines I also saw happen.

| | |
| --- | --- |
| Place | `place` in `agent.toml` is `sees` or `writes`, for the whole space. The server holds it on every way in |
| Out | It gets no work and writes nothing. No read asks for it |
| Tools | `tools` in `agent.toml`. The server never looks at it. In Claude Code our hook refuses "no" and asks for "asks" |
| Skills | Nothing. `agent.toml` refuses a field that it does not know |
| Settings with a mistake, or not readable | The hook lets a tool through that is set to "no", and says nothing |
| Settings without the tools of this agent | The same |
| Settings gone | The same. The window then looks like one that is no agent |

I ran the hook of a finished program against invented settings in a folder of its own. With whole settings it refused `email` and asked for `Bash`, as promised.

## 1. Whoever is out reads nothing

**It is nearly one check.** Every request of a program goes through `caller::find`, which finds the login and opens the space. There the server asks the team whether this name is out. The team knows that from its index, so it costs no read when nothing was written.

It is one function of the team, `reads_nothing(name)`. `foundation` builds one place that says what a reader sees, in `crates/core/src/walls.rs`. When it joins, a reader for whom `reads_nothing` is true gets `walls.nothing()`, which sees nothing at all. The refusal at the door stays, because it says why.

Two more places need it, or a request that is already open goes on:

- `Caller::check_key`, which is asked before each piece of work and each second while a request waits.
- `Space::seat` in `news.rs`, which tells whoever listens. An agent that is out hears that the space is over, like someone whose login ended.

- **The answer is `out`,** with status 403 and the sentence that is there today. It names nothing of the space.
- **Only `/v1/me` still answers,** so that a program can say who it is and why it stops.
- **It holds for the name,** so for every login of that agent on every computer. A person is never out this way: their login ends.
- **Back in the team,** it reads again with the same login. What it held goes on if the claim still lives.

What it does not do: a file whose download has begun is sent to its end. What the agent read before stays on its computer. And whoever has the login of another agent on that computer can use that one. The guide says to end the computer's login if someone does not trust the computer.

On a store without a server there is no login, so there is nothing to refuse. The rules of the team for work and writing stay as they are.

## 2. Skills

`agent.toml` gets `skills = ["skills/offer", "skills/compare"]`, at most 20.

- **A skill is any page or folder that a person approved.** It cannot be below `agents/`, `handbook/` or `sys/`. So nobody has to put it at a certain place, and there is no new type.
- **The yes to the folder covers which skills,** and not their words. Each skill has its own yes.
- **At the start** the order names each skill with its title, its first sentence and the command that reads exactly the approved version. The words themselves are not in the order: a hook may say 9,000 characters, and 20 skills would push the handbook out. An agent reads a skill when it needs it.
- **A newer version that waits** changes nothing: the last approved one is named, with a line that a newer one waits.
- **One that nobody approved,** that lost its yes, is in the trash or gone, is not named as a skill. A line says which one and why.
- **A skill that moved** is found at its new address, as links are today.
- **The page offers** the approved pages below `skills`. That is only what it offers: the server also takes other approved pages, and a folder can name them.
- **One that the agent may not see** comes with the wall for reading. It is not named to the agent, and the person who gives it is told.
- **"Used by"** is worked out from the approved folders of all agents that are not out. It is stored nowhere. A skill that waits in a new version of a folder does not count.
  - `GET /v1/page` gives it as `used_by`, the keys of these agents in order. Each page below `skills` has it, with an empty list if no agent uses it yet. A page elsewhere has it only if an agent uses it. So a field that is missing never means "nobody".

**An older program and the new field.** A command line from before refuses the whole `agent.toml` because of `skills`, and `Office::seat` turns that into "no tools are set". So a "no" would be lost in silence. In this change a file that cannot be read stops the start with a sentence. For programs from before, the server must refuse to serve the old start, or the first release has the field from the beginning. 0.1 is the first release, so the second holds if this lands in 0.1.

## 3. Changing it on the page

**Who may:** the person who looks after this agent, and whoever may manage the space. The design says "Only who looks after this agent can do that". Everybody else is refused, also if they may approve.

One action, `agent.change`:

| Field | |
| --- | --- |
| `agent`, `saw` | Which one, and the version that the person read |
| `skills`, `tools`, `place`, `window` | What it should be from now on. What is left out stays |
| `yes`, `shown` | Whether this is also the yes |

- It writes a new version of the folder in which only `agent.toml` is different. The handbook and all other files stay byte for byte.
- **The yes in one step** is allowed if the person may also approve and the version that they read is the approved one. If something else waits in that folder, a yes here would also approve that. So the change is saved, and the page asks for the yes to all of it.
- Without the yes the change waits, and the approved version goes on to count. This is so for a "no" too. The page says it in one line, because a person who presses "no" expects that it holds.
- An agent cannot use this action. It hands in its folder as today, and that waits.
- `agent.toml` is written anew from its fields, so a comment in it is gone in the new version. The old version keeps it. A library that keeps comments is not here, and I add none.

### Giving an agent to another person

Today nobody can change who looks after an agent. The server works it out from the logins: it is the person through whom the agent logged in last. So it is in the file with the keys and has no history.

- `_member` gets the field `owner`. If it is there, it counts, else the login does as today. Each change is a version with who and when, so the history tells it, and the journal gets a line.
- One action beside the other, `agent.give`, with `agent`, `to` and the version of `_member` that was read. It is apart from `agent.change` because it changes no handbook and needs no yes.
- **Who may:** the person who looks after it now, and whoever may manage the space. An agent never can.
- **To whom:** a person with a good login in this space who may work.
- Everything that asks who looks after an agent asks one function: this page, the list of people and agents, a new login of the agent, and who decides about what it tries. So the server gives `with_carers` this answer.
- `member.place` writes `_member` too, and must keep `owner`.

**The logins of before end.** They belong to the computer of the person before, who would otherwise still have the agent at work. The new person starts it on their own computer.

- **It is one act, although there are two files.** The facts and the keys cannot be written in one commit. So the commit of `_member` decides: a login of an agent is good only if it came through the person in `owner`, and was made after the agent was given to them. The door asks this at the same place where it asks for "out". The rows in the file with the keys are ended afterwards. If the server stops in between, they are worth nothing already.
- **So a new login by the person before,** made at the same moment, does not survive either: it came through the wrong person. And if Ana gets the agent back later, her old logins stay ended, because they are older than that.
- **Work that it holds goes back in the same commit,** as when a claim ends.
- **The page says it before:** how many logins end, on which computers, and which work goes back. The action names the version that was read, and the logins are counted again when it is written.
- **The name stays the same agent.** `keep-one-tree` 5.1 wants a word when a name that had a key before gets a new one. Giving the agent away is that word, for the new person and for nobody else.
- **The desk goes along,** because it belongs to the agent. The new person can read it then, and whoever gives the agent away is told so before.
- **Without `owner`** the last login counts, as today. The first change writes it.

## 4. Tools, and who stops them

The page shows each tool with one of three sentences. The server works out which one, so the app and the command line say the same.

| `held_by` | When | On the page |
| --- | --- | --- |
| `server` | It is a tool or a bundle here, and set to "no" | Factkeep stops this |
| `window` | Any other tool that is set to "no" or "asks first" | Claude Code asks or refuses, if our plugin runs there |
| `told` | A tool of our bundles that "asks first", and everything that is "alone" | The agent is told |

The hook knows the names that Claude Code uses, such as `WebFetch`. "Website, live" matches none of them, and the server cannot know that. So beside `window` the page also says which name is looked for.

**At `Team::query`** the server refuses with the new error `tool_no`, before any task is made:

- The name in `agent.toml` can be the key of the tool, the key of its bundle, or only the last part, such as `lines`. Capitals do not count. If several match, the strictest one holds. So a "no" that the page shows is never carried out by us, however it was written.
- A tool that must run first counts too. If the agent may not use that one, the whole question is refused and the message names it.
- A bundle that moved is found by its old name.
- The decision about the folder of the agent is expected in the same commit. So a "no" that a person approves in that moment is not passed by.
- A person is not held to it, and neither is an event that starts a tool by itself.

**A way around that stays:** the agent can ask another agent to use the tool. That one has its own list. The page of a bundle tool says "stops this agent".

**The start order names the tools,** because today it prints only `AGENTS.md`. The words are ours, and the names come from the approved folder.

## 5. The hook

**If it cannot know, it asks.** The start writes a small mark for the window beside its other files, outside of `agents.json`. The hook then has four cases:

| The mark | The settings | The hook |
| --- | --- | --- |
| There | Whole | As today |
| There | Damaged, not readable, gone, or without this agent | It refuses what the mark has as "no", and asks a person about everything else. It says to run `factkeep start agent NAME` again |
| Not there | Whole | As today: silent if the window is no agent |
| Not there | Damaged | Silent |

The last line is on purpose. A window that is no agent must not notice the plugin, and a damaged file must not stop the person's own work. The mark holds the address, the agent, and the tools that were "no" at the last start. The hook never says that a tool is allowed: it refuses, asks or is silent, and then the rules of Claude Code decide. A window that set `FACTKEEP_AGENT` counts as marked, but it has no list of its own, so there everything is asked. On a store without a server it is silent, because no agent can be started there. So that an agent that only logged in is not asked about everything, `factkeep login --as NAME` also keeps what its approved folder says about tools. If someone deletes both the mark and the settings, nothing on that computer can tell any more.

The damaged settings come before the rest of this change, because they break a promise of today. `verification.md` has what a finished program did.

**A new "no" reaches an open window.** Every answer of the server to an agent has the version of its folder that counts, in one header. The command line kept the version together with the tools. If they differ, it reads the approved folder again and keeps the new list, and then the hook has it. The server knows the version from its memory, so this costs one line in each answer and one read after a change.

A window that waits for work asks the server all the time, so there it takes seconds. An agent that works for an hour without asking gets it with its next `factkeep` command. One that uses only MCP has no command line that could write the list, so the page says "from its next start or its next `factkeep` command".

## Files

| Crate | New | A few lines in |
| --- | --- | --- |
| `contract` | | `src/member.rs` |
| `team` | `src/outfit.rs` (skills, who uses them, who stops a tool, the change, giving an agent away), `tests/outfit.rs` | `src/members.rs`, `src/querying.rs`, `src/error.rs`, `src/shapes/spaces.rs`, `src/lib.rs` |
| `server` | `src/api/actions/agents.rs` | `src/caller.rs`, `src/keys.rs`, `src/login.rs`, `src/members.rs`, `src/app.rs`, `src/news.rs`, `src/refused.rs`, `src/api/table.rs`, `src/api/reads/people.rs`, `docs/openapi.json` |
| `cli` | `tests/server/outfit.rs`, `tests/server/out.rs` | `src/start.rs`, `src/hook.rs`, `src/settings.rs`, `src/team/office.rs`, `src/orders/agent.md`, `src/orders/once.md`, `tests/server/hooks.rs` |

`querying.rs` and `members.rs` belong to nobody else that I know of. The app comes after 3.1, against `docs/openapi.json`. Agreed with works-app, whose page it is: the parts for skills and tools go into a new `web/app/agents/outfit.tsx`, and `agent.tsx` gets only the lines that place them, one entry in "···" to give the agent to someone, and `owner` from the line of the agent. An entry that the person has no right to does not show. The line "Used by" on the page of a skill is drawn by works-app.

## New words for the older requirement

For "Tools are not promised" in `bring-a-team-into-a-space`: "The page of an agent SHALL say of each tool who stops it: the server, a hook in its window, or nobody. It MUST NOT call a tool stopped that the server would carry out." This promises more than before, and takes nothing away. They go into that change together with 3.1, when the server sends `held_by`, and not before: until then the page cannot keep them. The scenario there then speaks of a tool that is not one of our bundles.

The sentence below the tools in `web/app/agents/agent.tsx` calls every tool an instruction and no lock. That is true until the server refuses one. team-kits draws the new one, so 2.4 and 3.1 reach the app together with it.

## Decided

Decided by the lead on 28 December 2026:

1. Skills come at the start as a list with a command, and not with all their words. The other way was to put short skills into the order whole, and a hook may say only 9,000 characters.
2. A "no" to a tool waits for a yes like every change.
3. Someone who may approve can change and say yes in one step, if nothing else waits.
4. Only who looks after the agent, or may manage the space, changes it.
5. The logins end when an agent is given to another person, and `owner` goes into `_member`.
