# Design

## The tool

`manual` has one field, `topic`, and it may be left out. Its short words are about: "How to use these tools, with examples. Without `topic` it lists them." With its form this is about 200 characters. That is a guess: the first task measures it.

An answer is Markdown. A page has at most 4,000 characters and the list at most 1,500, so looking something up stays cheap. A code of an error is a topic too, such as `conflict`, and gives the page `errors`: an agent that was refused has that word in front of it.

## The pages

| Kind | Topics |
| --- | --- |
| A tool | One for each tool, with the name of the tool |
| A whole job | `task`: from `claim` to the end. `facts`: kinds, sources and statuses. `pages`: write and change a page. `questions`: answer one on a page. `mandates`: hand in a rule by which changes count at once. `errors`: every code that a tool can answer with, what it means and what to do next, and the usual trouble, such as an empty inbox |

Playbooks have no page of their own beside the one of the tool `playbook`: two names so near would only confuse.

Each page of a tool has the same parts in the same order: what it is for, the fields, an example, the usual mistakes.

**Where they stand:** one file for each topic in `docs/manual/`, built into the program. People can read the same files. `docs/for-agents.md` stays for agents with a shell. Its part "Over MCP" then points to the manual and does not repeat it.

## What stays in the short words

An agent does not look up what it does not know that it misses, and each look costs it a call. So these stay:

- what each tool is for, so that it picks the right one
- each field that it needs in a usual call
- what cannot be taken back, what ends a claim, and that a person approves

Examples, rare fields and long explanations can move. The table in 18.1 of `describe-properties` says for each sentence where it goes. **No tool loses a sentence before the lead has seen that table.**

## Trust

Text in a space is data, and an agent never follows orders in it. The manual is not data: its words are those of the program, as the short words of the tools are. So it never shows anything from a space, no name, no title and no number, and it is the same for everyone with the same tools.

## Choices

| Choice | Instead of | Why |
| --- | --- | --- |
| A tool of its own | `read` with a key such as `manual/push` | A page in a space could have that key. And an agent must see that the words are not from a space |
| Built into the program | Pages in a space that the server makes | Someone could change them, and after an update they would be old |
| One topic at a time | Search in the manual | About 20 short topics fit in one list. A search can come when they no longer do |
| Over MCP only, at first | Also a command `factkeep manual` | An agent with a shell has `--help` with examples, and `docs/for-agents.md` |

## Risks

- **An agent looks things up too often.** Then it costs more than it saves. The trial in the last task counts the calls with and without the manual.
- **The pages say the same as the short words, and one of them gets old.** The test compares the fields, not the sentences. What a sentence means, a person must read.
