# The admin prepares agents and mandates, and moves pages, behind its wall

## Why

The owner asked on 30 December 2026: "complete the admin and join v0.4 release". Under the runner the admin answers, plans, cleans up and gives out work, but three things end with "a person does it in the app":

- **It cannot prepare an agent, a mandate or a playbook.** Each is a folder of files, and the proxy lets no file through. So a space that the admin builds has no agents and no mandates.
- **It cannot say what a mandate would have done,** so it could only suggest one untried.
- **It cannot move a page.** So a clean-up leaves each page where it is.

## What Changes

Three more names in the fixed list that a harness can ask for. As before, a person reads them before they say yes to the plugin, and only `agents/admin` gets them.

| Name | What it does | What it cannot do |
| --- | --- | --- |
| `file.keep` | Keeps a small file in the space, so that a handbook or a mandate can be handed in | A file alone changes nothing. What is handed in waits for a yes |
| `mandate.try` | Says what a mandate would have done with the changes of the last days | It writes nothing |
| `place.move` | Moves a page or a folder, with its history. Links follow | It moves no page that a person approved: the server refuses that |

**One rule of the server becomes stricter.** Until now an agent that may write could move an open page to where a mandate lets changes count without a yes, and only the agent was told. Now the server refuses each move of an agent that changes which mandates work for a page. People move as before, and are told. The owner said on 30 December 2026: "Add all three", with moving under the condition that this is closed.

## Capabilities

### New Capabilities

None

### Modified Capabilities

- `agent-wall`: what the harness of admin can reach in its space

## Impact

- **Owner of the change:** `crates/contract` for the list, `crates/cli` for the proxy, `crates/server` for moves. No new crate or library
- **It needs** `run-another-harness`, which is in 0.3.0
- **The proxy learns one address with a changing end,** `/v1/files/` and the 64 letters of a hash. All else there stays a fixed address

## Known limits

- **A page that nobody approved can be moved without a yes,** also one that a person wrote. The program of the admin moves one only if the person named it or agreed to a plan that names it. That is a rule of that program, and not of the server.
- **A file that was kept and never handed in stays** until the space is tidied, as with the program `factkeep` today.

- **No page can be closed today.** When pages can be closed, a move must not say that something stands at a closed address.

## Not in this change

- **Approving anything.** No name in the list does.
- **These calls for other agents.** A second seat needs the word of the owner.
