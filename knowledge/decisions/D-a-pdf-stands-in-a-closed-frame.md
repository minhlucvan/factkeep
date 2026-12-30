---
id: D-a-pdf-stands-in-a-closed-frame
type: decision
date: 2026-12-30
status: active
title: A PDF is read by PDF.js, in a frame that has no login and no network
---

# A PDF is read by PDF.js, in a frame that has no login and no network

## Decision

The owner said yes to `pdfjs-dist` 6.5.438 on 29 December 2026, and to no other package. It belongs to the change `look-at-files-in-the-app`.

- **Only `web/app/pdf/` may use it,** and it comes only when somebody opens a PDF.
- **It runs in a frame of its own,** `crates/review/page/pdf.html`. The browser gives that frame no address, so it has no login, and its policy lets it ask nobody.
- **The app hands everything in:** both scripts and the bytes of the file. It gets back only a few known words, such as how high the pages are.
- **Some files need more:** two decoders for scans, two fonts for signs, and the maps for letters of Chinese, Japanese and Korean. The frame asks the app for one by its name, and the app gives only those of a fixed list, each once and only when a file needs it.
- **The decoders are WebAssembly.** The policy of this frame allows that with `'wasm-unsafe-eval'`. The policy of the app does not.
- **What the frame says is not trusted.** A word that the app does not know counts as not said.
- **Scripts in a PDF never run.** The part of PDF.js that runs them, `pdf.sandbox`, is not in the app. Links and forms are drawn and do nothing.
- **What cannot be drawn is named** beside the file.
- **Its optional package `@napi-rs/canvas` stays out,** by a line in `pnpm-workspace.yaml`.

## Why

- Whoever says yes to a file has to see it.
- A PDF comes from strangers, and its reader is large. In CVE-2024-4367 a font in a PDF could run a script in the page that showed it.
- In the app itself such a script would act with the login of the person.

## What would reverse it

A browser that shows a PDF in a frame without a login by itself. Chrome shows nothing there today.
