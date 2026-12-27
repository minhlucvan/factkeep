# Read an Office file, and change one part of it

## Why

An Excel, Word or PowerPoint file is a closed box for an agent today: it can only be stored and sent back whole. An agent that must change one number has to make the file again, and loses what its tools do not know.

The owner decided on 27 December 2026 that the real Office file is the truth, that it is changed by small named edits, and that it is never turned into a form of our own. The owner then said to build the full plan. This is piece 2 of 5: the part that knows Office files.

## What Changes

- **Read.** Bytes in, and out come a card (what the file is, its sheets, headings or slides, and marks for macros, outside links and a signature) and a text, in which each piece has its address, such as `May!B7`, `paragraph 2` or `slide 2, paragraph 1`.
- **Compare.** Two versions in, and out comes which places are the same, changed, added or gone.
- **Change.** Set a cell. Put new words for old ones in Word, also as a tracked change, or on one slide. All edits of one call are done or none is. Every part that is not touched stays the same to the byte.
- **Refuse.** What the reader does not understand, it does not change. The refusal says what is wrong and what to do next.

## Capabilities

### New Capabilities

- `office-files`: what is read from an Office file, what can be changed in it, and what is refused

### Modified Capabilities

None.

## Impact

A new crate, `crates/office`, owns this. It is pure: no files, network, clock or store. It needs a new import rule, and nothing uses the crate yet, so no behaviour of a command or a page changes.

Office files are packed with DEFLATE. For that the crate uses one new library, `miniz_oxide`, which brings `adler2`. The owner said yes to these two on 27 December 2026, and to no other. `design.md` compares the choices and lists what came in.

## Not in this change

- Commands, pages, search and the folder. They are pieces 3 to 5.
- Calculating formulas, running macros, making new files from nothing, and live typing together
- Writing or removing a formula
- Old files (`.xls`, `.doc`, `.ppt`), binary workbooks (`.xlsb`), OpenDocument files and PDF
