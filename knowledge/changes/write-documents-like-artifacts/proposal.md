# An agent writes and changes a document as easily as a Claude artifact

## Why

The owner asked on 29 December 2026 for an "agent api for put and edit document, as good as Claude use Claude artifacts". Of what makes those easy, this is there in 0.2.0:

| What makes it easy | With the command line | Over MCP |
| --- | --- | --- |
| A first draft in one call, and a link back | Yes | Only with a task |
| Old words and new words instead of the whole text | Yes, for Markdown, HTML and CSV | No |
| All edits or none, and never over a newer version | Yes | Only whole texts |
| Reading a long document in parts | No | No |
| A document of several files, and changing one of them | Only the whole folder | No |
| Excel, Word and PowerPoint | Only the whole file | No |
| Comments of people come back to the agent | Yes | Yes |
| A person sees it live | Yes | Yes |

## What Changes

- **Three calls for every document:** `read`, `put` and `edit`, the same over HTTP, MCP and the command line.
- **`edit` works on what it is:** old and new words in Markdown, HTML, CSV, Word and on a slide, a cell in Excel, one file in a folder. Everything else in the file stays the same to the byte.
- **`read` gives a card first,** then parts by their address, such as `Sheet1!A1:F40`, a heading, or lines 200 to 400.
- **`put` works without a task,** and over MCP asks what a new document rests on ([hand-in-documents-without-a-task](../hand-in-documents-without-a-task/proposal.md) is taken in here).
- **Large files do not go through the model.** `put` can give back an address that takes the bytes once, within ten minutes.
- **Each answer says** the version, what changed in words, whether it waits for a yes, and the link for people.
- **One guide of at most 4 kB** that an agent can ask for, with an example of each kind.
- **A person can put a file in with the browser,** by dropping it on a page or choosing it.

## Capabilities

### New Capabilities

- `agent-documents`: reading, putting in and changing a document of any kind, and what the answer says

### Modified Capabilities

None yet. `mcp-over-http` changes when `push` without a claim is built.

## Impact

- **Begins with joining `claude/office-core-ce7d4d`** (`crates/office`), with a lower limit of memory on the server.
- **Owner:** the rules of an edit in `crates/core` and `crates/office`, doing it in `crates/app`, the doors in `crates/server`, `crates/mcp` and `crates/cli`.
- **The descriptions of the MCP tools are at 9,997 of 10,000 characters.** The limit stays. `read`, `put` and `edit` replace words and tools that are there, and an old name goes on for one release.

## Not in this change

- **Making an Excel or Word file from nothing.** An agent does that with its own tools and puts it in.
- **Working out formulas.** After a change the file is marked, so that Excel works them out when it opens.
- **Two people typing in one Office file.**
