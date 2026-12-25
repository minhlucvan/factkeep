# Design

## Context

Setting a fact keeps every field that was not given. For the public date this makes a statement that nobody made.

## Goals / Non-Goals

**Goals:** no past view shows a value too early because of a forgotten field. **Non-Goals:** guessing the right date.

## Decisions

- **The date is cleared, and the change is not refused.** Rejected: refusing, as for a quote that no longer fits. An agent that is refused looks for a date to give, and the old one is at hand. Clearing can only show a value too late.
- **The same value keeps its date,** also when other fields change.
- **A wrong copy is mended by giving the date again.** `past-views` already has that case.
- **One older test changes.** `other_fields_stay` had the public date among the fields that stay when a value is set. Its scenario does not name that date, and the rule in `AGENTS.md` comes first.

## Risks / Trade-offs

- [Someone corrects a value and does not notice that the date is gone] → the guide says so, and the fact appears later in past views, never earlier.
- [In a vault a person changes a value by hand and leaves the old date] → the date stands in the same note. The limits page says it.
