# Design

## Context

`scan` lists a key whose note cannot be read, and reading it is an error, so that nobody mistakes it for a missing fact. An answer reads many facts at once, so one error stops all of it.

## Goals / Non-Goals

**Goals:** an answer that is as complete as it can be, and says what it lacks. **Non-Goals:** guessing what a bad note meant.

## Decisions

- **The error lists every unreadable key of the call.** The caller then asks once more without them. Rejected: naming only the first, which costs one more reading for each bad note.
- **An unreadable fact is a finding, with a reason of its own.** `check` and `due` then list it with no new shape. `find` and `explain` get a list of such findings.
- **Asking for the unreadable fact itself is still an error.** Rejected: an empty answer, which looks as if the fact does not exist.
- **`find` lists every unreadable fact in the scope, on the first page only.** Nobody can tell whether it would fit the words.
- **A public view is refused without a name.** The date of an unreadable fact is unknown. Naming it could show it too early, and leaving it out without a word would change a result that someone relies on.

## Risks / Trade-offs

- [A fact that rests on an unreadable one is reported as stale, with a missing source] → true enough: nobody can check it until the note is mended.
