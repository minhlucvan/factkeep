# Design

## Context

Agents guess before they read. A guess that is clear should work. One that could mean two things must be refused.

## Goals / Non-Goals

**Goals:** fewer characters to read before and during the work. **Non-Goals:** new commands, fuzzy matching of names, and a shorter page for each command, which people use to look things up.

## Decisions

- **`get` without a key answers, up to 50 facts.** Rejected: always naming `find`, which costs a call and gives rows without evidence, so agents then get each fact again. Rejected: cutting the answer off, because `get` has no field that says so and an agent would take a part for the whole.
- **A folder or everything comes with its number of facts.** A small model that counted the list itself was wrong in 2 of 10 runs. `get` with keys keeps its shape.
- **A folder with bad notes lists them in `unreadable`,** as `find` does. A key named in full that cannot be read stays an error, also next to a folder.
- **A batch accepts the option names beside its own names.** Rejected: renaming, which breaks batches that exist. Rejected: only better errors, because the second try costs as much as the first. Giving both names of one thing is refused, since one of the two would be lost.
- **`quote` alone is refused,** and with several sources too, as on the command line. Nobody could tell which source it quotes.
- **The help page is written by hand.** The generated one has room for one line for each command and no examples. A test compares it with the program, so a new command or option cannot be forgotten, and runs every example.
- **The MCP tool describes only the names it had.** It accepts the others without a word, because describing them costs every session characters.
- **MCP `get` stays without folders.** Its `find` already lists everything in short rows.

## Risks / Trade-offs

- [Two names for one thing] → each document uses one: the batch names of today for JSON, the option names for options. The other only spares a refusal.
