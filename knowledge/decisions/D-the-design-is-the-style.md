---
id: D-the-design-is-the-style
type: decision
date: 2026-12-27
status: proposed
title: The style of the design is the style of the app
---

# The style of the design is the style of the app

## Decision

The owner said "Yes, use it" on 27 December 2026, to the question whether the app uses the design's own style code.

- `web/design/app.css` is the style file of the design, byte for byte. A test holds its hash. Whoever wants another look changes the design first and then copies the file.
- What the app needs beside it stands in `web/design/more.css`. A rule stands in one of the two.
- The parts draw the elements and classes of the design. For a screen reader, the keyboard or safety they may have others, as long as no pixel differs.
- The design has its letters in px. The build turns only their sizes into rem, so that they grow with the setting of a person. For that the build setup may use `design/rem`, and nothing else of ours.
- A theme changes only the variables.
- Where a promise of before says something else than the design, the promise follows. The owner on 28 December 2026: "the design are sot now for me, until next version, so build the gaps". So all of the side moves together, Today has no "New task", what is new says "Left 20, was 26" with who and when at the right, and what waits for a yes shows no time. A view that is sorted, filtered or has a property hidden is kept for everybody at once, and what a person may do changes at once, with "Undo". The page of an agent has the parts and the order of the design, and "Put it on trial" and "Let it go" moved into its "···". Its folder does not name skills or drafts yet, because the server does not say which ones lie there. Work is given on a page of its own, so the page with fields is gone, and so is the small window that came after it. Several tasks at once and a scope can still be asked for by a program. Two things differ. The design says "Saved in this browser", and we say "Saved", because we save on the server. And the design shows the code of a computer that wants to come in and asks if it is the same, while a person here types it, because a press on yes alone could let in the computer of a stranger.

## Why

- A second style that was written after the pictures was near everywhere and right nowhere: of 48 pictures, none was the same.
- One file that both use cannot drift apart.

## What would reverse it

The design cannot be read by someone with other needs, such as larger letters or stronger contrast, and a rule beside it does not help.
