# Open an Office file or a PDF in the app

## Why

On 29 December 2026 seven invented files were put into 0.2.0 and opened in the app:

| File | What the app shows |
| --- | --- |
| CSV | A table |
| Picture | The picture |
| HTML, also in a folder | The page, without scripts |
| Word, Excel, PDF | The name, the size and "Download" |

So a person is asked for a yes to a document that they cannot see. The owner expected it to be there ("we also able to view the document files right").

This is piece 5 of the plan for real files, which the owner accepted on 27 December 2026. Piece 2, reading and changing Office files in `crates/office`, is built and reviewed on a branch. Pieces 3 and 4 were not started.

## What Changes

- **Excel** opens as a grid, one sheet at a time, with the kept results of formulas.
- **Word and PowerPoint** open as a simple view: the words, headings, tables and slides in order. The app says that the real file looks different.
- **PDF** opens page by page.
- **What changed** since the approved version is marked, for Excel by cell, and for Word and PowerPoint by paragraph.
- **A comment** can stand on a cell, a paragraph, a slide or a page.
- **Find** looks into these files.
- **In a view** a file is one more look: `look = "file"`.
- **Download** always stays beside it. The real file is never changed by looking.

## Capabilities

### New Capabilities

- `file-views`: what a person sees of a file, and what is said when it is not all of it

### Modified Capabilities

None.

## Impact

- **It begins with joining `claude/office-core-ce7d4d`,** with a lower limit for the size on the server: one Excel file of 18 MB took 1.9 GB of memory.
- **PDF needs an outside library.** [PDF.js](https://github.com/mozilla/pdf.js), Apache 2.0, about 1.7 MB, loaded only when a PDF opens. The owner says yes to this download first.
- **Nothing else has to be downloaded.** Closer looks for Word and PowerPoint exist ([docx-preview](https://www.npmjs.com/package/docx-preview), [pptx-renderer](https://github.com/aiden0z/pptx-renderer)) and can come later. Nobody has tried them here.

## Not in this change

- **Putting a file in with the browser.** It is missing too, and is a change of its own.
- **Changing Office files in the browser,** calculating formulas, and running macros.
- **Old files** such as `.xls` and `.doc`.
