# Tasks

The owner asked for this in release 0.3 on 29 December 2026. A task that says **Stop** still stops.

- [x] 1.1 Join the reader of Office files, measure its memory, and set the limit. Test: `cargo test -p factkeep-office`
- [x] 1.2 What is shown of a file and what is not, with the reader's rights. Failing test first. Files: `crates/app/src/documents/looked.rs`, `crates/contract/src/looked.rs`. Test: `cargo test -p factkeep-app --test looked`, `cargo test -p factkeep --test server looked_files::`
- [x] 1.3 The grid, the simple view, and what changed. Test: `pnpm --dir web test files`
- [x] 1.4 The words in find. Files: `crates/server/src/index/files.rs`. Test: `cargo test -p factkeep --test server file_find::`, `cargo test -p factkeep-server index::`
- [x] 1.4a What changed without a mark. Files: `crates/office/src/unseen.rs`, `crates/app/src/documents/looked.rs`, `crates/contract/src/looked.rs`. Test: `cargo test -p factkeep-office --test unseen`, `cargo test -p factkeep-app --test looked`
- [x] 1.5 PDF in a closed frame. The owner said yes to PDF.js on 29 December 2026: `pdfjs-dist` 6.5.438 from npm, and no other package. Only `pdf.min.mjs` and `pdf.worker.min.mjs` are loaded, 1.75 MB together, and only when a PDF opens. Two decoders for scans, two fonts for signs and the maps of letters come one by one, only when a file needs them. `pdf.sandbox` stays out, so scripts in a PDF never run
- [ ] 1.6 Files from real Excel, Word and PowerPoint. Until now all trial files were made by programs
- [x] 1.7 Walk: an agent hands in a workbook, a person looks at it and says yes. Test: `cargo test -p factkeep --test server walk::files -- --ignored`
- [x] 1.9 Text, CSV and HTML that somebody put in, and the words beside the yes where nothing can be shown. Test: `pnpm --dir web exec vitest run app/files app/thing app/unsearched.test.tsx`
- [x] 1.10 The server opens a single HTML file in the closed frame, as it does with one in a folder. Test: `cargo test -p factkeep-review --test access`
- [ ] 1.8 Everything. Test: `cargo xtask verify`
