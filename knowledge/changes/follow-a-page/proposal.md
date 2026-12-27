# Work follows a page

## Why

People write down how something is done as a page, such as "How we release". The engine can run such work, but only from a file `playbook.toml`, which no person in the app writes. The owner decided that the text is what people write, and on 28 December 2026 that the design is built as it is drawn.

## What Changes

- **Steps are read from a page.** A fixed rule finds them in its words: what is done, who does it, which page to use, where the result goes, and where a person says yes. Reading has no effect on work.
- **A person says yes to the steps.** They are a thing of their own with versions, apart from the page and from the yes to the page.
- **A changed text says so.** "The steps are older than the text" stands there until someone reads them again. New work follows the approved steps until then.
- **One line starts work,** such as "Release 14". It becomes a page in the list of this work, and keeps the steps it began with.
- **A step is handed in, sent back or signed.** A person can do each step, and only a person signs.
- **A result is a draft of the work until it is signed.** Then it goes where the text says, or where a person chose, or it stays with the work.
- **The list of runs** says for each one whether it runs, waits for a person, is done or was stopped.

## Capabilities

### New Capabilities

- `page-steps`: how steps are read from a page, who says yes to them, and when they are older than the text
- `page-runs`: work that follows a page, from the one line to the place of its results

### Modified Capabilities

None in the archived specs. Two plans that are not archived yet are touched:

- `run-playbooks`: its tasks 3.1 to 3.3 are replaced by this change, because the page is the form. Its promises stay
- `bring-a-team-into-a-space`: "A step of a playbook SHALL give no draft" stays true for a playbook in a file. The sentence gets the words "in a file"

## Impact

- **Owner of the change:** `crates/team`. The shapes are in `crates/contract`, the reading in `crates/core`, reads and actions in `crates/server`. No new crate, import rule or dependency: `pulldown-cmark` is in `core` already
- **The web app** draws it, by its own session, after part 4
- **Nothing stored changes its form.** One new value of ours, `_steps`, and optional fields in a run, a step and a draft

## Not in this change

- An event that starts work, steps side by side, branches, and rights for the lead. The lead is shown, and has no more rights than any agent
- Reading by a model. The rule knows English words for "signs" and "puts it into". Numbered lists and names work in every language
- A second place to correct a step. Whoever wants another step changes the text
- Moving a result to another space, and saying who gains or loses sight of it. In 0.1 a result stays in its space
- `playbook.toml` with its kinds of artifacts and `not_by`. It stays for teams that keep it in files, and the app does not draw it
