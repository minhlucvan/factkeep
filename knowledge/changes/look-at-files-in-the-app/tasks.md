# Tasks

The owner asked for this in release 0.3 on 29 December 2026. A task that says **Stop** still stops.

- [x] 1.1 Join the reader of Office files, measure its memory, and set the limit. Test: `cargo test -p factkeep-office`
- [ ] 1.2 What is shown of a file and what is not, with the reader's rights. Failing test first. Written on 30 December 2026, never compiled and never run: see `verification.md`. Files: `crates/app/src/documents/looked.rs`, `crates/contract/src/looked.rs`. Test: `cargo test -p factkeep-app --test looked`, `cargo test -p factkeep --test server looked_files::`
- [ ] 1.3 The grid, the simple view, and what changed. Test: `pnpm --dir web test files`
- [ ] 1.4 The words in find. Written on 30 December 2026, never compiled and never run. Files: `crates/server/src/index/files.rs`. Test: `cargo test -p factkeep --test server file_find::`, `cargo test -p factkeep-server index::`
- [ ] 1.5 PDF in a closed frame. The owner said yes to PDF.js on 29 December 2026: `pdfjs-dist` 6.5.438 from npm, and no other package. Only `pdf.min.mjs` and `pdf.worker.min.mjs` are loaded, 1.75 MB together, and only when a PDF opens. `pdf.sandbox` stays out, so scripts in a PDF never run
- [ ] 1.6 Files from real Excel, Word and PowerPoint. Until now all trial files were made by programs
- [ ] 1.7 Walk: an agent hands in a workbook, a person looks at it and says yes. Test: `cargo test -p factkeep --test server walk::files`
- [ ] 1.8 Everything. Test: `cargo xtask verify`
