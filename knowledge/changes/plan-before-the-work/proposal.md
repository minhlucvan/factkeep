# A plan before the work

## Why

A company has its policies, handbooks and lists in hundreds of Word files and PDFs. The owner asked on 30 December 2026 that a person only chooses the folder, and that admin looks through it, proposes the space and the agents, changes the plan until the person agrees, and then hands out the tasks and builds the space.

The owner then made it wider: "the plan and approval become a component of the app, not just this case". And simpler: "plan can be a page under the task, like team work on Notion".

Three parts of this exist. A [brief](../write-from-a-brief/proposal.md) suggests pages before it writes them. [Steps](../follow-a-page/proposal.md) are read from the words of a page and need a yes. A [task](../give-tasks-to-people/proposal.md) opens as a page. What is missing is the one way through: a task, its plan as a page, a yes to exactly that plan, and tasks from it.

## What Changes

- **Every job begins as a message to the team,** with files or a whole folder attached, in the one box where people give agents work today. The person chooses no agent. There is no other screen to bring files.
- **A bigger job is a task with a page:** what is wanted, when it is done, and the pages below it.
- **The plan is a page under the task.** Any agent can write one. A person comments on it, types in it, and says yes to it, as on every page. No second editor and no window of its own.
- **The team decides who does it.** An agent takes what its handbook covers, hands over the rest and asks others for a part. A person sees who did what, and does not have to care.
- **A yes to a plan starts exactly that version.** It says what the agents may do, and what it may cost. Then its steps become tasks below the first one, for agents and people.
- **Who needs more than the plan says stops and asks.** A changed plan needs a new yes, and what is done stays.
- **A space from files** is the first job of this kind: write what is needed, drop the folder into the message, see what is in it before anything is read, and send.
- **admin proposes pages and agents,** names what disagrees or is double, and decides none of it.

## Capabilities

### New Capabilities

- `task-plans`: a plan as a page under a task, the yes to it, and the tasks that come from it
- `space-from-files`: from a folder of files to a space whose pages say where they come from

### Modified Capabilities

None that is archived. `page-steps` and `write-from-brief` keep what they promise, and a brief stays the short way for a few pages.

## Impact

- **Owner of the change:** `crates/team` for the plan and its tasks, `web/app` for choosing files, `kits/space-admin` for what admin does
- **Needs first:** the address for bytes and choosing files in the browser (2.3 and 2.4 of [write-documents-like-artifacts](../write-documents-like-artifacts/proposal.md)), and one runtime for admin that works from end to end
- **No new download.** The words of a PDF come from PDF.js, to which the owner said yes on 29 December 2026
- **Nothing stored changes its form.** A plan is a page, and a task gets optional fields

## Not in this change

- Words in a scan. Such a file is kept and named, and no page is made from it
- Files that come in from another program again and again, see [add-sources](../add-sources/proposal.md)
- Pages that only some people may read. Until a space has walls, what is in it is for everybody in it, and the first look says so
