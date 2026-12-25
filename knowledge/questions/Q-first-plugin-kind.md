---
id: Q-first-plugin-kind
type: question
date: 2026-12-25
status: open
title: Should the first plugin kind be a processor, not a selector?
---

# Should the first plugin kind be a processor, not a selector?

The roadmap puts selectors right after 0.1, and processors in 0.5.

## Recommendation

Yes, a processor first. A selector ships only if agents then give more right answers. In the first evaluation they were right on 99 to 100 percent without one, so at that size nothing is left to win. A processor gives people something they cannot do today: facts with quotes from a PDF or a spreadsheet.

Keep the cheap first gate in `evals/SELECTOR.md`. If a perfect selector helps with 5,000 facts, the selector comes back.
