# Agents find and explore what a space knows

## Why

An agent that comes into a space must find the handbook, a policy, a price or the state of a contract, and must know which of them it may rely on. What a space knows now comes from people, connectors and agents, so there will be much more of it, and most of it will be approved by nobody.

Three things are missing today:

- **No overview.** An agent needs the right words before it can find anything. Nothing tells it what is there.
- **Two searches that differ.** Over MCP, `find` looks through facts and gives them in the order of their addresses. The search with the best page first is only at `/v1/find`.
- **Only words.** Someone who asks for "parental leave" does not find a page that says only "time off after a birth", or one in another language.

The owner asked on 28 December 2026 for a data architecture for this, with a vector database, Postgres, a cache and text search in mind.

## What Changes

- **A map of the space.** One short answer says which places there are, what each is for, which types of pages and which sources, and how much of it is approved or stale.
- **Rules come by themselves.** The approved handbook and policies that hold for a scope are named with the task and in the map. An agent need not think of searching for them.
- **One search for pages and facts,** with words, filters on place, type, property, source, writer and state, and the passage that fits.
- **Each hit says how far it can be trusted:** approved or not, stale or not, which source it came from, and whether a person, an agent or a connector wrote it. Approved hits stand apart from the others, so a busy feed cannot bury the handbook.
- **Search by meaning, as an option, and only if a test shows that words miss too much.** It is one more copy beside the index. It is off until a person names the program that makes the vectors.
- **SQLite stays.** No vector database, no Postgres and no cache server now. The [design](design.md) says at which measured point each would come.

## Capabilities

### New Capabilities

- `space-map`: what an agent learns about a space before it searches, and which rules reach it
- `finding`: one search over pages and facts, its filters, its order and what each hit says about itself
- `meaning-search`: what search by meaning may do, what it may never do, and what happens without it

### Modified Capabilities

None yet. `asking` and `page-search` keep what they promise. If `find` over MCP changes its order, `asking` is changed in this plan before that is built.

## Impact

- **Owner of the change:** `crates/server` for the copies, `crates/core` for the pure rules of order and trust, `crates/contract` for the shapes, `crates/mcp` for the tools. No new crate and no new import rule for parts 1 to 3
- **It needs** `save-the-index` (its table `says`, links and stale chains), `describe-properties` (types and properties), and `keep-one-tree` (rights on a place)
- **It serves** `add-sources`: what connectors bring is marked as such. Raw items stay in the tray, as planned there
- **Limits that are nearly full:** the descriptions of the MCP tools. So there is one new tool, `map`, and `find` gets more fields

## The owner decides

[Vision](../../Vision.md) says that Factkeep is no vector database and no tool that calls a model by itself. Parts 1 to 3 keep to that. **Part 4 does not:** the server would send text to a program that makes vectors. Only the owner changes the Vision.

## Not in this change

- Answers written by a model. The agent that asks is the model, and it gets passages with their sources
- Searching the raw items in a tray from the server
- Reading PDF and Office files. A processor does that, and its text is then found like any other
- A graph database. Links, sources and the tree are tables in the index
- One search over several spaces. A space is a wall
- A store on Postgres. It stays on the [Roadmap](../../Roadmap.md) until a user needs it
