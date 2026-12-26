# Design

## Context

A link in a note has no version. The store gives it one when it replays the history. Until now that was the newest version at every change of the note.

## Goals / Non-Goals

**Goals:** no edit hides a changed source by accident. **Non-Goals:** knowing whether a person really looked.

## Decisions

- **Only a new value moves the links.** Someone who writes a new value has worked it out again. A changed word, status, date or evidence does not show that.
- **A title counts as the value if the note gives no other,** as everywhere else.
- **A date to look again does not count as looking.** People move many dates at once.
- **Each link is judged alone.** A new link takes the newest version, and those that were there keep theirs.
- **A link that led to no fact takes the version of the fact when there is one.** It never stood for anything that could have changed.
- **A note that was deleted and written again starts anew.** One that was unreadable for a while does not.
- **No setting.** Rejected: a choice between both rules, because one of them hides the warning.

## Risks / Trade-offs

- [A person rewrites the text after looking at the new source, and the warning stays] → `factkeep link` or a written version clears it. The guides say so.
- [`factkeep link` replaces the links in the field with exact versions] → as before. A form that keeps both can come later.
