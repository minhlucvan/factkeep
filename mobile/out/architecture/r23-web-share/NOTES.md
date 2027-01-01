# Round 23 web — share capture (`/new?text=…`), embedded web app + server rebuild

**Status: built and verified at the web/repo level (web tests 902/902, `cargo xtask app` + `cargo xtask app --check`, `cargo xtask check` 14/14, lab serves the new asset and `/new?text=…` returns the SPA). Runtime share flow verified on the Android emulator by task-76 — see `mobile/out/android/r23-share/NOTES.md`. Process note: the web agent (mvp-dx) failed mid-run when the disk hit 100% during the rebuild; the lead completed the web check fix, rebuild and verification.**

## What it does

`/new?text=<urlencoded text>` creates a new page from text another app shared and opens it in the Tiptap editor. `/new` without text keeps the old Tasks behaviour. When signed out the server shows its sign-in page; the Android shell keeps the intended `/new?text=…` URL and navigates back after sign-in (R22 pending deep link), so the web app needs no redirect change.

- **`web/app/sharing/words.ts`** — plain text → page content: `SHARED_TITLE` (`Shared note`), `TITLE_MOST` (80), `paragraphsOf` (normalises CRLF/CR, trims, drops empty lines), `paragraphOf` (plain-text paragraph node — no markdown/HTML/marks), `titleOf` (first non-empty line ≤ 80 chars, fallback `Shared note`), `leftOf` (`{node}` paragraph per non-empty line), `sharedTextOf`/`hasSharedText` (query), `shareKey` (`share-<time base36>-<4 random base36>` top-level key).
- **`web/app/sharing/saving.ts`** — `saveShared(space, text, go)`: `space.act<PageSaved>("/api/page/save", { key: shareKey(), title: titleOf(text), left: leftOf(text) })` then `go(folderAddress(page.key))`. Tests: `words.test.ts`, `saving.test.ts`.
- **`web/app/sharing/capture.tsx`** — `ShareCapture({text})`: stage `saving` → “Saving…” status; effect runs once per text (StrictMode-safe via ref) so one share creates one page; on failure a `role=alert` message (`The shared text could not be saved. …`), Retry and a Today link; `Page look=LOOKS.drafts title=Shared note`; `sharing.css`.
- **`web/app/sharing/index.ts`** — feature front file: exports `ShareCapture`, `hasSharedText`, `sharedTextOf` (required by the repo’s `web` structure check — cross-feature imports go through `index.ts`).
- **`web/app/app.tsx`** — new route in `drawn`: `if (path === "/new" && hasSharedText(query)) return <Later part={REST}>{({ ShareCapture }) => <ShareCapture text={sharedTextOf(query)} />}</Later>;` before the existing `/tasks || /new` branch. **`web/app/rest/index.tsx`** re-exports `ShareCapture` from `../sharing/index.ts`.

## Build and verification (lead)

- `cargo xtask app` → **153 test files, 902 tests passed**, tsc views OK, vite build OK, `crates/review/built` 121 files, `SCRIPT = main-nvOg8AOR.js`. Log: `checks/webapp2.log`.
- `cargo build --bin factkeep` → OK in 41 s; `target/debug/factkeep` **263,660,424 B**, sha256 `6f5ba81e025e3554b240f6a29274e0a89af258d05ed6107a3b4c069367269274`, mtime 22:11:54. Log: `checks/bin2.log`.
- `cargo xtask app --check` → exit 0 (`checks/appcheck.log`); `cargo xtask check` → **14/14** (`checks/xtask2.log`, includes `ok web` and `private`).
- Lab (`mobile/live/serve.sh --dir /tmp/fk-r23-web2 --port 4891`): sign-in 303 → `/today` 200 with `main-nvOg8AOR.js` (matches `crates/review/built/list.rs`); `GET /new?text=Shared%20from%20Android%3A%20hello` → 200 SPA HTML (756 B). Lab stopped.
- Logs sanitized (no home paths). Evidence: `mobile/out/architecture/r23-web-share/{NOTES.md, checks/}`.

## Honest limits

- No browser click-through from this host: the JavaScript runtime path is exercised by the Android WebView walk (task-76); web-level verification is unit tests + typecheck + vite build + built/route checks + served HTML.
- Share is **text/plain only** (no files/images/URL tiles); `EXTRA_SUBJECT` ignored (the text carries it); Android caps shared text length (see task-76 notes). The page key is `share-<time>-<salt>` (no collision retry; collision would surface as the capture error UI); the title is the first non-empty line (≤80 chars) and each non-empty line becomes one plain paragraph — markdown syntax is kept literally, no formatting is parsed; new pages sit at the top level (no place chosen); no dedupe of repeated shares (each share = one page); no unsaved confirmation for a capture that was created but not edited.
- Sign-in: in-page cookie-only sign-in after a share relies on the Android shell’s pending-link return (R22); the server itself does not redirect back to `/new?text=…`; a plain browser that signs in mid-share lands on Today.
- Page creation through `/api/page/save` with an unknown key is the web client’s own creation path (`making.ts` `make`); server validation of this exact shape is verified by the Android walk’s server truth.