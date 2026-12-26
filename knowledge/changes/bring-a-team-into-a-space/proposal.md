# Bring a team and its folder into one space

## Why

The owner approved the first design of the knowledge app on 26 December 2026 and asked for it to be real in the next release. It shows one journey: a person makes a space, an agent named admin brings an existing project folder in, the agents that already work there join, and the person asks, gives work and says yes on normal pages.

Most of the engine exists: versions, tasks, approvals, joining with a code, agents as folders. What a person sees today is a board with forms. A folder can be read once and does not stay in step.

## What Changes

| In the journey | Today | After this |
| --- | --- | --- |
| Make a space | Four commands and a key | One command, then a page in the browser |
| Let admin in | A pasted text and a code | The same, and admin is there from the start |
| The folder comes in | An agent copies page by page | admin suggests, a person says yes, and folder and space stay in step both ways |
| Read and write pages | Read only, or a form | A page is the editor. Folders become collections with properties |
| Meet the agents | A key, made by hand | admin finds them and writes a handbook for each. A person says yes, and pastes one text |
| Ask under a page | Not there | A question belongs to its page, and the answer names the pages it used |
| Give work | A form with keys | From an answer or a page, and the result waits for a yes |
| The day | An inbox | Today: what needs a yes, questions, and what is new. A journal of who did what |

## Capabilities

### New Capabilities

- `spaces`: making a space, who is in it, and what they may do there
- `folder-sync`: an outside folder and a space that stay in step
- `page-editing`: pages, properties and collections that a person changes in the browser
- `page-questions`: questions under a page, and work that comes out of them
- `agent-onboarding`: the handbook, the yes, the start and the first results of an agent
- `team-day`: Today and the journal

### Modified Capabilities

None is taken away. The board, the pages for agents and every command stay. The board leaves the main menu.

## Impact

- **Owners:** `crates/server` for spaces, routes and pages. `crates/team` for questions, the yes and places. A new crate `crates/sync` for the folder, because it has rules of its own and touches files of a person. `crates/cli` for the commands. New import rule: `sync` may use `contract`, `core` and `app`, and only `cli` may use `sync`
- **New in the program:** the editor Tiptap, version 3.35.2, MIT. It is stored in the repository and served by our server, so no page loads anything from elsewhere
- **The [Vision](../../Vision.md) says that this is no "notes editor".** After this, pages can be written in the browser. The owner approved that design, and changes this line of the Vision, not the team
- **The package for Claude Code** gets hooks and becomes the usual way there. `packages/claude-code` is its home
- **Stands on:** [[D-a-space-is-a-workspace]], [[D-accounts-stay-separate]], [[D-agents-learn-in-two-minds]]

## Not in this change

- **A page that stands in two spaces.** A space is a wall. Sharing between spaces needs a decision of its own
- **Holding an agent to its list of tools.** What an agent does on its own computer is outside our reach. The handbook says it, a hook in Claude Code refuses it, and the page says that neither is a lock
- **Work that follows a handbook step by step with a lead,** shapes for new spaces, and GitHub. The design has them, the video does not
- **Two people typing in one page at the same moment.** Changes to different parts are joined. Changes to the same part are shown beside each other
- **A result that goes to another space, changes a page that exists, or lives outside, such as source code.** Inside its space, a new result finds its place after the yes: the owner approved that on 26 December 2026
