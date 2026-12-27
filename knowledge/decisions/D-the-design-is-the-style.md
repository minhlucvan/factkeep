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

## Why

- A second style that was written after the pictures was near everywhere and right nowhere: of 48 pictures, none was the same.
- One file that both use cannot drift apart.

## What would reverse it

The design cannot be read by someone with other needs, such as larger letters or stronger contrast, and a rule beside it does not help.
