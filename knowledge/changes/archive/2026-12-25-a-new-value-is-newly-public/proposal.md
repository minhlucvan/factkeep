# Proposal

## Why

A price of 100 was public in March. Today someone sets it to 200 and says nothing about dates. Asked what was public by April, Factkeep then shows 200, because the new version kept the old public date. This breaks rule 3 in `AGENTS.md`: a past view never shows a fact before its date. A review found it on 25 December 2026.

## What Changes

- A new value has no public date unless its author gives one. It then counts as public from the day it was recorded.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `changing-facts`: a public date belongs to one value

## Impact

`factkeep-app`, for every store and every way in. Versions that are stored already do not change. Out of scope: a value that a person changes by hand in a note, where the date stands beside it and is what the note says.
