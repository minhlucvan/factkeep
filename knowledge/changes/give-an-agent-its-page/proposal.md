# The page of an agent: skills, tools, and who is out

## Why

The design shows the page of an agent with its skills, its tools and its places, and a person changes them there. Today a person can only see the tools and one place, and an agent has no skills at all.

Two things are also weaker than they look. An agent that a person took out of the team can still read everything while its login lives. And a tool that is set to "no" is let through in silence when the settings on that computer are damaged.

## What Changes

- **Whoever is out reads nothing,** from its next question on.
- **An agent has skills.** They are a list of pages in its folder. It gets the approved version of each when it starts, and each skill says who uses it.
- **A person changes skills, tools and the place on the page.** A yes makes the change count.
- **An agent can be given to another person,** who looks after it from then on.
- **Each tool says truthfully who stops it.** The server refuses a tool of our own plugin bundles that is set to "no".
- **The hook asks if it cannot know.** And a new "no" reaches an open window soon.

## Capabilities

### New Capabilities

- `agent-page`: what a person gives an agent on its page, what the agent gets of it, and who holds it to that

## Impact

`crates/contract` gets one field, `crates/team` the rules, `crates/server` the door and the ways in, and `crates/cli` the start and the hook. The app draws it in `build-the-app-on-a-client`. No store changes, and no library is added.

The requirement "Tools are not promised" of `bring-a-team-into-a-space` says that every tool is an instruction and no lock. That is no longer true for tools of our bundles. `design.md` has the new words, which the owner of that change puts in.

## Not in this change

- Places for each space or folder. They come after the wall for reading.
- A lock on any other tool. An agent with a shell can go around everything that runs on its own computer.
- A question that waits for a person when a tool "asks first". The agent is told to ask, and the page says so.
