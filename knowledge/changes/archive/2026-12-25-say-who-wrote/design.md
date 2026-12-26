# Design

## Context

The writer is known where the program runs, and belongs to one commit. A server can write for several agents through one open store.

## Goals / Non-Goals

**Goals:** trace and check again what one agent, model or session wrote. **Non-Goals:** proof, access control, and line by line blame inside a text.

## Decisions

- **The writer is given with each commit.** Rejected: naming it once when the store is opened, because one server writes for many agents.
- **It is what the writer says about itself.** Every help text says so. Nothing may decide access or approval from it.
- **Four plain names, all optional.** Rejected: free fields, which no two agents would fill in alike.
- **A name has at most 200 characters, no control characters, and no space at its ends.** A line break could otherwise forge another line in a Git message.
- **Repeating a fact adds no version, so it does not change the writer.**
- **A vault uses trailers in the commit message.** Rejected: Git notes, which a normal push does not send. Rejected: front matter, which would change people's notes.
- **If a writer says nothing, a store may name whom its storage knows.** In a vault that is the author name of the Git commit, never the address. So notes that people edit by hand have a writer too.
- **The command reads `FACTKEEP_AGENT`, `FACTKEEP_MODEL`, `FACTKEEP_SESSION` and `FACTKEEP_PERSON`, and else `AI_AGENT` and `CLAUDE_CODE_SESSION_ID`**, which Claude Code sets. It never looks for a person's name, address or account by itself.

- **A proven identity will be a second thing beside the author, never the same field.** The owner wants access and scopes by team, role, person and agent. Rights will come from who signed in, which the store's server records itself. If both shared a field, old claims would look like proof. Teams and roles are not names of an author either: they change, and belong to the identity, not to each version. So nothing stored now has to change later.

## Risks / Trade-offs

- [An agent names itself wrongly] → accepted, and said in the help. Accounts will give proof.
- [A session name ends up in a public Git repository] → it is a random number, and the user guide says how to set it.
