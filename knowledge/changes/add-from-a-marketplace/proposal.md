# People add agents and plugins from a marketplace, and see what admin found

## Why

On 30 December 2026 the owner said: "do complete ui for admin, add agent form kind of market place plgin and agent, install dsh and end to end task handling", and that it goes into 0.4.

Looked at on the same day, in 0.3.0 with the real `dsh`:

- **Agents that come with the program are hard to find.** They stand in a window behind **Invite**, one line each. Nobody sees there what one reads, writes or costs.
- **There is no way in the app to add a plugin or an agent from a folder.** Only the command line does it.
- **After a round of admin, its page says only "Finished round".** What it found stands on a page that one has to look for. Nobody can ask for another round there, and "When it starts" does not name the round of each morning.

## What Changes

- **A page, Marketplace,** which opens from Invite, the settings of plugins, DeepAgent and the first steps. It has the agents and the plugins that come with the program, each as a card, and one page for each with what it does, reads, writes and costs.
- **Add** takes one. An agent goes on to its setup, where the one yes is. A plugin waits for its yes on its own page.
- **From a folder:** a person chooses a folder of their computer. If it holds an agent or a plugin, it comes in and waits for a yes.
- **The page of an agent shows its last answer** for each question that a plugin asks it, such as the round of admin, with a button to ask again now.
- **"When it starts" names what a plugin asks it by itself,** and says if that stopped.

## Capabilities

### New Capabilities

- `marketplace`: where a person finds agents and plugins, how one comes in, and what stands on the page of an agent that a plugin asks

### Modified Capabilities

None

## Impact

- **Owner:** `crates/server` for the list and for taking a plugin, `web/app/market` for the pages, `web/app/agents` for the page of an agent. No new crate, library or right
- **It is the first step of `share-plugins`.** Its list has only what comes with the program, and the server fetches nothing

## Not in this change

- **Git addresses, updates and a public list.** They stay in `share-plugins`.
- **The agent of the owner as a choice for admin.** It needs a place to download it from and a licence, and the owner has not decided on them.
