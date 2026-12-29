# Write only approved text into files

## Why

A folder in step gives each change of a page to its file at once, also one that waits for a yes. Ana approved 91, an agent writes 61, and the file says 61 before she has read it. After her no the file still says 61, and whoever sells by the file sells by the wrong number.

We promised it like that: "A change on one side SHALL reach the other." Nobody had written down what a yes means for the file. The owner chose the way below on 29 December 2026, for the release after 0.2.0.

## What Changes

- **Once a page has an approved version, its file gets only approved text.** A yes brings the new text into the file. After a no nothing has to be undone.
- **A page that nobody ever approved goes on as today.** Its file gets the newest text, or a folder of notes would stop.
- **What a person typed into a file is never replaced by an older text.** It goes up and waits, and it stays in the file, also after a no.
- **What a mandate accepted counts like a yes.**
- **The page and `factkeep folder status` say so:** a change waits, and the file has the approved text. Or: the file has a text that nobody approved.
- **Files that already have such a text get the approved one back,** but only where the program itself wrote what stands there. If they are many, it asks first, as it does now.

The price: if Ana corrects a word in the app on an approved page, her file waits until she says yes to it too.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `folder-sync`: which text of a page a file gets. The capability still stands in the change `bring-a-team-into-a-space`, so that change is archived first

## Impact

- **Owner of the change:** `crates/sync`. The rule for one file is pure and lies in `crates/core/src/folder`.
- `crates/team` and `crates/server` take two more lists with each round, and the page tells of them.
- **An old program goes on as before,** also beside a new server. It has to be updated on each computer that keeps a folder in step.
- **It writes into people's own files.** So the tests that stop a round at every call, and those with two computers, run again with pages that wait.

## Not in this change

- A line in the file that says that its text waits. The file would not be the page any more, byte for byte
- A different rule for changes of a person and of an agent. The next change of a person holds what the agent wrote before
- `factkeep pull` and other ways to get a page that name the version themselves
