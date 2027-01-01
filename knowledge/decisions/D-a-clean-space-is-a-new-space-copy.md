---
id: D-a-clean-space-is-a-new-space-copy
type: decision
date: 2027-01-01
status: proposed
title: A clean space is a new space made from a reviewed copy
---

# A clean space is a new space made from a reviewed copy

## Decision

**Make a clean space** makes a fresh space from a list of folders and individual files. The person reviews every source and note, marks what may be private, names the space, and presses **Create space with N notes**. Factkeep copies the chosen Markdown notes: each folder source becomes a folder named after it with subfolders kept, individual files stand at the top, and a repeated folder name gets a number. No key is shown and no source folder is changed. AI arrangement, summaries and rewriting are not part of this pass: the page arranges by source and keeps the words as they are.

## Why

- *My space* should stay calm. A new space is the clearest place for a clean-up experiment, and it can be deleted without touching what the person already has.
- The source folders are the person's own. Reading a copy through the browser keeps them untouched; the new space is the only place that changes.
- The owner asked that keys stay out of the way. Creating the space signs this browser in through its normal session; the one-time key the server returns is ignored and never shown.
- AI could not be connected honestly yet: there is no cloud account or bundled local assistant. Showing a fake AI button or bringing back a model-key screen would break the first-day promise. A deterministic arrangement is useful offline and gives an AI proposal the same shape to fill later.

## What would reverse it

- People want the clean copy inside the current space instead of a new one. Then add a destination choice on the same review, keeping the new space as the default.
- A real local or cloud assistant path exists and people want AI to suggest the structure or write overviews. Then add **Organise with AI** to the same reviewed list; the AI's answer is a proposal, every generated page cites its sources, and the person still presses Create.
- People ask for merging, rewriting or deleting duplicates. Then make those explicit suggestions in the proposal, never automatic changes, and keep the source pages.
