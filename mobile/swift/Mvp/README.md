# Factkeep MVP — host-native SwiftUI host (fixture + live)

Interactive AppKit + SwiftUI macOS host over the Rust core: the **fixture** MVP
(`mobile/core`, `mobile/mvp/CONTRACT.md`, `mobile/mvp/fixture.json`) and **live** mode
over the real lab server transport (`mobile/live`). Both modes call the core through the
**generated UniFFI bindings** (`mobile/uniffi`: `AppHandle` for the fixture, `LiveApp`
for live); no hand-written `fk_app_*`/`fk_live_*` C ABI calls remain in the host.
Everything under `mobile/swift/Mvp/` is hand-written; it does not import the lab's
`MobileLab`/`Generated*` files. It is not an iOS or Android build.

> **Truth in one line:** a macOS host app, 390×844 content window. Fixture mode needs
> no server or key. Live mode talks to a real loopback lab server through UniFFI
> `LiveApp` (the key stays in Rust, read from a file). Live page threads (comment,
> reply, resolve, reopen), the live page **History** section (read-only versions, shown
> when the server lists them), the live **Search** route, the live **Journal** (activity
> feed), the live **Graph** (things and connections), the live **Members** list (people
> + agents), the live **Trust** page (approvers, policies, what always needs a person),
> the live **Tasks** list + **Task** detail (read-only; Today also gains an `All tasks`
> row under “Your day”) and the live **Page editor** (Edit page → Title + whole-Markdown
> body, version-checked Save page, conflict keeps the draft) and the live **Devices & keys**
> page (this device + other keys; Sign out on this device / End another key; Keychain
> saved sign-in with `--remember` / `--live URL` with no key file) are **live-only**;
> fixture pages and fixture Today are unchanged. The **round-18 “composed calm” design
> pass** (task-60) adds the card/section/row system, the labelled Today tool pills and
> the reworked Devices screen across both shells; see “Round 18 (task-60)” below.
> **Round 19** (task-63) moves the theme onto the generated tokens
> (`GeneratedTokens.swift` from `mobile/design/tokens.json`), the typed `FKType` scale and a
> CLI-only component gallery (`run.sh gallery DIR` → `mobile/out/design-system/swift/`).
> **Round 20** (task-69) adds the architecture-phase-2 `UiTree` renderer for Today +
> Devices behind `--ui-tree` (default off; legacy views and the baseline unchanged).
> **Round 21** (task-71) adds `--web`: the mobile app presents the **current web app**
> (the full product — every screen, Tiptap editor, search, history — already phone-aware)
> inside a native **WKWebView shell** at 390×844. Native stays native for platform
> services: sign-in is a native `URLSession` POST whose session cookie goes into
> `WKHTTPCookieStore`; the key stays in the key file / Keychain. Default stays the native
> host; `--live`, fixture modes and the 97-entry baseline are unchanged.
> Live mode was
> verified against a local lab server only: no public HTTPS/TLS, no real device or store
> account; Keychain saved sign-in is implemented but macOS denied Keychain access in this
> session (OSStatus 100001), so its round-trip could not be proven here. **No iOS or Android build; device builds NOT RUN / NOT
> BUILT; human review PENDING.**

## Quick start — fixture (run from the repository root)

```bash
mobile/swift/Mvp/run.sh run                    # build + open the fixture window
mobile/swift/Mvp/run.sh run light              # or: dark, system
mobile/swift/Mvp/run.sh smoke                  # headless, one JSON line, exit 0 iff ok
mobile/swift/Mvp/run.sh snapshot /tmp/fk-mvp-snapshots   # 26 QA PNGs, light + dark
mobile/swift/Mvp/run.sh gallery mobile/out/design-system/swift  # 26 design-system PNGs (tokens/controls/patterns, light+dark; QA only)
# --ui-tree (default off) renders Today + Devices from the Rust UiTree: add --ui-tree to --snapshot / --live-snapshot / --gui-smoke (or --ui-tree-golden FILE for one golden tree)
mobile/swift/Mvp/run.sh gui-smoke 1.5          # window visible + content 390x844
mobile/swift/Mvp/run.sh build                  # build factkeep-mvp only
```

Host binary: `mobile/core/target/mvp/factkeep-mvp` (built by both `mobile/swift/Mvp/run.sh`
and `mobile/mvp/run.sh` from the same sources + generated UniFFI binding + UniFFI staticlib).
One binary supports fixture and live; `factkeep-mvp-live` is an identical copy kept for
older commands.

## Quick start — live (needs a running lab server and a key file)

```bash
# Disposable lab for this round: http://127.0.0.1:4861, key
# /tmp/fk-r17-swift-live-d/person.key (people/ana, manage; the writer key is
# agent.key next to it). Start your own with
# mobile/live/serve.sh --dir /tmp/fk-r17-swift-live-d --port 4861
# (use a fresh lab for live-devices-smoke, live-edit-smoke, live-tasks-smoke,
# live-history-smoke, live-thread-smoke, live-journal-smoke, live-graph-smoke and
# live-smoke: they end keys, seed or consume data; live-devices-smoke ends the writer
# key and signs out)

mobile/swift/Mvp/run.sh live http://127.0.0.1:4861 /tmp/fk-r17-swift-live-d/person.key light
# --remember is passed through: run.sh live URL KEYFILE [appearance] [--remember]
mobile/swift/Mvp/run.sh live http://127.0.0.1:4861 /tmp/fk-r17-swift-live-d/person.key light --remember
mobile/swift/Mvp/run.sh live-smoke http://127.0.0.1:4831 /tmp/fk-r14-swift-live-edit/person.key
mobile/swift/Mvp/run.sh live-thread-smoke http://127.0.0.1:4831 /tmp/fk-r14-swift-live-edit/person.key
mobile/swift/Mvp/run.sh live-search-smoke http://127.0.0.1:4831 /tmp/fk-r14-swift-live-edit/person.key
mobile/swift/Mvp/run.sh live-journal-smoke http://127.0.0.1:4831 /tmp/fk-r14-swift-live-edit/person.key
mobile/swift/Mvp/run.sh live-graph-smoke http://127.0.0.1:4831 /tmp/fk-r14-swift-live-edit/person.key
mobile/swift/Mvp/run.sh live-members-smoke http://127.0.0.1:4831 /tmp/fk-r14-swift-live-edit/person.key
mobile/swift/Mvp/run.sh live-trust-smoke http://127.0.0.1:4831 /tmp/fk-r14-swift-live-edit/person.key
mobile/swift/Mvp/run.sh live-tasks-smoke http://127.0.0.1:4787 /tmp/fk-fresh-lab/person.key   # fresh lab + repo root; creates 3 tasks
mobile/swift/Mvp/run.sh live-history-smoke http://127.0.0.1:4796 /tmp/fk-fresh-lab/person.key   # fresh lab + repo root; edits notes/chioggia once
mobile/swift/Mvp/run.sh live-edit-smoke http://127.0.0.1:4832 /tmp/fk-fresh-lab/person.key   # fresh lab + repo root + agent.key; saves notes/chioggia + a writer edit
mobile/swift/Mvp/run.sh live-devices-smoke http://127.0.0.1:4862 /tmp/fk-fresh-lab/person.key   # fresh lab; ends the writer key + signs out
mobile/swift/Mvp/run.sh live-snapshot /tmp/fk-live-shots http://127.0.0.1:4861 /tmp/fk-r17-swift-live-d/person.key
mobile/swift/Mvp/run.sh live-gui-smoke http://127.0.0.1:4861 /tmp/fk-r17-swift-live-d/person.key 2
mobile/swift/Mvp/run.sh build-live             # build factkeep-mvp-live only
```

The key is read from `--key-file` (trimmed), never passed on argv, never printed and never
stored in `AppState`; it goes straight into `LiveApp(address:key:offsetMinutes:)` and stays
inside the Rust core. `--live-smoke` is destructive to the server (it refuses the first
waiting item); `--live-journal-smoke` and `--live-graph-smoke` approve the seeded waiting
item (run them on a fresh lab); `--live-thread-smoke` adds a comment, a reply and a
resolved thread to the open page; `--live-search-smoke` (openSearch/find),
`--live-members-smoke` (openMembers) and `--live-trust-smoke` (openTrust) are read-only;
`--live-history-smoke` edits `notes/chioggia` once as the signed-in person through
`target/debug/factkeep artifact edit …` (see below) and needs a fresh lab, run from the
repository root. `--live-tasks-smoke` creates three tasks through `target/debug/factkeep
assign …` (POST `/v1/do/task.assign`) as the signed-in person and also needs a fresh lab
run from the repository root. `--live-edit-smoke` saves `notes/chioggia` through the editor
(v2) and then a concurrent writer edit (v3) through `target/debug/factkeep artifact edit
…` with the writer key (`agent.key` next to the person key file) — a fresh lab, run from
the repository root. `--live-devices-smoke` ends the writer key and signs out: a fresh lab.
`--remember` (with `--live URL --key-file PATH`) saves address+key in the Keychain after a
successful connect; a later `--live URL` with no `--key-file` signs in from the Keychain
(clear error when none is saved). Use a disposable server for the mutating smokes; the
read-only QA runs (GUI/snapshots/search/members/trust smoke) used the same disposable lab.

## Quick start — web shell (round 21; needs a running lab server)

```bash
# Start a disposable lab (the web app is served by the same server):
#   mobile/live/serve.sh --dir /tmp/fk-r21-live --port 4880
mobile/swift/Mvp/run.sh web http://127.0.0.1:4880 /tmp/fk-r21-live/person.key   # open the web-app shell (native sign-in)
mobile/swift/Mvp/run.sh web http://127.0.0.1:4880 /tmp/fk-r21-live/person.key dark   # appearance light | dark | system
mobile/swift/Mvp/run.sh web http://127.0.0.1:4880   # no key file → the server sign-in page shows in the WebView
mobile/swift/Mvp/run.sh web-snapshot /tmp/fk-r21-web http://127.0.0.1:4880 /tmp/fk-r21-live/person.key   # 8 QA PNGs (sign-in/Today/Page/Search × light+dark)
mobile/swift/Mvp/run.sh web-gui-smoke http://127.0.0.1:4880 /tmp/fk-r21-live/person.key 2   # window ready check, JSON
```

The shell is a phone-sized window (390×844) whose content is one WKWebView; the web app
is the whole mobile UI (no native topbar/tabbar/kit chrome around it). The minimal menu
is Reload ⌘R, Back ⌘[, Quit ⌘Q and the standard Edit items (so paste works on the sign-in
page); Esc goes back in the web history when possible, else leaves. `--web` honours
`--key-file`, `--remember` (same Keychain item as `--live`), `--appearance` and `--snapshot` /
`--gui-smoke`; the native smokes ignore it (exit 2 with a message).

**Round 26 — cookie/TLS acceptance (M-05) + Keychain accessibility (L-02).** The web shell now
accepts both the loopback `factkeep-<port>` session cookie and the TLS-proxy `__Host-factkeep`
cookie (`fkPickSessionCookie`; previously only `factkeep-` was matched, so an HTTPS-proxy server
would be refused). `SameSite=Strict` still cannot be represented in `HTTPCookie`; the server's
Origin check covers the CSRF direction (recorded limit). `FKKeychain` items are saved with
`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` (this-device-only, never synced/restored);
the Keychain round-trip remains host-blocked (OSStatus 100001). New pure check:
`run.sh web-cookie-smoke` → `{"ok":true,"loopback":"factkeep-4940","tls":"__Host-factkeep","mixed":"__Host-factkeep","none":true}`;
`run.sh web-snapshot` re-ran over the HTTP lab (8 PNGs, exit 0 — R21 flow unchanged); `--web`
over HTTPS was not run on macOS (the lab CA is not in the macOS trust store). Evidence:
`mobile/out/architecture/r26/swift/RESULTS.txt`.

## Build: one UniFFI-linked binary (fixture + live)

Both `mobile/swift/Mvp/run.sh` and `mobile/mvp/run.sh` compile `mobile/swift/Mvp/*.swift`
together with the generated Swift binding
`mobile/uniffi/generated/swift/factkeep_mobile_uniffi.swift` (compiled in place — the
generated file is NOT copied into `mobile/swift/Mvp`) and link
`mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a`. No `-import-objc-header` and
no `fk_app_*`/`fk_live_*` calls remain in the host. Exact command (from the repo root):

```bash
swiftc -sdk "$(xcrun --show-sdk-path)" -target arm64-apple-macosx14.0 \
  -module-cache-path /tmp/fk-mvp-swift-module-cache \
  -Xcc -fmodule-map-file=mobile/uniffi/generated/swift/factkeep_mobile_uniffiFFI.modulemap \
  -Xcc -I mobile/uniffi/generated/swift \
  mobile/swift/Mvp/*.swift \
  mobile/uniffi/generated/swift/factkeep_mobile_uniffi.swift \
  mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a \
  -o mobile/core/target/mvp/factkeep-mvp
```

`run.sh` also refreshes an identical copy at `factkeep-mvp-live`; the one binary answers
both fixture and live flags (`-D FK_LIVE` is gone). The UniFFI staticlib was built for the
host SDK (macOS 27) while the host targets 14.0, so the linker emits benign deployment-
target warnings; `run.sh` filters exactly those and reports how many it hid. Binary ≈ 27 MB.
No extra frameworks were needed for the static link.

`mobile/mvp/run.sh` and `mobile/harness/mvp-gates.mjs` were updated minimally (authorized
for task-24): the DX build uses the same generated binding + UniFFI staticlib; `host-source`
requires `AppHandle(` / `LiveApp(` / `stateJson()` / `dispatch(eventJson` and fails on any
remaining `fk_app_*`/`fk_live_*` call; `host-binary` freshness checks the 22 host Swift
files + generated UniFFI Swift + UniFFI staticlib.

## CLI flags

| Flag | Effect |
| --- | --- |
| `--fixture PATH` | Fixture JSON (default `mobile/mvp/fixture.json`). |
| `--smoke` | Headless fixture check; one JSON line; exit 0 iff all checks pass. |
| `--snapshot DIR` | Headless fixture QA renders (26 PNGs, light + dark); fails if content is blank. |
| `--gallery DIR` | Headless design-system gallery (tokens/controls/patterns × light/dark = 26 PNGs; CLI only, never in app navigation, snapshots or the baseline); default `mobile/out/design-system/swift`. |
| `--ui-tree` | Round 20 (off by default): render Today + Devices from the Rust UiTree (`uiJson(contextJson: "{}")`); other screens stay legacy; honoured by `--snapshot`, `--live-snapshot`, `--gui-smoke` and the GUI. |
| `--ui-tree-golden FILE` | QA only: render one golden UiTree JSON through the UiTree renderer into `--snapshot DIR` (light + dark). |
| `--ui-tree-smoke` | Headless live check for UiTree mode (fresh lab): listener + refreshAsync worker + tree actions + error state; `--kill-server-pid PID` proves the async-refresh error path. |
| `--web URL` | Round 21: host the current web app in a **WKWebView shell** at 390×844 (the full product; no native topbar/tabbar/kit chrome around it). Native sign-in POSTs `{origin}/sign-in` (URLSession, no redirect following, `Origin`/`Accept`/form `key=…`) and puts the `Set-Cookie` session cookie in `WKHTTPCookieStore`, then loads `Location` (usually `/today`). No key file and no saved sign-in → the server sign-in page shows in the WebView. Works with the window, `--gui-smoke` and `--snapshot`; native smokes ignore it (exit 2). Default (no `--web`) stays native. |
| `--web URL --snapshot DIR` | Headless web QA via WKWebView `takeSnapshot` at 390×844: `web-signin`, `web-today`, `web-page` (`/pages/notes/chioggia`, Tiptap `.ProseMirror`), `web-search` (`/pages?find=chioggia`) × light+dark = 8 PNGs + one JSON line; bad key / unreachable server → the native error view as `web-error-{light,dark}.png`; no key → `web-signin-{light,dark}.png` only. |
| `--web URL --gui-smoke SECS` | Open the web shell window, wait for the page, print JSON (`ok`, `state`, probe path/title/nodes/editor/dark, 390×844); exit 0 iff ready. |
| `--only a,b` | With `--snapshot` or `--live-snapshot`, render only named scenarios. |
| `--gui-smoke SECONDS` | Open the window, check visible + 390×844 content, print JSON, exit. |
| `--appearance system\|light\|dark` | Launch appearance. |
| `--live URL` | Live mode: server address (same binary; UniFFI LiveApp). |
| `--key-file PATH` | Live and web modes: file holding one key; never argv. For `--web` it is the input to the native sign-in and wins over a saved Keychain sign-in. |
| `--live-smoke` | Headless live check (see below); one JSON line; exit 0 iff ok. |
| `--live-thread-smoke` | Headless live thread check (see below); one JSON line; exit 0 iff ok. Adds threads/comments to the open page — disposable lab only. |
| `--live-search-smoke` | Headless live search check (see below); one JSON line; exit 0 iff ok. Read-only (openSearch/find). |
| `--live-journal-smoke` | Headless live journal check (see below); one JSON line; exit 0 iff ok. Approves the seeded waiting item — fresh lab only. |
| `--live-graph-smoke` | Headless live graph check (see below); one JSON line; exit 0 iff ok. Approves the seeded waiting item — fresh lab only. |
| `--live-members-smoke` | Headless live members check (see below); one JSON line; exit 0 iff ok. Read-only (openMembers only). |
| `--live-trust-smoke` | Headless live trust check (see below); one JSON line; exit 0 iff ok. Read-only (openTrust only). |
| `--live-history-smoke` | Headless live page history check (see below); one JSON line; exit 0 iff ok. Opens `notes/chioggia`, edits it once as the person (version 2), refreshes and checks the 2 lines + server truth — fresh lab + repository root only. |
| `--live-tasks-smoke` | Headless live tasks check (see below); one JSON line; exit 0 iff ok. Opens the empty board, creates 3 tasks as the person (`factkeep assign`), checks the 3 groups, the compare-offers detail, Back and server truth — fresh lab + repository root only. |
| `--live-edit-smoke` | Headless live page editor check (see below); one JSON line; exit 0 iff ok. Opens `notes/chioggia`, editPage (raw Markdown, v1), blank title, save (v2), a concurrent writer edit (v3), stale save (conflict), Back, server truth — fresh lab + repo root + `agent.key` only. |
| `--live-devices-smoke` | Headless live devices check (see below); one JSON line; exit 0 iff ok. Settings → Devices, Back, reload, end the writer key, self-end refusal, Keychain round-trip (blocked by macOS here), Sign out on this device — fresh lab; ends the writer key and signs out. |
| `--remember` | With `--live URL --key-file PATH`: after a successful connect, save address+key in the Keychain (service `dev.factkeep.mobile.live`, account `device`). A later `--live URL` with NO `--key-file` signs in from it; `--key-file` always takes precedence. |
| `--remember` with `--web` | Same Keychain item as `--live`; a later `--web URL` with no `--key-file` signs in from it when the saved address equals the origin. In this environment the Keychain refused (OSStatus 100001), reported on stderr and never fatal. |
| `--live-snapshot DIR` | Headless live QA renders via AppKit (Today — incl. the `All tasks` row — /Inbox/Review/Page — incl. the live `Edit page` button and History (N) — /Edit page editor/Capture/Settings/refuse sheets/signed-out/thread cards/thread composers/Search: empty, results, price, none, result page/Journal/Graph/Members/Trust/Tasks; the populated `task` detail and the seeded `edit-saved` / `edit-conflict` editor renders appear only when the `--only` filter names them). |
| `--kill-server-pid PID` | QA only with `--live-snapshot`: after the first load, stop this disposable server so the next refresh fails and the error-banner state can be rendered. Never point it at a shared server. |
| `--gui-action NAME` | QA only with `--gui-smoke` (live): `signout-confirm` or `refuse-modal` — scripts the real window to verify the confirm alert and the modal refusal behaviour, prints JSON, exits 0/1. |
| `--help` | Usage text. |

## Fixture smoke contract (unchanged; `mobile/harness/mvp-gates.mjs` and DX)

Steps `init, inbox, openItem, approve, capture, savePage, reset`, 12/12 checks,
exit 0; exact shape agreed with mvp-dx. The verified sequence: 5 waiting / 3 tasks /
4 news / 3 pages -> Inbox -> open `chioggia` -> approve (4 waiting, approved 1, news 5,
ok toast, back at Inbox root) -> Capture -> blank title rejected (warn toast, nothing
added) -> `savePage("Trial note", "First line.\n\nSecond line.")` (page/today, pages 4,
added 1, two paragraphs) -> reset (fixture restored, no toast). The full emitted line is
printed by `mobile/swift/Mvp/run.sh smoke`.

## Live mode

Live state is the shared `AppState` shape plus an optional `connection` object (fixture
state has no such key, so `FKAppState.connection == nil`). `FKConnection` carries
`mode, status, address, user, workspace, role, pending, error{kind,code,message,retryable},
`retryable, upto, lastSync`. `LiveApp(address:key:offsetMinutes:)` loads once (blocking)
with `TimeZone.current.secondsFromGMT() / 60`; `stateJson()` backs `coreState()`;
`dispatch(eventJson:)` receives the shared events; `refresh()` backs Retry;
`refuseWithReason(id:reason:)` backs the refusal sheet; the generated class frees its Rust
handle on dealloc (there is no `close()`).

Events used in live: the 12 shared ones plus `{"type":"refresh"}`, `{"type":"refuse","id":"…","reason":"…"}`
and the four page-thread events: `{"type":"pageComment","text":"…"}` (starts a thread on the
open page), `{"type":"threadReply","thread":"<id>","text":"…"}`,
`{"type":"threadResolve","thread":"<id>"}` and `{"type":"threadReopen","thread":"<id>"}`.
Retry calls `LiveApp.refresh()`, the refusal calls `LiveApp.refuseWithReason(id:reason:)`,
other events use `LiveApp.dispatch(eventJson:)` (thread events included — no UniFFI
binding change), and Reload from server dispatches the `reset` event. Success toasts are
`Commented` / `Replied` / `Resolved` / `Opened again`; a failure keeps the page and sets a
warn toast; blank text is rejected by the core with `Write something first.`.

Live pages carry `threads: [{id, when, resolved, mayResolve, said:[{by, when, text}]}]`
(open threads first, then resolved); `page.comments` stays the flat list and the heading
`Comments (N)` still counts it. `FKPage.threads` is optional so older fixtures without the
key decode as empty; the fixture core now emits `threads: []`, so fixture pages render the
original flat list with no thread controls.

Page history is `page.history: [{version, from, by, when, current, folder}]`, newest first
in server order (the host renders it as given; it does not re-sort). `version` is the newest
version in the line and `from` the oldest (`from == version` for one version; the server
merges a same-author burst saved within ten minutes into one line with `from < version`);
`by` is the display name (`writer`, `Ana`, `""` when unknown); `when` is the relative
label; `current` is true only for the page’s current version (the one the page was read
at: a reload picks up a new version and moves `current`); `folder` is the raw folder key or
`""`. The core fetches `/v1/page/versions?key=` best-effort on `openPage`, news prefetch,
`savePage` and `refresh()` while a page is open; a failure is silent (the page still opens
with history empty, or the cached history on refresh, `connection` stays ready, no toast).
Fixture pages serialise `"history": []`; `FKPage.history` is non-optional so they decode.
History is read-only: no link action, no origin flag, no new event; the decisions log is
ignored.

Search state is `search: {query, results:[{key, title, line, by, when}], total, complete}`
or null. `results` are server order; `line`/`by`/`when` may be empty strings and `total`
may exceed `results.count` (`complete` is decoded; the copy uses `total > results.count`).
Events: `{"type":"openSearch"}` (only in a ready workspace; sets screen `search`, an empty
query/results, clears item/page/toast, keeps the tab) and `{"type":"find","query":"…"}`
(trimmed; a blank query clears the results without a request; only while on `search`;
`GET /v1/find?words=…`; a failure keeps the previous search and sets a warn toast
`Couldn’t search: …`). Navigation is the core’s: `openPage` with a result key opens the
page; `back` from that page returns to `search` with the same query/results (no refetch);
`back` on `search` returns to the root tab and clears search; `tab`/`reset` clear search.
Fixture state has `"search": null` and no Search entry.

Journal state is `journal: {entries:[{id, when, day, sentence, act, by, title, pageKey}],
complete}` or null: rows newest first, `day` a per-row group label (`Today`, `Yesterday`,
`30 December`, or a date with the year), `sentence` the core’s ready one-liner (“You” is
the signed-in person), `pageKey` the page to open or `""`, `act` did|learned|not_sure,
`by` the display name (may be empty). Event: `{"type":"openJournal"}` (only in a ready
workspace; `GET /v1/journal?limit=50`; success sets screen `journal`, the rows, and clears
item/page/toast/search; calling it again on the Journal reloads; a failure keeps the
screen and any previous journal and sets a warn toast `Couldn’t open the journal: …`).
Navigation is the core’s: `openPage` with a row’s `pageKey` opens the page; `back` from
that page returns to `journal` with the same rows (no refetch); `back` on `journal` goes
to the Today root and clears journal; `tab`/`reset` clear it. A value row key such as
`price/chioggia` answers `openPage` with the warn toast `That page has no readable text.`
and stays on the Journal. Fixture state has `"journal": null` and no Journal entry.

Graph state is `graph: {things:[{key, title, kind, place, standing, value, pageKey}],
lines:[{id, sentence, kind, fromKey, fromTitle, toKey, toTitle, behind}], total, complete}`
or null. Things are in server order: `title` is the server title (fallbacks applied),
`kind` raw (page|value|task|agent|person|mandate), `place` raw, `standing` raw
(approved|nobody|waits|refused, `""` for kinds that have none), `value` is set for
measured values, and `pageKey` is the key only for pages. Lines carry a ready one-liner
in `sentence` (including ` (older version)` when `behind` is true). Event:
`{"type":"openGraph"}` (only in a ready workspace; `GET /v1/graph`; success sets screen
`graph`, the things/lines, and clears item/page/toast/search/journal; calling it again on
the Graph reloads; a failure keeps the screen and any previous graph and sets a warn
toast `Couldn’t open the graph: …`). Navigation is the core’s: `openPage` with a thing’s
`pageKey` opens the page; `back` from that page returns to `graph` with the same graph (no
refetch); `back` on `graph` returns to Today and clears it; `tab`/`reset` clear it. Rows
without a `pageKey` never dispatch `openPage`. Fixture state has `"graph": null` and no
Graph entry.

Members state is `members: {members:[{key, name, kind, role, may, you, stands, place,
quiet, byHand, heard}], complete}` or null: rows are already sorted people first then
agents (raw key ascending); `kind` is person|agent; `may` is the web wording (sees /
writes / says yes / looks after it); `you` marks the signed-in person; agents also carry
`stands` (team|out|""), seat `place`, `quiet`/`byHand` flags and the relative `heard`
label. Event: `{"type":"openMembers"}` (only in a ready workspace; `GET /v1/members` plus
best-effort `/v1/agents`; success sets screen `members`, the rows, and clears
item/page/toast/search/journal/graph; calling it again on Members reloads; a failed
`/v1/members` keeps the screen and any previous members and sets a warn toast `Couldn’t
open the members: …`). Rows are read-only: nothing dispatches `openPage`; `back` on
Members returns to Today and clears members; `tab`/`reset` clear it. Fixture state has
`"members": null` and no Members entry.

Trust state is `trust: {approvers:[String], policies:[{key, title, stands, standsLabel,
approvedBy, when, onlyFor:[String]}], waiting:[{key, title, sentence, when, newer,
trashed}], rules:[{about, aboutName, aboutSays, words, needs, sentence}], more, complete}`
or null. `approvers` are display names in server order; approved policies carry a raw
`stands` with `standsLabel` (`Holds now` / `Begins later` / `Ended`) and raw `onlyFor`
words (empty = everyone); `waiting` policies carry a `sentence` (e.g. `Ana suggests this
policy`) and `newer`/`trashed` flags; `rules` are the fixed things that always need a
person, in server order (about `rules` → `agents` → `rights` → `decided` → `waits`), each
with a web `aboutName`/`aboutSays` and a ready `sentence`; `more` counts further policies
not listed. Event: `{"type":"openTrust"}` (only in a ready workspace; `GET /v1/trust`;
success sets screen `trust`, the state, and clears item/page/toast/search/journal/graph/
members; calling it again on Trust reloads; a failure keeps the screen and any previous
trust and sets a warn toast `Couldn’t open the trust page: …`). Read-only: nothing
dispatches `openPage`; `back` on Trust returns to Today and clears trust; `tab`/`reset`
clear it. Fixture state has `"trust": null` and no Trust entry.

Tasks state is `taskBoard` and `task`, both null outside their screens and in fixture mode.
`taskBoard: {groups:[{name, lines:[{key, title, where, whereLabel, forName, askedBy, pageTitle,
made:[title], madeMore, until}]}], total, complete, more}`: groups come in the core’s order
(You first, then others by name, Nobody yet last), lines in server order; `whereLabel` is
`To do` / `In work` / `Waits for a yes` / `Done` / `Dropped`; `forName` is the doer (`You` /
name / `Nobody yet`); `askedBy` is the asker’s display name (`You` when it is you, else
`Ana`/`writer`, `""` when absent); `pageTitle` may be empty; `made` holds up to two made
titles with `madeMore` extra; `until` is the raw last day or `""`; `total` is the server
count and `more` says further tasks exist. Events: `{"type":"openTasks"}` (only in a ready
workspace; `GET /v1/tasks`; success sets screen `tasks` and clears item/page/search/journal/
graph/members/trust, plus the task detail; calling it again on Tasks reloads; a failure
keeps the screen and any previous board and sets a warn toast `Couldn’t open tasks: …`).
`{"type":"openTask","task":"<full sys/tasks/… key>"}` (only from the board in a ready
workspace; `GET /v1/task?task=…`; success sets `task` and screen `task` and keeps the board
for Back; a failure keeps the board and screen `tasks` and sets a warn toast `Couldn’t open
the task: …`). `task: {key, title, where, whereLabel, goal, forName, askedBy, askedWhen,
pageKey, pageTitle, until, note, made:[{key, title}], blockedBy:[…], needsYes:[…], missing:[…],
steps:[{version, when, byName, action, words}]}`: `goal` is the core’s title-stripped text,
`askedWhen`/`when` are relative labels, `note` may be empty, refs are `{key, title}`, and
`steps` are oldest first (`started it`, `took it`, `asked`, `answered`, `finished it`, `said
yes`, `gave it back`, `opened it again`, `dropped it`; `words` may be empty). Read-only: no
links, no actions, no new event beyond these two. `back` on `task` returns to `tasks` (board
kept, no refetch); `back` on `tasks` returns to Today and clears `taskBoard`/`task`; `tab`/
`reset` clear them; `refresh` re-fetches the current screen. Fixture state carries
`"taskBoard": null, "task": null`.

Page editor state is `edit: {key, title, body, version} | null` (null in fixture mode and
outside the editor). `key` is the open page’s key; `title` is the raw stored title (trimmed,
fallback the page title); `body` is the page’s **raw stored Markdown** (may start with
`# Title` for seeded pages; may be empty); `version` is the page version read when the
editor opened (the `saw` of the save). Events: `{"type":"editPage"}` (ready + on an open
page: fetches the newest raw page, sets screen `edit` + `edit`, keeps `page`/`pages` and
the page’s origin flags so Back shows the cached page; a no-op while already editing so
the draft is never refetched; failure → warn `Couldn’t open the editor: …`, stays on the
page); `{"type":"saveEdit","title":"…","body":"…"}` (ready + on `edit`: title trimmed;
empty → warn `A page needs a title.`, stays, no request; else POST `/v1/do/page.save`
`{key, saw: edit.version, title, text: body}`; success reloads the page at the new version
(new title/body, History with the new line current, comments/threads kept), `edit = nil`,
screen `page`, toast `Saved “{title}”` — or `Saved “{title}” — both changes are kept.` when
the server joined a concurrent save; a `both` conflict keeps screen `edit` and `edit`
unchanged, warn `Someone else changed this page while you were editing. Nothing was
saved.`, connection ready and error nil, server unchanged; other errors keep the editor,
warn `Couldn’t save the page: …`, connection untouched); `{"type":"cancelEdit"}` (edit
only: screen `page`, `edit = nil`, cached page kept, no request). Back on `edit` = cancel;
`refresh` while editing is a no-op; entering edit always refetches (so Back then Edit
loads the newest version); tab/other routes clear `edit`. The live draft (what the user
typed) is shell state, not in `AppState`: the host keeps it in `AppStore`
(`editTitle`/`editBody`) keyed by `edit.key@edit.version`, so a conflict/failure toast on
the same edit keeps it while a newer baseline or leaving the editor resets it. Fixture
state carries `"edit": null`.

Devices state is `devices: {keys:[{id, name, role, kind, made, ends, ended, you, active}],
yours, complete} | null` (null in fixture mode and outside the Devices screen). `keys` are
already ordered by the core (this session’s key first, then others by name); `name` is the
display name, `role` raw (`manage`/`work`/`approve`/`read`), `made`/`ends`/`ended` relative
labels (`ends`/`ended` may be empty), `you` marks the session’s key, `active` is false once
it ended or is past `ends`, and `yours` is the session key’s id. Events:
`{"type":"openDevices"}` (only on live Settings or Devices in a ready workspace;
`GET /v1/keys`; success sets screen `devices` and clears the other routes and their state;
calling it again on Devices reloads; failure keeps the screen/list and warns `Couldn’t open
devices: …`) and `{"type":"endKey","id":"…"}` (only on Devices in a ready workspace;
`POST /v1/do/key.end`; ending another key reloads the list — the ended key stays listed,
inactive — with the ok toast `Ended “{name}”`; failure keeps the list and warns `Couldn’t
end that key: …`; the server refuses ending the key you are signed in with — `400
invalid`, connection status `invalid`, warn starting `Couldn’t end that key: this is the
key you are signed in with` — so the UI never offers End for this device’s key). The core
keeps its self-end success path for other/future servers (it signs out and toasts `Ended
this device’s key.`). `back` on Devices returns to Settings (list cleared, no refetch);
`tab`/`reset` clear `devices`; Sign out goes to `signedOut`; `signedOut` clears the
workspace. Fixture state carries `"devices": null`.

Keychain saved sign-in (host only; never in `AppState`): `FKKeychain` stores one generic
password per service/account (`dev.factkeep.mobile.live` / `device`) holding the address
and key as JSON. `--remember` with a successful `--live URL --key-file PATH` connect saves
it; `--live URL` with no `--key-file` reads it (address must match the URL; clear error
`No saved sign-in for …` / `The saved sign-in in the Keychain is for …` when not). The key
is never logged or printed. Any live transition to `connection.status == "signedOut"`
(confirmed Sign out, an ended/revoked key, Sign out on this device) deletes the saved
entry; a `--live URL` launch that fails `signedOut` using only the saved key also deletes
it. `--key-file` always takes precedence and is never read from argv. In this macOS
session the Keychain is not writable (`SecItemAdd` → OSStatus 100001 `UNIX[Operation not
permitted]`; the `security` CLI fails the same way), so the save/restore round-trip is
implemented and reported blocked, not proven.

### Error mapping: `LiveApp(...)` throws on first load

`LiveApp(...)` throws `FkError.Live(kind, code, detail, retryable)` when the first load
cannot reach ready (wrong key → `signedOut`, dead address → `offline`, bad address →
`invalid` / `bad_address`). `AppStore(liveAddress:key:)` catches it and synthesizes the
same `FKAppState` connection-error shape the blocking screens already used: status =
kind, `error = {kind, code, message: detail, retryable}`, `lastSync = nil`, no workspace
data. A wrong key therefore renders the blocking “You’re signed out” screen; a dead
address renders the first-load error screen with the server's `detail` and Retry. The
store keeps address+key in memory only (`liveConfig`) so Retry (`refresh`) re-attempts
`LiveApp(...)`; on success the real state replaces the synthesized one, on failure the new
`FkError.Live` is mapped again. After construction, failures are state data in
`connection` (the store just decodes `stateJson()`); a thrown method error is caught as
`lastError` and the state is unchanged. `FkError.InvalidInput` from
`AppHandle(fixtureJson:)` maps to `FKStoreError.coreRefused`.

### Live UI

- **Today footnote** now renders `demo.note` verbatim (fixture: “Invented data. No
  server connection in this MVP run.”; live: “Live server · real workspace data”)
  instead of the old hard-coded text. The live day strip has the single day the core
  loads; tapping it is a no-op (other indices would toast “Only today is loaded in
  this live slice.”).
- **Blocking signed-out screen** (`connection.status == "signedOut"`, or a 401/no-key
  from any call): full-screen “You’re signed out”, “This key isn’t accepted. Restart the
  app with a valid key to keep reviewing.” (neutral wording for revoked and never-valid
  keys), the server address, **Quit app**, and “No workspace data is shown while signed
  out.” No tab bar and no workspace fields are rendered. Live Settings **Sign out** asks
  once first (“Sign out on this Mac?” / “The workspace data on screen is cleared. You’ll
  need a valid key and a restart to review again.” / Cancel / Sign out; Cancel is the
  default Return target and Escape cancels without changing state) and only then
  dispatches. The fixture Sign out stays direct (info toast).
- **First-load error** (`status != ready`, `lastSync == nil`): full-screen error title by
  kind, the server’s `error.message` verbatim (or a status fallback), a `Live · <status>`
  chip, the address only when the message does not already name it, **Retry** (dispatch
  `refresh`), and a note that nothing was loaded. When the kind is not retryable the
  note says retrying will repeat the answer and to restart instead. Raw transport detail
  inside the server message (e.g. “io: … os error 61”) is still shown verbatim — P2
  L-03 partly open; that copy is owned by the core.
- **Refresh failure with data** (`status != ready`, `lastSync != nil`): a yellow banner
  above the screen content with the server message, “Live · <status> · showing the last
  loaded workspace” and **Retry**; the loaded data stays on screen. Inserted under the
  topbar on all six screens.
- **Live Refuse requires a reason, and the sheet is a true modal**: Refuse opens the
  “What is wrong?” bottom sheet (not the fixture confirm alert): title “What is wrong?”,
  a visible persistent “What is wrong” label over a 2–4 line wrapping editor (AppKit
  `NSTextView`, placeholder “Say what is wrong”), helper “A reason is required before the
  refusal is sent.” until a non-whitespace reason exists, then “The reason is sent with
  your refusal.” **Refuse** is disabled while blank; the store also refuses to dispatch
  an empty reason. Only `{"type":"refuse","id":…,"reason":…}` is sent. While open: the
  shell behind (Review, Approve/Refuse/Later, tab bar) is `.disabled(true)`,
  `allowsHitTesting(false)` and `accessibilityHidden(true)`; the store drops every event
  while the sheet is open; Cmd+1–4 are swallowed; Tab stays in the reason editor (never
  reaches the shell and never inserts a tab); the editor takes first responder on open,
  draws a 2 pt `act` focus ring while editing and restores the previous responder on
  dismiss; Escape/Cancel/X/scrim dismiss without dispatching; Cmd+Return sends when
  enabled. The sheet is announced (“What is wrong? …”). Its accessibility container no
  longer carries the old “Refuse this change?” label; the visible heading is the title.
  Cancel and Refuse are clickable; keyboard users have Escape (cancel) and Cmd+Return
  (send) while Tab is held in the editor.
- **Page comments are live-only thread cards**: the Page keeps the heading `Comments` /
  `Comments (N)` (N = `comments.count`) and the fixture path is untouched. When live
  `page.threads` is non-empty the comments render grouped by thread: each open thread
  shows its `said` lines (existing avatar/name/when/text row) then **Reply** and, when
  `mayResolve`, **Resolve**; each resolved thread shows a green **Resolved** chip plus
  **Open again** when `mayResolve`. The comments sit in one card, threads separated by
  inset hairlines; `No comments yet.` is in a quiet card. A live-only **Add a comment**
  quiet row sits in the card after the list, even when there are no threads; fixture mode
  has no such row and renders the old flat list.
- **Thread composer is a true modal**: **Add a comment** opens a bottom sheet titled
  “Add a comment” (context `Starts a new thread on “<page>”.`, field label `Comment`,
  placeholder `Write a comment`, helper `Posts as a new thread on this page.`, **Cancel** /
  **Post**); **Reply** opens “Reply” (context `Replying to <author>` + the first line
  quoted, field label `Reply`, placeholder `Write a reply`, helper `Adds your reply to
  this thread.`, **Cancel** / **Reply**). Both use the AppKit multiline editor, a
  persistent label, and a primary button disabled while the trimmed text is empty (the
  store also refuses to dispatch blank). Escape / Cancel / X / scrim close without
  sending; Cmd+Return sends when enabled; while open the shell is `.disabled`,
  `allowsHitTesting(false)` and `accessibilityHidden`, the store drops every other event,
  and Cmd+1–4 + Tab are swallowed — the same `isModalOpen` discipline as the refusal
  sheet. Confirm dispatches the matching event and adopts the returned state; the core
  toast shows (warn on failure). No optimistic UI: the server is the truth.
- **Page History is live-only, read-only and shown only when non-empty**: when live
  `page.history` is non-empty, the Page renders a `History (N)` section (heading trait;
  N = `page.history.count`) after the comments/threads section, rows in one card with
  inset hairlines; fixture mode has no
  History section and neither does a live page whose history is empty (for example after
  a failed `/v1/page/versions` fetch). Rows are newest first in the server’s order:
  `Version {version}` when `from == version`, otherwise `Versions {from}–{version}` (en
  dash), plus a small green `Current` chip with a check when `current`; a soft meta line
  joins `by {by}`, `{when}` and `from {folder}` with ` · `, dropping empty parts. Rows
  are static 44 pt labelled nodes with hairlines between them — no button trait, no
  hint, no tap, nothing dispatches `openPage`; titles and meta allow multi-line wrapping
  (`.fixedSize(horizontal: false, vertical: true)`), as elsewhere. There is no reload
  control in the section: a page reload (`refresh`, re-open) is what picks up a new
  version.
- **Search is a live-only route from Today**: the live-ready Today tool row has a labelled
  `Search` pill, first in the row (order Search, Journal, Graph, Members, Trust; 36 pt
  pills with 44 pt hit targets; fixture Today has no tool row; a live error-banner state
  hides it because the core ignores `openSearch` unless ready). It dispatches `openSearch`
  and pushes the Search screen: topbar `Search` + Back, the form in one card (a visible
  `Search pages` label over a single-line field — placeholder `Words to find`,
  accessibility label `Search pages`, Return submits — and a full-width 48 pt primary
  **Search** button disabled while the trimmed field is empty or an action is locking),
  and the status line. Copy follows the spec: empty query →
  `Type a word.`; words with no hits → `No page has these words. Try fewer, or another
  one.`; hits → `1 page` / `N pages` for `results.count`, or `The best N of M pages` when
  `total > results.count`. Results sit in one card (inset hairlines) in server order:
  title (semibold), the matching line (soft; hidden when empty or equal to the title),
  and `by · when`
  (`by`/`when` parts hidden when empty); each row is a 44 pt button labelled
  `Open <title>` with a hint carrying the line/meta and “Opens the page”, and dispatches
  `openPage(key)`. Opening a result pushes the Page; Back returns to the same results with
  the query mirrored in the field (no re-find); Back on Search returns to Today and clears
  search. The field’s draft text is host view state, synced from `state.search.query`
  when Search appears or is returned to. No optimistic results: the server’s returned
  state is the truth; a blank query is never sent (disabled button + store guard).
- **Journal is a live-only route from Today**: the live-ready Today tool row has a
  labelled `Journal` pill, after `Search` (order Search, Journal, Graph, Members, Trust;
  shown only while the connection is `ready`; fixture Today has no tool row). It dispatches
  `openJournal` and pushes the Journal screen: topbar `Journal` + Back, the soft subtitle
  `Everything that happened, the newest first`, then rows grouped under consecutive `day`
  headers in one card with inset hairlines (a new header whenever `day` changes; order kept). Each row shows the `sentence`
  (primary) and `when` (soft meta) with a 44 pt minimum; rows whose `pageKey` is non-empty
  are buttons that dispatch `openPage(pageKey)` and are labelled by the sentence with the
  hint `Opens the page`; rows without a page are non-interactive labelled text. The empty
  state is `Nobody did anything yet.` Opening a row pushes the Page; Back returns to the
  same Journal rows (no refetch); Back on the Journal returns to Today and clears it.
  No optimistic rows: the server’s returned state is the truth. There is no reload button
  on the Journal screen (calling `openJournal` again reloads; the entry is on Today).
- **Graph is a live-only route from Today**: the live-ready Today tool row has a labelled
  `Graph` pill, after `Journal` (order Search, Journal, Graph, Members, Trust; shown only
  while the connection is `ready`; fixture Today has no tool row). It dispatches
  `openGraph` and pushes the Graph screen: topbar `Graph` + Back, the view-owned subtitle
  `Everything here, and how it ties together.`, then two sections, each a card of rows
  with inset hairlines. **Things (N)** lists
  every thing in server order: `title` as-is and a meta line of kind label (`Page`,
  `Measured value`, `Task`, `Agent`, `Person`, `Mandate`), place, value (values only) and
  standing label (`Approved`, `Nobody looked yet`, `Waits for a yes`, `A person said no`;
  omitted when the thing has none), joined by ` · `. A thing with a non-empty `pageKey`
  (pages only) is a 44 pt button that dispatches `openPage(pageKey)` with the hint `Opens
  the page`; every other thing is static labelled text (no tap). **Connections (M)** lists
  every `sentence` verbatim as static, non-tappable text (44 pt min), including ` (older
  version)` when the core puts it there. Empty things → `Nothing here yet.` Opening a page
  thing pushes the Page; Back returns to the same Graph (no refetch); Back on the Graph
  returns to Today and clears it. No optimistic rows: the server’s returned state is the
  truth. The Today entry is hidden while the connection is not ready (the core ignores
  `openGraph` then). No reload button on the Graph screen (calling `openGraph` again
  reloads; the entry is on Today).
- **Members is a live-only route from Today**: the live-ready Today tool row has a
  labelled `Members` pill, after `Graph` (order Search, Journal, Graph, Members, Trust;
  shown only while the connection is `ready`; fixture Today has no tool row). It dispatches
  `openMembers` and pushes the Members screen: topbar `Members` + Back, the soft subtitle
  `Everyone in the space, what they may do here, and what they do now.`, then a
  **read-only** list in one card with inset hairlines, in the core’s order (people first,
  then agents): each
  row shows `name` (semibold) with a small `you` tag when `you` is true, and a meta line
  of kind label (`Person` / `Agent`), the `may` words as-is (e.g. `looks after it`,
  `writes`, `sees`, `says yes`) and, for agents only, a standing: `stands == "out"` →
  `Let go`; else `quiet` → `Away since <heard>` (or `Away` when `heard` is empty); else
  `Here, nothing to do`. People have no standing. No row is a button and nothing dispatches
  `openPage`; rows are 44 pt labelled static nodes with hairlines between them. Empty
  members → `Nobody is here yet.` Back on Members returns to Today and clears it. No
  optimistic rows: the server’s returned state is the truth. The Today entry is hidden
  while the connection is not ready (the core ignores `openMembers` then). No reload button
  on the Members screen (calling `openMembers` again reloads; the entry is on Today).
- **Trust is a live-only route from Today**: the live-ready Today tool row has a labelled
  `Trust` pill, last (order Search, Journal, Graph, Members, Trust; all five shown only
  while the connection is `ready`; fixture Today has no tool row, and there is no separate
  Live chip in the topbar — the live note is the footnote). The row scrolls horizontally
  (hidden indicator, the next pill peeks), so the five pills never squeeze the title. It
  dispatches `openTrust` and pushes the Trust screen: topbar `Trust` + Back, the
  view-owned subtitle `Who may say yes, the policies that hold, and what always needs a
  person.`, then four **read-only** sections (each list or empty copy in a quiet card;
  rule group rows in one card with inset hairlines). **Who may say yes** lists the
  approvers joined with `, ` (or `Nobody may say yes yet.`). **Policies (N)** lists approved policies: `title` (semibold) + soft meta
  `standsLabel · by {approvedBy} · for everyone` (or `for {onlyFor joined}`, with empty
  `by`/`when` parts dropped) `· when`; when `more > 0` a soft `and {more} more` follows;
  empty → `No policy holds now.` **Waiting for a yes (N)** lists waiting policies:
  `title` + `sentence` + soft `when`; empty → `Nothing waits for a yes.` **Rules (N)**
  groups the rules under consecutive `about` headers (server order, a new group whenever
  `about` changes): each group shows `aboutName` (heading) + small `aboutSays`, then one
  static 44 pt row per rule showing its `sentence` verbatim; empty → `Nothing always needs
  a person.` No row is a button and nothing dispatches `openPage`; rows are labelled
  static nodes with hairlines between them. Back on Trust returns to Today and clears it.
  No optimistic rows: the server’s returned state is the truth. The Today entry is hidden
  while the connection is not ready (the core ignores `openTrust` then). No reload button
  on the Trust screen (calling `openTrust` again reloads; the entry is on Today).
  `waiting.newer`/`trashed` and `rules.words`/`needs` are decoded but not shown separately
  (the core’s sentences already carry them).
- **Tasks are a live-only, read-only route from Today**: the live-ready Today tool row
  sits under the top bar; under “Your day”, after the task rows or `Nothing planned for
  this week.` (both inside the card), there is a 44 pt **All tasks** button row (label
  `All tasks`, hint `Opens all tasks`, soft chevron, hairline above) while the connection
  is `ready` — fixture Today has no such row and a live banner state hides it (the core
  ignores `openTasks` then). It
  dispatches `openTasks` and pushes the Tasks list: topbar `Tasks` + Back, a `Tasks`
  heading (heading trait), the subtitle `All tasks of all pages`, and the count line
  `{n} task` / `{n} tasks` / `No tasks` (server `total`). Groups render in the core’s order
  (You, then others by name, Nobody yet last), each under an `FKSectionHeader` heading with
  its own name. Rows are 44 pt buttons: title (semibold), a small stage chip — grey To
  do/Dropped, blue In work, yellow Waits for a yes, green Done — a soft meta `asked by X ·
  on P · until U · made A, B and N more` (empty parts dropped) and a soft chevron; each is
  labelled `title. stage. asked by …, on ….` with the hint `Opens the task` and dispatches
  `openTask(key)`; each group’s rows sit in a card with inset hairlines. Empty board:
  `Nobody asked for anything yet.` in a quiet card below the count; `more` adds the soft
  note `Not all tasks are shown.` Back on Tasks
  returns to Today and clears the board. No reload button on the list (calling `openTasks`
  again reloads; the Today entry is not visible on Tasks). Pushed screens keep the
  persistent bottom tab bar visible, the same as Trust and the other live routes, with
  Back in the topbar and Escape backing out.
- **Task detail is a live-only, read-only screen**: `openTask(key)` (only from a board row)
  pushes the Task screen: topbar `Task` + Back, a stage chip, the title (large, wraps,
  heading trait), the meta `For {forName} · asked by {askedBy}, {askedWhen}`, the optional
  second meta `On {pageTitle}` and/or `Until {until}` (both → `On X · until Y`; otherwise
  just the one), the goal paragraphs (split on blank lines, single line breaks kept), then
  only the non-empty sections, each an `FKSectionHeader` with its count: `What happened
  ({n})` (step rows: action semibold, soft `by {byName} · {when}`, optional words
  paragraph; one static label e.g. `started it. by You, just now.`), `What came out of it
  ({n})` (made titles), `Needs a yes ({n})` (needsYes titles), `Waits for ({n})` (blockedBy
  titles), `Missing results ({n})` (missing titles) and `Note` (the note text). Every row
  is STATIC: no page or task links, no buttons, no tick/state menu, nothing dispatches
  openPage/openTask. Back returns to the Tasks list with the board kept (no refetch); Back
  on the list returns to Today. The screen is read-only this round — no actions.
- **The live Page editor is a live-only route from an open Page**: the live Page shows a
  compact secondary **Edit page** button hugging its content, left-aligned (label `Edit
  page`, pencil icon, 44 pt high, 1 px `line` border, radius 12, hint `Opens the editor`,
  button trait) after the author/updated and approved lines and before the summary/body;
  fixture pages have no such button. It dispatches `editPage` and pushes the editor: topbar
  Back + `Edit page` (heading), the soft meta `Based on version {N}`, the form in one card:
  a `Title` field (persistent label; single-line, prefilled with `edit.title`), a `Body
  (Markdown)` field (persistent label; multiline `TextEditor` in the Capture style,
  prefilled with the raw `edit.body`, 240 pt tall and scrollable, placeholder `Write the
  page in Markdown.` when empty), the helper `The body is Markdown. Every save keeps an
  older version.`, and a pinned **Save page** button (48 pt, primary, above the tab bar;
  disabled while the trimmed title is empty, with the reserved helper `Add a title to
  save.` under the Title field like Capture). Save page trims the title and dispatches
  `saveEdit(title:body:)`; the core validates again (blank title → warn, no request).
  Success returns to the Page at the new version (new title/body, History gains the new
  line current, comments/threads kept) with `Saved “{title}”`. A `both` conflict keeps
  the editor open with `edit` unchanged and the warn toast `Someone else changed this
  page while you were editing. Nothing was saved.` — the draft in the fields stays, the
  connection stays ready (no banner); any other save failure keeps the editor and warns
  `Couldn’t save the page: …`; Edit again (Back then Edit page) refetches the newest
  version. Back (topbar or Escape) cancels like `cancelEdit`: the cached page returns, no
  request. Pushed and keeps the persistent bottom tab bar visible like Page/Trust; a
  toast shows above the pinned Save bar. The draft is reset from `edit` whenever
  `edit.key`/`edit.version` changes (entering, a newer version) and cleared when the
  editor is left; a toast on the same edit never overwrites it. Entering the editor
  announces `Edit page. Based on version {N}.`; save/conflict/failure toasts are announced
  by the toast path. No autosave, dirty tracking or unsaved-changes prompt; no rich text.
- **Devices & keys is a live-only Settings sub-screen**: live Settings gains a **Devices &
  keys** row (lock icon; subline `This device and the other keys in this space.`; a11y
  hint `Opens devices`; dispatches `openDevices`). It pushes the Devices screen: topbar
  Back + `Devices`, a quiet caption `N keys` (`No keys`), then **This device** (an
  `FKSectionHeader`, one card): teal lock tile 40/r12; name 17/600, a `sel`-tint `This
  device` chip, role 13.5 soft; a monospaced `Key {id}` pill + soft 12.5 `made {made}`
  meta (plus `ends`/`ended` when non-empty); the helper note `Signing out forgets this
  key on this device. The server does not end the key you are signed in with — end it
  from another key that may manage.` at 13.5 soft with a small lock icon; a hairline; then
  a full-width quiet **Sign out on this device** row (sign-out icon + 15/600 label +
  chevron, 46 pt; asks once through the sign-out confirm alert `Sign out on this Mac?`,
  then dispatches `signOut` → the blocking signed-out screen; the saved Keychain entry is
  forgotten). There is **no Revoke/End button for this device**: the server refuses ending
  the key you are signed in with. **Other keys (N)** lists every non-you key in the
  core’s order, each its own card: grey `key` tile 36; name 16/600 + role 13.5 (+ a grey `Ended`
  chip when ended); `Key {id}` pill + soft `made … · ends … · ended …` meta; an active
  key has a small red-tint danger **End** button (38 high, radius 10, 13.5/600, 44 pt min
  target; a11y label `End {name}'s key`, hint `Ends that key; it will stop working`) that
  opens the confirm alert `End “{name}”'s key?` / `That key will stop working.` / **End
  key** / Cancel and then dispatches `endKey(id)`; an ended key shows the `Ended` chip
  and its `ended` label and **no button** (name/meta soft). `No other keys.` when there
  are none, in a quiet card. Rows are static labelled nodes that wrap; actions are
  disabled while an action is locked
  (`actionLocked`). After ending another key the list reloads and shows the ended key
  (inactive) with the `Ended “{name}”` toast; a failure keeps the list and warns. Back
  (topbar or Escape) returns to Settings (no refetch); the persistent bottom tab bar
  stays visible; the screen is not reachable in fixture mode. Entering Devices announces
  `Devices. 2 keys.`; toasts are announced by the toast path.
- **Settings in live**: “Live workspace” shows Workspace, User, Server with a green
  “Connected” (or status) chip, Role and Last sync, plus `demo.note`. “Activity” keeps
  Waiting/Tasks/News/Pages and labels Approved/Refused/Added as counting “this session
  on this Mac only.” “Live session” has **Reload from server** (dispatches `reset`; the
  core refreshes and toasts “Reloaded from the server.”), **Devices & keys** (`Devices &
  keys. This device and the other keys in this space.`, hint `Opens devices`; opens the
  Devices screen) and **Sign out** (subline `Ends this session on this Mac and forgets
  its saved key.`; opens the confirm alert above; on confirm dispatches
  `signOut`, the core clears the workspace and the shell shows the blocking signed-out
  screen; the saved Keychain entry is deleted). No demo-only Reset confirm, no “Demo mode
  only.” copy. The build caveat changes to the live wording. Fixture Settings is
  unchanged.
- **No dead controls**: the live core only loads today (one day); there is no filter or
  page editing in fixture mode, and the live editor is the only page-writing control
  besides Capture. Search, Journal, Graph, Members, Trust, the Tasks list / Task detail,
  the Page editor and Devices & keys (live only), live page comments/threads, the live
  page History display (read-only — not a control: no restore, rollback, diff or version
  link) and the live sheets are the only such actions (fixture has none), and every
  visible control dispatches an event or is a local dismissal that exists in the live
  path. `All tasks`, `Edit page`, `Save page`, `Sign out on this device` and the active
  keys’ `End` buttons are real controls (openTasks/editPage/saveEdit/signOut/endKey); a
  task row dispatches `openTask`; nothing on the Task detail is a control; Devices has
  no End/Revoke action for this device’s own key.

Status mapping used by the error/signed-out surfaces: `loading` (Connecting), `ready`,
`signedOut`, `offline`/`network` (“The server didn’t answer”), `forbidden` (“This key
can’t see this workspace”), `version` (“The app and server don’t match”), `busy`,
`notFound`, `invalid`, `server`. The server message is always preferred over fallbacks.

### `--live-smoke` (headless; one JSON line; exit 0 iff ok)

Loads, requires a ready connection and a waiting item, opens the first item, proves a
blank reason cannot dispatch (state unchanged, sheet stays open), refuses with a real
reason, checks the `Refused “…”` warn toast, waiting − 1, refused + 1 and the connection
still ready, dispatches `refresh`, dispatches `reset` (Reload from server → info toast
“Reloaded from the server.”), then signs out and checks the workspace is cleared and
`liveBlock == .signedOut`, and finally compares `LiveApp.stateJson()` with the store. The key
and key path are never printed.

Reported run against a fresh lab server on `http://127.0.0.1:4680` (real
`mobile/live/serve.sh`, invented data), exit 0, **11/11 checks**:

```text
checks: liveConnectionReady, waitingPresent, openItem, refuseReasonRequired,
        refuseWithReason, refuseToast, connectionStillReady, refreshReady,
        reloadFromServer, signOutClearsWorkspace, coreStateMatches  (all ok)
steps:  init            status ready, user Ana, workspace larkmoor, waiting 1,
                        news 1, pages 1
        openItem        screen item, itemId handbook/how-we-work, title “How we work here”
        emptyReasonBlocked  still item, sheet open, waiting 1 (nothing sent)
        refuse          screen today, tab today, waiting 0, refused 1,
                        toast warn “Refused “How we work here””, status ready
        refresh         status ready, waiting 0
        reload          status ready, toast info “Reloaded from the server.”
        signOut         status signedOut, waiting 0, news 0, pages 0, user/workspace null,
                        liveBlock signedOut
```

Raw JSON is kept at `mobile/out/mvp-live-shots/live-smoke.json` (the 11-check run,
printed by `run.sh live-smoke`). The same binary answers fixture and live flags; there is
no fixture-only build.

### `--live-thread-smoke` (headless; one JSON line; exit 0 iff ok)

Opens `notes/chioggia` (fallback: the first page) on the live lab and drives the real
`AppStore`/`LiveApp` path; delta-based, so it can run on a page that already has threads.
Checks (17): `liveConnectionReady`, `openPage`, `modalBlocksShellEvents` (a tab event
dispatched while the comment composer is open is dropped by `isModalOpen`),
`escapeClosesComposerWithoutSend`, `commentComposerOpens` (title “Add a comment”, primary
“Post”), `blankCommentBlocked`, `pageCommentPosted` (`Commented` toast, a new open thread
with the text, comments +1), `replyComposerOpens` (title/primary “Reply”),
`blankReplyBlocked`, `cancelClosesComposerWithoutSend`, `threadReplyPosted` (`Replied`,
`said` +1 with the reply last, comments +1), `threadResolved` (`Resolved`, `resolved`
true), `resolvedThreadsAfterOpen` (open threads first), `threadReopened` (`Opened again`,
open again), `secondCommentPosted`, `finalThreadStates` (open thread A with the reply +
resolved thread B, comments +3), and `serverTruth` (a second `AppStore` reads the page
back from the server and matches threads/comments). The key is never printed. It mutates
the server page (adds comments/threads): use a disposable lab.

Reported run against `http://127.0.0.1:4702` (`mobile/live/serve.sh --dir
/tmp/fk-r6-swift-live --port 4702`), `mobile/swift/Mvp/run.sh live-thread-smoke
http://127.0.0.1:4702 /tmp/fk-r6-swift-live/person.key` → exit 0, **17/17 checks**. That
run started from comments 4 / 3 threads (left by an earlier smoke on the same disposable
lab), ended at comments 7 with open thread A (2 said) + resolved thread B (1 said) among
the threads, and the server-truth read matched. Steps in order: `openPage` →
`pageComment` (`ok:Commented`, 5 comments) → `threadReply` (`ok:Replied`, 6) →
`threadResolve` (`ok:Resolved`) → `threadReopen` (`ok:Opened again`) → `finalPage`
(`ok:Resolved`, 7 comments) → `serverTruth` (same 7 comments, same threads). Raw JSON:
`mobile/out/mvp-live-threads/live-thread-smoke.json`.

### `--live-search-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Search route through the real `AppStore`/`LiveApp` path (read-only: only
`openSearch` and `find`, i.e. `GET /v1/find`). Checks (13): `liveConnectionReady`,
`searchStartsNil` (the live state before Search has `search: null`), `openSearch` (screen
`search`, tab unchanged, item/page null, empty search `{query:"", results:[], total:0,
complete:true}`), `blankSubmitBlocked` (button disabled; a whitespace query dispatches
nothing and changes nothing), `findChioggia` (`1 page`, the single result
`notes/chioggia`, title `Chioggia`, non-empty `when`, `line` equal to the title; no
toast), `findPrice` (result line `The price of a kilo of Chioggia is 50.`), `openResult`
(screen `page`, the result’s page, search state kept), `backToResults` (Back returns to
screen `search` with the same query/results — no re-find; a stale field draft is replaced
by `syncSearchFieldFromState`), `fieldReflectsQueryOnReturn`, `findNone` (`zzzz` → results
`[]`, total 0, query kept), `blankKeepsPreviousSearch`, `backToToday` (screen `today`, tab
unchanged, `search: null`), and `serverTruth` (a second `AppStore` runs the same
`chioggia` find and matches query/total/complete and the stable key/title/line/by fields;
relative `when` must be non-empty). The key is never printed.

Reported run against `http://127.0.0.1:4713` (`mobile/live/serve.sh --dir
/tmp/fk-r7-swift-live --port 4713`), `mobile/swift/Mvp/run.sh live-search-smoke
http://127.0.0.1:4713 /tmp/fk-r7-swift-live/person.key` → exit 0, **13/13 checks**. Steps:
`openSearch` (search, empty) → `findChioggia` (1 result, `Chioggia`, “4 min ago”) →
`findPrice` (line `The price of a kilo of Chioggia is 50.`) → `openResult` (page
`notes/chioggia`, search kept) → `backToResults` (search, same results, field `price`) →
`findNone` (`zzzz`, empty) → `backToToday` (today, `search: null`) → `serverTruth` (same
result set). Raw JSON: `mobile/out/mvp-live-search/live-search-smoke.json`.

### `--live-journal-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Journal route through the real `AppStore`/`LiveApp` path on a **fresh**
lab (it approves the seeded waiting item, so run it once on a new lab). Checks (13):
`liveConnectionReady`, `journalStartsNil` (live state before the Journal has
`journal: null`), `dayGrouping` (pure view helper: a new header whenever `day` changes,
order kept — `Today,Today,Yesterday,30 December,Today` → groups 2/1/1/1), `openJournal`
(screen `journal`, tab unchanged, item/page/search null, no toast, 3 seeded rows `writer
wrote How we work here`, `writer wrote Chioggia`, `You wrote price/chioggia`),
`freshEntriesMapped` (page keys `handbook/how-we-work`, `notes/chioggia`,
`price/chioggia`; all `day = Today`; non-empty `when`/`id`; by writer/writer/Ana; act
did/did/did; titles; unique ids), `valueRowWarnsAndStays` (`openPage("price/chioggia")` →
warn toast `That page has no readable text.`, page null, screen and rows unchanged),
`openPageRow` (the Chioggia row → screen `page`, `notes/chioggia`, rows kept, no toast),
`backToJournal` (Back → screen `journal` with the same rows, page null), `approveWaiting`
(the seeded item is approved: waiting 0, approved 1, ok toast `Approved “How we work
here”`), `openJournalAfterApprove` (4 rows: `You approved How we work here` first with
page `handbook/how-we-work`, by Ana, act did, title `How we work here`, day Today,
non-empty when; then the original three with the same ids), `reloadOnJournal`
(`openJournal` again while on the Journal keeps the same 4 rows in place), `backToToday`
(screen `today`, tab unchanged, `journal: null`, page null), and `serverTruth` (a second
`AppStore` opens the Journal and matches the 4 rows’ stable fields; `when` required
non-empty; `complete`). The key is never printed.

Reported run against `http://127.0.0.1:4724` (`mobile/live/serve.sh --dir
/tmp/fk-r8-swift-live --port 4724`), `mobile/swift/Mvp/run.sh live-journal-smoke
http://127.0.0.1:4724 /tmp/fk-r8-swift-live/person.key` → exit 0, **13/13 checks** (the
direct binary on 4724 also 13/13; the wrapper was exercised on a clean lab on 4726).
Steps: `openJournal` (3 rows, all Today) → `valueRow` (warn, stays) → `openRow` (page
`notes/chioggia`) → `backToJournal` (same rows) → `approve` (waiting 0, ok `Approved “How
we work here”`) → `openJournalAfterApprove` (4 rows, approval first) → `reloadOnJournal`
(same 4) → `backToToday` (today, `journal: null`) → `serverTruth` (same 4 rows). Raw JSON:
`mobile/out/mvp-live-journal/live-journal-smoke.json`.

### `--live-graph-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Graph route through the real `AppStore`/`LiveApp` path on a **fresh** lab
(it approves the seeded waiting item, so run it once on a new lab). Checks (15):
`liveConnectionReady`, `graphStartsNil` (live state before the Graph has `graph: null`),
`labelMapping` (pure view helpers: all six kind labels, four standing labels, the meta
order kind → place → value → standing and the row labels `title. meta`), `openGraph`
(screen `graph`, tab unchanged, item/page/search/journal null, no toast, `total == 5`,
`complete`, 5 things, 3 lines), `freshThingsMapped` (keys `agents/writer`,
`handbook/how-we-work`, `notes/chioggia`, `people/ana`, `price/chioggia`; titles `writer`,
`How we work here`, `Chioggia`, `ana`, `chioggia`; kinds agent/page/page/person/value;
places; standings `""`/`waits`/`nobody`/`""`/`nobody`; values `…`/`50`; pageKeys only for
the two pages), `freshLinesMapped` (the three `made` sentences and from/to keys; no
`behind`), `onlyPageThingsTappable` (only page things carry a `pageKey`), `statusText`
(`5 things, 3 connections.`, and `Nothing here yet.` for nil/empty), `openPageThing` (the
first page thing → screen `page`, `handbook/how-we-work`, graph kept), `backToGraph` (Back
→ screen `graph`, the same graph, page null), `approveWaiting` (the seeded item: waiting
0, approved 1, ok toast `Approved “How we work here”`), `openGraphAfterApprove` (5 things
with handbook standing `approved`, Chioggia and the value still `nobody`, value `50`;
4 lines in order: made by writer, `How we work here was approved by Ana` (kind
`approved`, handbook → people/ana), Chioggia made, price/chioggia made; status `5 things,
4 connections.`), `reloadOnGraph` (`openGraph` again on the Graph keeps the same 5
things/4 lines in place), `backToToday` (screen `today`, tab unchanged, `graph: null`),
and `serverTruth` (a second `AppStore` opens the Graph and matches the 5 things/4 lines).
The key is never printed.

Reported run against `http://127.0.0.1:4734` (`mobile/live/serve.sh --dir
/tmp/fk-r9-swift-live --port 4734`) — the first run exposed a missing trailing full stop
in the announcement status text (`statusText` and `openGraphAfterApprove` failed;
everything else passed); after fixing `fkGraphStatusText`, a clean run on a fresh lab on
`4736` → exit 0, **15/15 checks**, and `run.sh live-graph-smoke` on a fresh `4740` also
15/15. Steps: `openGraph` (5 things, 3 lines) → `openPageThing`
(handbook/how-we-work) → `backToGraph` (same graph) → `approve` (waiting 0, ok “Approved
…”) → `openGraphAfterApprove` (handbook `approved`, 4 lines) → `reloadOnGraph` (same
5/4) → `backToToday` (today, `graph: null`) → `serverTruth` (same 5 things/4 lines). Raw
JSON: `mobile/out/mvp-live-graph/live-graph-smoke.json`.

### `--live-members-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Members route through the real `AppStore`/`LiveApp` path (read-only:
`openMembers` plus cross-route opens; nothing is approved or changed, and no row opens a
page). Checks (10): `liveConnectionReady`, `membersStartsNil` (live state before Members
has `members: null`), `labelMapping` (pure view helpers: kind labels, agent standing rules
— `out` → `Let go`; `quiet` + heard → `Away since 2 min ago`; quiet with no heard → `Away`;
else `Here, nothing to do`; people carry no standing; meta and row labels including
`Ana, you. Person · looks after it`), `statusText` (`2 members` / `1 member` /
`Nobody is here yet.`), `openMembers` (screen `members`, tab unchanged, item/page/search/
journal/graph null, no toast, 2 rows `Ana` then `writer`, `complete`),
`freshMembersMapped` (Ana: `people/ana`, person, `manage`, may `looks after it`, `you`
true, no stands/place/heard, quiet/byHand false; writer: `agents/writer`, agent, `work`,
may `writes`, `you` false, `stands == "team"`, `place == "writes"`, quiet false, byHand
true, non-empty `heard`), `reloadOnMembers` (`openMembers` again on Members keeps the
same rows in place), `crossClear` (Search, Journal and Graph each clear Members; Members
clears them and reloads the same rows), `backToToday` (screen `today`, tab unchanged,
`members: null`), and `serverTruth` (a second `AppStore` opens Members and matches the
2 rows; agent `heard` non-empty). The key is never printed.

Reported run against `http://127.0.0.1:4744` (`mobile/live/serve.sh --dir
/tmp/fk-r10-swift-live --port 4744`) → exit 0, **10/10 checks** (direct binary and
`run.sh live-members-smoke` both 10/10; the smoke is read-only and can run on a fresh lab
without consuming the waiting item). Steps: `openMembers` (2 rows: Ana, writer) →
`reloadOnMembers` (same 2) → `crossClear` (→ search → journal → graph → members; the
other routes are null each time) → `backToToday` (today, `members: null`) → `serverTruth`
(same 2 rows). Raw JSON: `mobile/out/mvp-live-members/live-members-smoke.json`.

### `--live-trust-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Trust route through the real `AppStore`/`LiveApp` path (read-only:
`openTrust` plus cross-route opens; nothing is approved or changed, and no row opens a
page). Checks (10): `liveConnectionReady`, `trustStartsNil` (live state before Trust has
`trust: null`), `labelMapping` (pure view helpers: approvers line incl. `Nobody may say
yes yet.`; policy meta for `Holds now`/`Begins later`/`Ended`, `by`, `for everyone` vs
`for manage, approve`, `when`; waiting row label; consecutive `about` grouping
`rules×2,agents×1,rules×1`), `statusText` (`36 rules` / `1 rule` / `Nothing always needs
a person.`), `openTrust` (screen `trust`, tab unchanged, item/page/search/journal/graph/
members null, no toast, `complete`, approvers `[Ana]`, policies `[]`, waiting `[]`,
`more == 0`, 36 rules), `freshTrustMapped` (groups in order `rules 7`, `agents 3`,
`rights 9`, `decided 6`, `waits 11`; every group has an `aboutName`/`aboutSays` and every
rule has `about`/`words`/`needs`/`sentence`; first group `The rules we work by` / `The
handbook, policies, playbooks and how we work`; first sentence `Moving something into or
out of the handbook needs a person who may approve.`; last group `Work that waits for a
person`; last sentence `Signing the results of work needs a person who may approve.`),
`reloadOnTrust` (`openTrust` again on Trust keeps the same 36 rules in place),
`crossClear` (Search, Journal, Graph and Members each clear Trust and each other; Trust
clears them and reloads the same rules), `backToToday` (screen `today`, tab unchanged,
`trust: null`), and `serverTruth` (a second `AppStore` opens Trust and matches the
approvers and 36 rules). The key is never printed.

Reported run against `http://127.0.0.1:4754` (`mobile/live/serve.sh --dir
/tmp/fk-r11-swift-live --port 4754`) → exit 0, **10/10 checks** (direct binary and
`run.sh live-trust-smoke` both 10/10; read-only, can run on a fresh lab without consuming
the waiting item). Steps: `openTrust` (Ana; policies 0; waiting 0; 36 rules in groups
7/3/9/6/11) → `reloadOnTrust` (same 36) → `crossClear` (→ search → journal → graph →
members → trust; the other routes are null each time) → `backToToday` (today, `trust:
null`) → `serverTruth` (same approvers/36 rules). Raw JSON:
`mobile/out/mvp-live-trust/live-trust-smoke.json`.

### `--live-history-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Page history through the real `AppStore`/`LiveApp` path on a **fresh** lab
and edits `notes/chioggia` once as the signed-in person (so the server does not merge the
edit). Checks (7): `liveConnectionReady`, `historyLabelMapping` (pure view helpers:
`fkVersionLabel` → `Version 1`, `Version 3`, `Versions 1–2`, `Versions 3–5`;
`fkHistoryMeta` → `by Ana · just now`, `by Ana · just now · from notes`, `just now`, `""`;
`fkHistoryRowLabel` → `Version 2, current. by Ana, just now.`, `Version 1. by writer, just
now.`, `Version 3.`, `Versions 3–5. by Ana, 2 min ago, from notes.`), `freshHistory`
(`openPage("notes/chioggia")`: 1 line `{version:1, from:1, by:"writer", current:true,
folder:"", when non-empty}`, body is the two seeded paragraphs, screen `page`, no toast),
`seedSecondVersion` (spawns `target/debug/factkeep artifact edit notes/chioggia --saw 1 --old
'It is sweet, and a little salty.' --new 'It is sweet, salty and crisp.'` with
`FACTKEEP_STORE=<address>` and the key in the CLI’s environment, from the repository root;
exit 0 and `notes/chioggia  version 2  written`), `refreshTwoLines` (on the still-open page
`refresh`: screen `page`, `notes/chioggia`, history 2 lines newest first — `{version:2,
from:2, by:"Ana", current:true, folder:""}` then `{version:1, from:1, by:"writer",
current:false}`, both `when` non-empty — body shows `It is sweet, salty and crisp.`,
connection ready), `backToToday` (screen `today`, page null), and `serverTruth` (a second
`AppStore` opens the page and matches the 2 history lines and the new body). The key is
never printed.

The smoke spawns the edit with Foundation `Process` (no shell, no network API; the
environment variable name is assembled at runtime so the host sources carry no
credential-shaped literal — the `fixture-only-clean` gate scans for that name). Run it from
the repository root (where `target/debug/factkeep` lives) on a fresh lab (the 1-line fresh
case requires `notes/chioggia` at version 1). The person edit empties Today’s news on the
fresh lab (the page stops being news): the `page` QA scenario now falls back to
`notes/chioggia` for that case, and `--live-thread-smoke` (which needs a page from the news
cache) should still be run on a fresh lab. QA-lab caution: after picking a port, verify the
listener is your lab (`server.log` says `listening on http://127.0.0.1:<port>` and the CLI
`state` answers `ready 1` with your key file) before seeding/running; a lab another run
started on the same port answers your seeding with its own keys and the smokes report
`signedOut`.

Reported run against `http://127.0.0.1:4796` (`mobile/live/serve.sh --dir
/tmp/fk-r12-swift-live-ev4 --port 4796`; verified mine: `server.log` listening + CLI
`ready 1`), direct binary → exit 0, **7/7 checks**; the wrapper `mobile/swift/Mvp/run.sh
live-history-smoke http://127.0.0.1:4798 …` on a separate fresh verified lab was also
exit 0, **7/7** (and rebuilt the same 30,805,776-byte binary). Steps: `openPage` (1 line:
`Version 1` by writer, current; body old sentence) → `seedSecondVersion` (exit 0,
`notes/chioggia  version 2  written`, `line 5: "It is sweet, and a little salty." is now
"It is sweet, salty and crisp."`) → `refresh` (2 lines: `Version 2` by Ana, current;
`Version 1` by writer; body new sentence) → `backToToday` → `serverTruth` (same 2 lines).
Raw JSON: `mobile/out/mvp-live-history/live-history-smoke.json`.

Server truth, `GET /v1/page/versions?key=notes/chioggia` after the edit: `versions` 2
entries newest first — `{version: 2, from: 2, by: people/ana}` and `{version: 1, from: 1,
by: agents/writer}` — `complete: true` (kept at
`mobile/out/mvp-live-history/server-truth-page-versions.json`). The merged-burst shape
(`from < version`) is checked through the label helper (`Versions 1–2`, `Versions 3–5`);
the lab produced only single versions (`from == version`).

### `--live-tasks-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Tasks board and Task detail through the real `AppStore`/`LiveApp` path on
a **fresh** lab and creates three tasks through the real API — the documented `factkeep
assign` CLI (`target/debug/factkeep assign <temp.json>`, which POSTs
`/v1/do/task.assign` as the signed-in person; the key goes in the CLI’s environment only
and the temp JSON is removed after). Checks (11): `liveConnectionReady`,
`taskLabelMapping` (pure view helpers: stage tones `to_do=grey`, `in_work=blue`,
`waits=yellow`, `done=green`, `dropped=grey`, unknown grey; `fkTaskRowMeta` → `asked by
You · on Chioggia · until 2026-12-31 · made Offers, Prices and 2 more`; `fkTaskRowLabel`
→ `Compare the two offers. To do. asked by You, on Chioggia, until 2026-12-31, made
Offers, Prices and 2 more.`; empty-asker and one-made variants; `fkTaskCountText` /
`fkTasksStatusText` → `No tasks`, `1 task`, `3 tasks`; `fkTaskDetailMeta` → `For writer ·
asked by You, just now`; the second meta → `On Chioggia · until 2026-12-31`, `On
Chioggia`, `Until 2026-12-31`, `""`; `fkTaskStepLabel` → `started it. by You, just now.`
and `answered. by Ana, 1 min ago. Use euros.`; `fkTaskParagraphs` splits on blank lines
and keeps single line breaks), `openTasksEmpty` (opens Trust first, then `openTasks`:
screen `tasks`, tab unchanged, `toast nil`, `task nil`, Trust and the other routes
cleared, `total 0`, no groups, `complete`, `more false` — a fresh lab has no tasks),
`seedThreeTasks` (the CLI exits 0 and prints `asked for` ×3), `boardThreeGroups`
(`openTasks` reload: 3 groups in order `You`, `writer`, `Nobody yet`, one line each —
`check-price` in You, `compare-offers` in writer, `tidy-notes` in Nobody yet; `total 3`,
`complete`, `more false`; all `where` `to_do`/`To do`, `askedBy You`, `forName`
`You`/`writer`/`Nobody yet`, `pageTitle Chioggia` on compare-offers only, no made/until),
`openTaskDetail` (`openTask` on compare-offers: screen `task`, board kept; title, `To do`,
goal `Compare the two offers and write down which is cheaper.`, `forName writer`, `askedBy
You`, non-empty `askedWhen`, `pageKey notes/chioggia`, `pageTitle Chioggia`, `until ""`,
`note ""`, refs empty, one step `{version:1, byName:"You", action:"started it",
words:""}` with non-empty `when`), `liveLabels` (the live rows’ labels/meta and the detail
meta/second meta/step label match the real values), `backToTasks` (Back: screen `tasks`,
`task nil`, board kept with the same groups/keys), `backToToday` (Back: `today`,
`taskBoard nil`, `task nil`), `openTaskOnlyFromBoard` (`openTask` from Today changes
nothing — the store does not dispatch it), and `serverTruth` (a second `LiveApp` loads
the board, matches groups/total and the stable line fields, opens the same task and
matches title/goal/where/for/asker/page/steps). The key is never printed.

The smoke needs a fresh lab (the first check requires an empty board) and the repository
root (`target/debug/factkeep`); it creates `compare-offers`, `check-price` and `tidy-notes`
as the person, so all three show `asked by You` (the 4780 lab’s two agent-asked tasks
show `asked by writer`; the same helper renders both). `check-price` is for the person
(group `You`), `compare-offers` for `agents/writer`, `tidy-notes` has no `for` (group
`Nobody yet`). QA-lab caution as in the history smoke: verify the listener is your lab
(`server.log` listening + CLI `ready` with your key file) before seeding.

Reported runs: direct binary on fresh verified `http://127.0.0.1:4785` (`mobile/live/serve.sh
--dir /tmp/fk-r13-swift-live-fresh --port 4785`) → exit 0, **11/11 checks**; the wrapper
`mobile/swift/Mvp/run.sh live-tasks-smoke http://127.0.0.1:4787 …` on a separate fresh
verified lab → exit 0, **11/11** (on 4787 after the graph smoke, still an empty board).
Steps: `openTasks` (empty board, Trust cleared) → `seedThreeTasks` (exit 0:
`sys/tasks/2026-12-31-…/compare-offers  asked for`, `…/check-price  asked for`,
`…/tidy-notes  asked for`) → `openTasks` (3 groups: You `Check the price of Chioggia`;
writer `Compare the two offers`; Nobody yet `Tidy the notes`; all `To do`, `asked by You`;
`on Chioggia` on compare-offers only) → `openTask(compare-offers)` → Back → Back. Raw JSON:
`mobile/out/mvp-live-tasks/live-tasks-smoke.json` (4785; the wrapper run is
`live-tasks-smoke-wrapper.json`). Server truth from the seeded lab (`GET /v1/tasks` and
`GET /v1/task?task=…`): 3 lines in server order (`compare-offers`, `check-price`,
`tidy-notes`), `total 3`, `complete true`; the compare-offers story has `task {title, goal,
for: "agents/writer", asked_by: "people/ana", page: "notes/chioggia", state: "open"}` and
one step at version 1 — kept at `server-truth-tasks.json` / `server-truth-task.json`.

### `--live-edit-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Page editor through the real `AppStore`/`LiveApp` path on a **fresh** lab
and lets the writer save a concurrent version through the real CLI. Checks (14):
`liveConnectionReady`, `editorLabels` (pure helpers: `fkEditBasedOnText(1)`/`(3)` →
`Based on version 1` / `Based on version 3`; `fkEditAnnouncement(edit)` → `Edit page.
Based on version 2.`, `fkEditAnnouncement(nil)` → `Edit page.`; `fkEditTrimmedTitle` trims
and empties whitespace), `openChioggia` (openPage notes/chioggia: page, 1 history line v1
current, old body, `edit nil`), `editPage` (screen `edit`; `edit == {key:"notes/chioggia",
title:"Chioggia", body: raw `# Chioggia\n\n…`, version:1}`; page kept; the draft
`editTitle`/`editBody` initialised from `edit`), `emptyTitle` (`saveEdit("  ", "x")` →
stays `edit`, warn `A page needs a title.`, `edit` unchanged, no request), `saveEdit`
(title `Chioggia greens`, body `# Chioggia greens\n\nMarkdown body from the phone.\n` →
screen `page`, `edit nil`, page title `Chioggia greens`, body `Markdown body from the
phone.`, History 2 lines newest first — v2 Ana current, v1 writer —, toast ok `Saved
“Chioggia greens”`), `editPageAgain` (version 2, the saved raw Markdown, title `Chioggia
greens`, draft reset from the new baseline), `refreshWhileEditing` (`retryConnection` on
the editor is a no-op: screen/edit/toast unchanged, connection ready), `writerEdit` (the
writer saves v3 through `target/debug/factkeep artifact edit notes/chioggia --saw 2 --old
'Markdown body from the phone.' --new 'Markdown body edited by writer.'` with the agent
key + `FACTKEEP_AGENT=writer`; exit 0), `conflict` (the losing draft typed into the
editor, then stale `saveEdit`: screen stays `edit`, `edit` unchanged at v2, warn `Someone
else changed this page while you were editing. Nothing was saved.`, connection ready,
error nil, the cached page unchanged (v2), the draft fields keep `Phone draft that
loses.`, the server is still v3), `backToPage` (Back = cancel: screen `page`, `edit nil`,
the cached v2 page kept, toast nil, draft cleared), `editPageNewest` (editPage again →
version 3 with the writer raw Markdown, draft reset to the v3 baseline), `cancelEdit`
(screen `page`, `edit nil`, cached page kept), and `serverTruth` (a second `AppStore`
opens `notes/chioggia`: title `Chioggia greens`, body `Markdown body edited by writer.`,
History 3 lines newest first — v3 writer current, v2 Ana, v1 writer). The key is never
printed.

The smoke needs a fresh lab, the repository root (`target/debug/factkeep`) and the writer
key `agent.key` next to the person key file (`serve.sh` creates both). It saves the page
and lets the writer save a concurrent version: it mutates `notes/chioggia` (v1 → v3).
Reported runs: direct binary on fresh verified `http://127.0.0.1:4833` → exit 0, **14/14
checks**; the wrapper `mobile/swift/Mvp/run.sh live-edit-smoke http://127.0.0.1:4834 …`
on a separate fresh verified lab → exit 0, **14/14** (and rebuilt the same 32,415,968-byte
binary). Steps: `openChioggia` → `editPage` (raw `# Chioggia` Markdown, v1) → `emptyTitle`
(warn) → `saveEdit` (page `Chioggia greens`, `Markdown body from the phone.`, History
[v2 Ana current, v1 writer], `Saved “Chioggia greens”`) → `editPageAgain` (v2) →
`refreshWhileEditing` (no-op) → `writerEdit` (v3) → `conflict` (warn, stays edit, v2
baseline, draft kept) → `backToPage` (cached v2) → `editPageNewest` (v3 raw writer body)
→ `cancelEdit` → `serverTruth` (v3 page, History 3 lines). Raw JSON:
`mobile/out/mvp-live-edit/live-edit-smoke.json` (direct) and `live-edit-smoke-wrapper.json`.

Server truth from the post-smoke lab (`GET /v1/page?key=notes/chioggia` and `GET
/v1/page/versions?key=notes/chioggia`): `version 3`, `text.title "Chioggia greens"`,
`text.markdown "# Chioggia greens\n\nMarkdown body edited by writer.\n"`; versions `[(3,
3, agent), (2, 2, person), (1, 1, agent)]`, `complete: true` — kept at
`server-truth-page.json` / `server-truth-page-versions.json`.

### `--live-devices-smoke` (headless; one JSON line; exit 0 iff ok)

Drives the live Devices screen through the real `AppStore`/`LiveApp` path on a **fresh**
lab. Checks (11): `liveConnectionReady`; `deviceLabels` (pure helpers: `fkDeviceRowLabel`
→ `Ana, manage, this device, key 0715952a, made just now.`, `writer, work, key 9c2e41b0,
made just now.`, `writer, work, key 9c2e41b0, made just now, ended just now.`;
`fkDeviceKeyMeta` → `made just now`, `made just now · ended just now`;
`fkDevicesStatusText` → `No keys`, `2 keys`); `goToSettings` (Tab settings → screen/tab
settings, devices nil); `openDevices` (screen devices, tab settings, toast nil, 2 keys in
order Ana (you, manage, active, made `just now`, ends/ended empty) then writer (work, not
you, active), `yours` = Ana’s id, `complete`); `backToSettings` (screen settings, devices
nil, tab settings, no toast); `openDevicesReload` (openDevices again → devices, same 2
keys, this device first); `endOtherKey` (`endKey(writer id)` → stays devices, ok toast
`Ended “writer”`, list reloaded [Ana you active, writer active false, not you, ended
non-empty], `yours` unchanged); `serverTruthEnded` (a second `AppStore`: Settings →
Devices sees the writer key ended/inactive and Ana active); `selfEndRefusal` (the UI never
offers End for this device; calling the store directly with Ana’s id → stays devices,
tab settings, connection status `invalid`, warn toast starting `Couldn't end that key:
this is the key you are signed in with`, list kept with Ana still active and writer still
ended, `yours` unchanged); `keychainRoundTrip` (a distinct test service
`dev.factkeep.mobile.live.smoke-test` / account `device-smoke`: save → load matches →
clear → load nil; **blocked** in this macOS session — see below); `signOutOnThisDevice`
(when the Keychain works, first save the lab key to the default item and verify it loads;
`signOut()` → connection `signedOut`, address kept, devices nil, and the saved entry is
gone; with the Keychain blocked the save/clear clause is skipped and the
connection/devices clauses are still checked). The key is never printed.

The smoke ends the writer key and signs out: use a fresh lab (and do not reuse it).

**Keychain finding (this session):** macOS denied Keychain writes: `SecItemAdd` returned
OSStatus **100001 = `UNIX[Operation not permitted]`** (a standalone `swiftc` probe and
`security add-generic-password` failed the same way), and reads return
`errSecItemNotFound`. So `keychainRoundTrip` is reported `ok: false, blocked: true,
detail: "The Keychain refused (OSStatus 100001: UNIX[Operation not permitted])."`,
listed under `blockedChecks` and top-level `keychain: {roundTrip: "blocked", …}`; it is
**not** counted in `failures`, so the smoke exits 0 with **10/11 green + 1
environment-blocked**. The default-service save/clear on sign-out is likewise skipped as
blocked. This is an environment limit, not a verified Keychain round-trip.

`--remember` / saved sign-in, exactly what ran (fresh 4862):
1. `factkeep-mvp --live http://127.0.0.1:4862 --key-file <person.key> --remember
   --gui-smoke 2` → exit 0, JSON ready (Ana, larkmoor, waiting 1, 390×844); stderr:
   `factkeep-mvp: the saved sign-in was not kept in the Keychain: The Keychain refused
   (OSStatus 100001: UNIX[Operation not permitted]).` (non-fatal; the live connect
   worked).
2. `factkeep-mvp --live http://127.0.0.1:4862 --gui-smoke 2` (NO `--key-file`) → exit 1,
   stderr: `factkeep-mvp: No saved sign-in for http://127.0.0.1:4862. Start once with
   --key-file PATH --remember to save it in the Keychain, or pass --key-file PATH.`
Because the Keychain cannot be written here, the saved sign-in could not reach ready in
process 2; the code path (save on ready, read on missing key file, clear on signedOut) is
implemented and the error paths are exercised. Kept at `remember-saved-signin.json` /
`keychain-findings.txt`.

Reported runs: direct binary on fresh verified `http://127.0.0.1:4861` → exit 0, 10/11
green + `keychainRoundTrip` blocked (`live-devices-smoke.json`); the wrapper
`mobile/swift/Mvp/run.sh live-devices-smoke http://127.0.0.1:4862 …` → exit 0, same
10/11 + blocked (`live-devices-smoke-wrapper.json`). Server truth (`GET /v1/keys`): 4862
initially Ana (you, active) + writer (active); after the smoke writer ended (`ended_at`
set) and Ana still active — `server-truth-keys-initial.json` /
`server-truth-keys-ended.json`; 4861’s post-smoke keys in
`server-truth-keys-direct-smoke.json`. No new `--gui-action`.

### `--live-snapshot` (AppKit off-screen renders of live screens; QA only)

Read-only against the server except the `signed-out` scenario (signs only this session
out) and the explicit QA `--kill-server-pid` hook. Scenarios: `today`, `inbox`, `review`,
`page`, `page-threads`, `comment-dialog`, `reply-dialog`, `search-empty`, `search-results`,
`search-price`, `search-none`, `search-page`, `journal`, `graph`, `members`, `trust`,
`capture`, `settings`, `refuse-empty`, `refuse-reason`, `signed-out`, plus `error-banner` when `--kill-server-pid` is given
(load, stop that disposable server, refresh → failure with data kept). Same non-blank ink
check as the fixture snapshots. `page-threads` opens the first page carrying threads
(fallback: first page); `comment-dialog` fills the Add-a-comment composer; `reply-dialog`
fills a Reply composer on the first open thread (no-op if there is none). Search QA:
`search-empty` opens Search with an empty query; `search-results` finds `chioggia`;
`search-price` finds `price` (shows the matching line); `search-none` finds `zzzz`;
`search-page` finds `chioggia` and opens the first result (the page reached from Search);
`journal` opens the live activity feed (fresh lab: the 3 seeded rows; after an approval:
4 with the approval first); `graph` opens the live things + connections reading (fresh
lab: 5 things, 3 connections; after an approval: 4 connections with the approval line);
`members` opens the live people + agents list (fresh lab: Ana then writer); `trust` opens
the live Trust page (fresh lab: Ana may say yes, no policies/waiting, 36 rules in five
about groups); `page` opens the first page in the loaded news (the fresh lab’s
`notes/chioggia`); after a person edited the only news page the news cache is empty, so
the scenario falls back to `notes/chioggia` (the page then still renders from the core’s
page state, with its History); on a fresh lab the live Page includes the `History (1)`
section from `page.history`. `tasks` opens the live Tasks board — on a fresh lab that is
the **empty** Tasks screen (`No tasks`, `Nobody asked for anything yet.`), which is what
the default fresh-lab baseline records; on a seeded lab it renders the groups. A `task`
scenario (the detail) exists but is appended **only when the `--only` filter names it**,
so the default fresh-lab set stays deterministic (a fresh lab has no task to open): it
opens the board first, then the seeded `compare-offers` task when present, else the first
board line. `edit` opens `notes/chioggia` and its editor — on a fresh lab the editor at
version 1 with the raw Markdown (`# Chioggia …`), which the default fresh-lab baseline
records. Two seeded-lab scenarios exist only under an explicit `--only` filter so the
default set stays deterministic: `edit-saved` (open the editor and save the whole page →
the Page after the save, v2 with History (2)) and `edit-conflict` (open the editor, let
the writer save a newer version through the real CLI, type the losing draft and save
stale → the editor with the conflict toast and the draft in the fields). The full default
set is now **24 scenarios × light/dark = 48 PNGs** (plus the separate error runs). `devices`
opens live Settings → Devices & keys (fresh lab: `This device` Ana active + `Other keys (1)`
writer active); `devices-ended` is filter-only (mutates the lab: opens Devices, ends the
writer key → renders the list with the `Ended` chip and no button). task-58 added
`devices-light.png` / `devices-dark.png` (live-host 52 → 54 entries; baseline 95 → 97) and
changed `settings-*` (the new Devices & keys row and the Sign out subline). task-60
(round 18) re-rendered the default fresh set: 24 scenarios = **48 PNGs**, `ok: true`, min
ink 1,094, with the card/tool-row/Devices look. Pre-record drift below.

Reported runs and images (the lead-owned `mobile/out/mvp-live-shots/` is regenerated and
its live-host baseline re-recorded by the lead after each UI change; task-58 added the
`devices` scenario (plus the filter-only `devices-ended` render) and the Devices & keys
row to the Settings renders; task-60 re-rendered the 24-scenario set and copied the round-18
renders to `mobile/out/design-r18/swift/`, leaving `mobile/reference/native-baselines.json`
for the lead to re-record after both rounds — see the Devices and Round 18 evidence below).
Earlier rounds:

- **Full live set (round 5, before the thread scenarios existed)** against a fresh lab
  server at `http://127.0.0.1:4680`: 9 scenarios × light/dark = **18 PNGs**, `ok: true`,
  min ink 2,399. The current binary renders 24 scenarios = 48 PNGs (plus the filter-only
  `task` detail, `edit-saved` / `edit-conflict` and `devices-ended`); the lead regenerated
  the live-host set after task-44 (`trust`), task-47 (`page-*`, History (1)), task-51
  (`tasks-*` new; `today-*` with the `All tasks` row), task-54 (`edit-*` new; Page family
  `Edit page`) and re-records `devices-*` + `settings-*` after task-58. Shows the live Today (footnote,
  1-day strip, “How we work here”), live Review (body + Version/Waiting since properties),
  live Page (“Chioggia”, “Waiting for approval”, no duplicate summary), live Settings
  (“Live workspace”, Connected, Activity scope note, Reload from server, Sign out), the
  refusal sheet empty/disabled vs filled/enabled (multiline reason editor, persistent
  label), and the signed-out screen (“This key isn’t accepted.”, **Quit app**).
- **Bad key → signed-out** (`LiveApp(...)` throws `FkError.Live(kind: signedOut, code:
  no_key)` → synthesized connection state): 2 PNGs (`bad-key-signedout-*`), ink 10,843 /
  10,849. The blocking signed-out screen, no workspace data, neutral wording.
- **Dead address → first-load error** (`LiveApp(...)` throws `FkError.Live(kind: offline,
  retryable: true)` → synthesized connection state; `--live http://127.0.0.1:9`): 2 PNGs
  (`first-load-error-*`), ink 13,516 / 13,599. Shows “The server didn’t answer”, the
  server’s verbatim Connection-refused `detail`, `Live · Offline`, **Retry**; the address
  is not repeated because the message already names it.
- **Real refresh failure after load** (own disposable server on 4631 killed with
  `--kill-server-pid` after the first load; `LiveApp.refresh()` returns `connection`
  offline with the data kept): 2 PNGs (`error-banner-*`), ink 24,812 / 24,803. Shows the
  yellow banner and Retry with the loaded Today content still visible.
- **Thread evidence** (task-29; against a separate clean lab on `http://127.0.0.1:4712`
  seeded with one open + one resolved thread): 3 scenarios × light/dark = **6 PNGs** in
  `mobile/out/mvp-live-threads/` — `page-threads-{light,dark}.png` (open thread with
  Reply/Resolve, resolved thread with the Resolved chip + Open again, and Add a comment),
  `comment-dialog-{light,dark}.png` and `reply-dialog-{light,dark}.png` (filled editors,
  context, helper, enabled primary), `ok: true`, min ink 8,767. The same directory holds
  `live-thread-smoke.json` and `live-thread-snapshots.json` (8 files total). The existing
  `mobile/out/mvp-live-shots/` set and `mobile/reference/native-baselines.json` were NOT
  edited in task-29; the live Page there gains the Add-a-comment affordance and the lead
  regenerates/re-records that live-host baseline.
- **Search evidence** (task-32; against the fresh `http://127.0.0.1:4713` lab before any
  mutation): 6 scenarios × light/dark = **12 PNGs** in `mobile/out/mvp-live-search/` —
  `today-{light,dark}.png` (the live-only magnifier in the Today topbar),
  `search-empty-*`, `search-results-*` (`chioggia`; the line equals the title and is
  hidden), `search-price-*` (the matching price line shown in soft), `search-none-*`
  (`zzzz` copy) and `search-page-*` (the page reached from the first result), `ok: true`,
  min ink 4,249. The same directory holds `live-search-smoke.json` and
  `live-search-snapshots.json` (14 files total). `mobile/out/mvp-live-shots/` and
  `mobile/reference/native-baselines.json` were NOT edited in task-32; the lead
  regenerates/re-records them for the five new Search scenarios (`search-empty`,
  `search-results`, `search-price`, `search-none`, `search-page`).
- **Journal evidence** (task-35; fresh lab on `http://127.0.0.1:4726`, seeded identically
  to 4724, before mutations): `journal-{light,dark}.png` in `mobile/out/mvp-live-journal/`
  (3 rows under `Today`), `page-{light,dark}.png` (the Chioggia page the smoke reaches
  from the `writer wrote Chioggia` row; rendered via the `page` scenario so no extra
  baseline entry is needed), `today-{light,dark}.png` (the live-only Journal + Search
  icons in the Today topbar), and `journal-after-approve-{light,dark}.png` (4 rows with
  `You approved How we work here` on top, rendered after the smoke approved the seeded
  item). Also `live-journal-smoke.json` (4724, 13/13), `live-journal-snapshots.json`
  (fresh render: today, page, journal; min ink 2,853) and
  `live-journal-after-approve-snapshots.json` (the after-approve journal; min ink 3,770)
  — 11 files total. `mobile/out/mvp-live-shots/` and
  `mobile/reference/native-baselines.json` were NOT edited in task-35; the lead
  re-records the baseline for the new `journal` scenario.
- **Graph evidence** (task-38; fresh lab on `http://127.0.0.1:4736`, seeded identically
  to 4734): `graph-{light,dark}.png` in `mobile/out/mvp-live-graph/` (Things (5) with
  kind/place/value/standing meta and Connections (3)),
  `graph-after-approve-{light,dark}.png` (handbook `Approved`, Connections (4) with `How
  we work here was approved by Ana`), `today-{light,dark}.png` (the live-only Graph +
  Journal + Search icons), `page-{light,dark}.png` (the Chioggia page — a page thing in
  the Graph; the smoke opens the first page thing `handbook/how-we-work` and returns to
  the same Graph, shown in the JSON), plus `live-graph-smoke.json` (clean run, 15/15),
  `live-graph-snapshots.json` (fresh render: today, page, graph; 6 PNG, min ink 4,229) and
  `live-graph-after-approve-snapshots.json` (2 PNG, min ink 6,493) — 11 files total.
  `mobile/out/mvp-live-shots/` and `mobile/reference/native-baselines.json` were NOT
  edited in task-38; the lead re-records the baseline for the new `graph` scenario.
- **Members evidence** (task-41; fresh lab on `http://127.0.0.1:4744`, before any
  mutation): `members-{light,dark}.png` in `mobile/out/mvp-live-members/` (Ana with the
  `you` tag / `Person · looks after it`, writer / `Agent · writes · Here, nothing to do`)
  and `today-{light,dark}.png` (the four live-only icons: Graph, Journal, Search,
  Members), plus `live-members-smoke.json` (read-only, 10/10) and
  `live-members-snapshots.json` (4 PNG; min ink 2,132) — 6 files total.
  `mobile/out/mvp-live-shots/` and `mobile/reference/native-baselines.json` were NOT
  edited in task-41; the lead re-records the baseline for the new `members` scenario.
- **Trust evidence** (task-44; fresh lab on `http://127.0.0.1:4754`, before any
  mutation): `trust-{light,dark}.png` in `mobile/out/mvp-live-trust/` (subtitle; Who may
  say yes → Ana; Policies (0) → No policy holds now.; Waiting for a yes (0) → Nothing
  waits for a yes.; Rules (36) with the first group `The rules we work by` + its says and
  the first rows), `today-{light,dark}.png` (the five live-only icons: Graph, Journal,
  Search, Members, Trust), plus `live-trust-smoke.json` (read-only, 10/10, all 36 rules
  and 5 groups) and `live-trust-snapshots.json` (4 PNG; min ink 9,455) — 6 files total.
  The 390×844 render shows the top of the list and the first rules group; the other four
  groups (agents/rights/decided/waits) are below the fold and are in the scripted JSON.
  `mobile/out/mvp-live-shots/` and `mobile/reference/native-baselines.json` were NOT
  edited in task-44; the lead re-records the baseline for the new `trust` scenario.
- **History evidence** (task-47; fresh lab on `http://127.0.0.1:4796`):
  `page-history-1-{light,dark}.png` (the fresh page with `History (1)` — `Version 1` by
  writer + the green `Current` chip) and `page-history-2-{light,dark}.png` (after the
  person edit — `History (2)`: `Version 2` by Ana + `Current`, hairline, `Version 1` by
  writer; body shows the new sentence), rendered via the existing `page` scenario
  (`--live-snapshot … --only page`) into `mobile/out/mvp-live-history/`. The same
  directory holds `live-history-smoke.json` (the 7/7 run on 4796),
  `live-history-snapshots-fresh.json` (2 PNG; min ink 5,696),
  `live-history-snapshots-seeded.json` (2 PNG; min ink 6,258) and
  `server-truth-page-versions.json` (raw `/v1/page/versions`: 2 versions, `complete:
  true`) — 8 files total. `mobile/out/mvp-live-shots/` and
  `mobile/reference/native-baselines.json` were NOT edited in task-47; no new scenario
  was added, but the existing `page` renders now include History (1) on a fresh lab, so
  the lead re-records `page-light.png` / `page-dark.png`.
- **Tasks evidence** (task-51; seeded lab on `http://127.0.0.1:4784` after
  `run.sh live-tasks-smoke`, fresh lab on `http://127.0.0.1:4785`):
  `tasks-{light,dark}.png` (the seeded board: 3 tasks, groups You → `Check the price of
  Chioggia`; writer → `Compare the two offers` with `asked by You · on Chioggia`; Nobody
  yet → `Tidy the notes`; all `To do` chips, chevrons, heading `Tasks` / `All tasks of all
  pages` / `3 tasks`), `task-{light,dark}.png` (the compare-offers detail: `To do`, the
  title, `For writer · asked by You, just now`, `On Chioggia`, the goal, `What happened
  (1)` → `started it` / `by You · just now`), `tasks-empty-{light,dark}.png` and
  `today-{light,dark}.png` (fresh lab: the empty Tasks screen with `No tasks` /
  `Nobody asked for anything yet.`, and Today’s `All tasks` row with a soft chevron under
  “Your day”), all in `mobile/out/mvp-live-tasks/` — 8 PNGs. The same directory holds
  `live-tasks-smoke.json` (the 11/11 run on 4785), `live-tasks-smoke-wrapper.json` (the
  wrapper’s 11/11 on 4787), `live-tasks-snapshots-seeded.json` (`--only tasks,task` on
  4784; 4 PNG; min ink 4,112), `live-tasks-snapshots-fresh-full.json` (the full fresh run
  on 4785: 44 PNGs, min ink 1,107, `ok: true`), `server-truth-tasks.json`,
  `server-truth-task.json` and `drift-vs-recorded-baseline.txt` — 15 files total.
  `mobile/out/mvp-live-shots/` and `mobile/reference/native-baselines.json` were NOT
  edited in task-51; the lead re-records `tasks-light` / `tasks-dark` (new) and
  `today-light` / `today-dark` (changed).
- **Edit evidence** (task-54; fresh lab on `http://127.0.0.1:4832` for the default
  render, fresh lab on `http://127.0.0.1:4835` for the seeded renders):
  `edit-{light,dark}.png` (the fresh editor: `Based on version 1`, Title `Chioggia`,
  `Body (Markdown)` with the raw `# Chioggia` Markdown, the Markdown helper and the pinned
  `Save page`; ink 3,252 / 3,300), `edit-saved-{light,dark}.png` (the Page after the save:
  title `Chioggia greens`, `Edit page` button, body `Markdown body from the phone.`,
  Comments, `History (2)` with Version 2 Current by Ana and Version 1 by writer, the
  `Saved “Chioggia greens”` toast; ink 6,181 / 6,252) and `edit-conflict-{light,dark}.png`
  (the editor after the stale save: `Based on version 2`, the losing draft `Phone draft
  that loses.` still in the fields — the draft is kept — the conflict warn toast above the
  Save bar, no connection banner; ink 9,840 / 9,930), all in `mobile/out/mvp-live-edit/` —
  6 PNGs. The same directory holds `live-edit-smoke.json` (the 14/14 direct run on 4833),
  `live-edit-smoke-wrapper.json` (the wrapper’s 14/14 on 4834),
  `live-edit-snapshots-fresh-full.json` (the full fresh run on 4832: 46 PNGs, min ink
  1,107, `ok: true`), `live-edit-snapshots-seeded.json` (`--only edit-saved,edit-conflict`
  on 4835: 4 PNGs, min ink 6,181), `server-truth-page.json`,
  `server-truth-page-versions.json` and `drift-vs-recorded-baseline.txt` — 13 files
  total. `mobile/out/mvp-live-shots/` and `mobile/reference/native-baselines.json` were
  NOT edited in task-54; the lead re-records `edit-light` / `edit-dark` (new) and the Page
  family (`page-*`, `page-threads-*`, `comment-dialog-*`, `reply-dialog-*`,
  `search-page-*`).
- **Devices evidence** (task-58; fresh lab on `http://127.0.0.1:4863`):
  `devices-{light,dark}.png` (the fresh Devices screen: `This device` — Ana, `This device`
  chip, manage, `Key e11cc2fd`, `made just now`; the forget/sign-out note; `Sign out on
  this device`; `Other keys (1)` — writer, work, `Key 55bd7fad`, `made just now`, End
  button; ink 5,052 / 5,062), `devices-ended-{light,dark}.png` (after ending the writer
  key: writer with the grey `Ended` chip, `made just now · ended just now`, no button;
  ink 5,634 / 5,633), all in `mobile/out/mvp-live-devices/` — 4 PNGs. The same directory
  holds `live-devices-smoke.json` (the 10/11 + keychain-blocked direct run on 4861),
  `live-devices-smoke-wrapper.json` (the same on 4862), `snapshot-fresh-full.json` (the
  full fresh run on 4863: 48 PNGs, min ink 1,107, `ok: true`), `snapshot-devices-ended.json`
  (`--only devices-ended` on 4863: 2 PNGs, min ink 5,633), `server-truth-keys-initial.json`,
  `server-truth-keys-ended.json`, `server-truth-keys-direct-smoke.json`,
  `remember-saved-signin.json`, `keychain-findings.txt` and
  `drift-vs-recorded-baseline.txt` — 14 files total. `mobile/out/mvp-live-shots/` and
  `mobile/reference/native-baselines.json` were NOT edited in task-58; the lead re-records
  `devices-light` / `devices-dark` (new) and `settings-light` / `settings-dark` (changed).
- **Round 18 design evidence** (task-60; fresh lab on `http://127.0.0.1:4880`):
  `mobile/out/design-r18/swift/` — 32 PNGs (28 design renders + `live-devices-ended-*` + `fixture-inbox-empty-*`):
  `live-{today,inbox,review,page,page-threads,settings,devices,capture}-{light,dark}.png`
  from `mobile/out/mvp-live-shots/` (fresh 4880: 24 scenarios = 48 PNGs, `ok: true`, min
  ink 1,094) and
  `fixture-{today,inbox,review,page,settings,capture}-{light,dark}.png` from
  `mobile/out/mvp-shots/` (26 PNGs, min ink 2,531). `checks/` holds the live snapshot
  JSON, fixture snapshot JSON, the ten live smoke JSONs, fixture smoke / gui-smoke JSONs,
  `smoke-sh.log`, `spec-gates.log` and `check-snapshots.log` — 18 files (incl.
  `devices-ended-snapshot.json`). `NOTES.md`
  describes the pass, the strings/labels kept and the not-covered list. After the lead’s
  follow-up parity fixes (top-bar title margin 18, trailing section count chip, `key`
  glyph for Other keys) and the design-review M1/M2 fixes (`.scrollIndicators(.never)`
  removes the 17 pt legacy-scroller gutter so every card ends at 372 pt; waiting rows give
  the title the full width and put the Waits chip + chevron in the summary band; final
  **33,831,088-byte** binary, 19:31) all 32 PNGs (incl. `live-devices-ended-*` and
  `fixture-inbox-empty-*`) and the live/fixture snapshot + smoke JSONs here were refreshed
  from the final run.
  `mobile/reference/native-baselines.json` was NOT edited; `mobile/out/mvp-live-shots/`
  and `mobile/out/mvp-shots/` were re-rendered as the lead asked. The lead re-records the
  live-host and fixture baselines (check-snapshots: 31 problems — 14 fixture + 17
  live-host entries drifted; report-only until then).

Scripted GUI checks in the real window (`--gui-action`, live binary; JSONs kept at
`mobile/out/mvp-live-shots/gui-action-*.json`), run against the fresh 4680 server for
round 5 and re-run against the 4702 lab after the thread change (both 4/4 and 5/5; no new
`--gui-action` was added for threads — composer discipline is covered by
`--live-thread-smoke`):

- `--gui-action signout-confirm` exit 0 — `signOutConfirmSheetPresent: true`,
  `signOutConfirmReopens: true`, `escapeCancelsSignOutConfirmWithoutChange: true`
  (Escape left the session ready on Settings, no alert),
  `confirmClearsWorkspaceAndBlocks: true` (`connectionStatus: signedOut`).
- `--gui-action refuse-modal` exit 0 — `sheetOpenOnReview: true`,
  `reasonEditorFocused: true` (window first responder is the AppKit editor),
  `cmd1BlockedWhileSheetOpen: true` (synthetic Cmd+1 through NSApp did not switch tabs or
  close the sheet), `tabStaysInReasonEditor: true`,
  `escapeClosesSheetWithoutBackOrDispatch: true` (screen stayed `item`, waiting still 1).

Live GUI check (4680, read-only) — `--gui-smoke 2` exit 0:

```json
{"address":"http://127.0.0.1:4680","connectionStatus":"ready","contentHeight":844,"contentWidth":390,"lastSync":"07:12","live":true,"mode":"gui-smoke","ok":true,"screen":"today","tab":"today","title":"Factkeep — live","user":"Ana","waiting":1,"windowVisible":true,"workspace":"larkmoor"}
```

The fresh `http://127.0.0.1:4680` server was used for snapshots, error surfaces and GUI
actions; `live-smoke` consumed its waiting item and it was reseeded to waiting 1 (handbook
v2) for review. The seeded `http://127.0.0.1:4620` server was left untouched this round.

Round 6 (task-29) re-verified the same live checks on the final binary against the
disposable `http://127.0.0.1:4702` lab: `run.sh live-smoke` 11/11, `--gui-action
signout-confirm` 4/4, `--gui-action refuse-modal` 5/5, live `--gui-smoke` exit 0; the
waiting item consumed by `live-smoke` was reseeded to waiting 1. The thread evidence run
used a separate clean lab on `http://127.0.0.1:4712` seeded with one open + one resolved
thread (one comment each by people/ana) so the open thread, resolved thread and Add a
comment fit in one 390×844 frame.

Round 7 (task-32) ran the same live checks on the final binary against the disposable
`http://127.0.0.1:4713` lab: `run.sh live-smoke` 11/11, `--gui-action signout-confirm`
4/4, `--gui-action refuse-modal` 5/5, `--live-thread-smoke` 17/17, `--live-search-smoke`
13/13, full live-snapshot 17 scenarios = 34 PNGs (`ok: true`, min ink 2,418), live
`--gui-smoke 2` exit 0 (`connectionStatus` ready, Ana, larkmoor, waiting 1, 390×844). The
waiting item consumed by `live-smoke` was reseeded to waiting 1; the search evidence was
rendered before the thread/smoke mutations. A separate live `--gui-smoke` after the
reseed confirmed the lab is ready with waiting 1. No new `--gui-action` was added for
Search (the search route has no sheet; `--live-search-smoke` scripts its behavior).

Round 8 (task-35) ran the same live checks on the final binary against the disposable
`http://127.0.0.1:4724` lab: `run.sh live-smoke` 11/11, `--live-search-smoke` 13/13,
`--live-thread-smoke` 17/17, `--live-journal-smoke` 13/13 (on the fresh lab; the wrapper
`run.sh live-journal-smoke` also 13/13 on a fresh 4726), full live-snapshot 18 scenarios
= 36 PNGs (`ok: true`, min ink 2,399), live `--gui-smoke 2` exit 0 (waiting 1),
`--gui-action signout-confirm` 4/4 and `refuse-modal` 5/5. One `refuse-modal` run failed
`reasonEditorFocused` (and the dependent `tabStaysInReasonEditor`) on first window
activation while its modal checks passed; three immediate reruns passed 5/5 — see the
focus-timing debt below. 4724 was reseeded to waiting 1 (handbook v3) and left for
review.

Round 9 (task-38) ran the live checks on the final binary against the disposable
`http://127.0.0.1:4734` lab and fresh throwaway labs: `--live-graph-smoke` 15/15 (clean
run on a fresh 4736; the first run on 4734 exposed and fixed a missing full stop in the
status text; `run.sh live-graph-smoke` 15/15 on a fresh 4740), `--live-journal-smoke`
13/13 on a fresh 4738, `--live-search-smoke` 13/13, `--live-thread-smoke` 17/17, `run.sh
live-smoke` 11/11, `--gui-action signout-confirm` 4/4 and `refuse-modal` 5/5 (no flake
this round), live `--gui-smoke 2` exit 0 (ready, Ana, larkmoor, waiting 1, 390×844), full
live-snapshot 19 scenarios = **38 PNGs** (`ok: true`, min ink 2,399; the round-8 names plus
`graph`). 4734 was reseeded to waiting 1 (handbook v3) and left for review; the extra
labs (4736, 4738, 4740) were stopped and removed; 4730 untouched.

Round 10 (task-41) ran the live checks on the final binary against the disposable
`http://127.0.0.1:4744` lab (plus a fresh 4746 for the journal smoke, stopped after):
`--live-members-smoke` 10/10 (direct binary and `run.sh live-members-smoke`, read-only on
the fresh lab), `--live-graph-smoke` 15/15 on fresh 4744, `--live-journal-smoke` 13/13 on
fresh 4746, `--live-search-smoke` 13/13, `--live-thread-smoke` 17/17, `run.sh live-smoke`
11/11, `--gui-action signout-confirm` 4/4 and `refuse-modal` 5/5 (no flake), live
`--gui-smoke 2` exit 0 (ready, Ana, larkmoor, waiting 1, 390×844), full live-snapshot 20
scenarios = **40 PNGs** (`ok: true`, min ink 2,132; the round-9 names plus `members`).
4744 was reseeded to waiting 1 (handbook v3) and left for review; 4746 stopped and
removed; 4740 untouched.

Round 11 (task-44) ran the live checks on the final binary against the disposable
`http://127.0.0.1:4754` lab (plus a fresh 4756 for the journal smoke, stopped after):
`--live-trust-smoke` 10/10 (direct binary and `run.sh live-trust-smoke`, read-only on the
fresh lab), `--live-graph-smoke` 15/15 on fresh 4754, `--live-members-smoke` 10/10,
`--live-journal-smoke` 13/13 on fresh 4756, `--live-search-smoke` 13/13,
`--live-thread-smoke` 17/17, `run.sh live-smoke` 11/11, `--gui-action signout-confirm`
4/4 and `refuse-modal` 5/5 (no flake), live `--gui-smoke 2` exit 0 (ready, Ana, larkmoor,
waiting 1, 390×844), full live-snapshot 21 scenarios = **42 PNGs** (`ok: true`, min ink
2,132; the round-10 names plus `trust`). 4754 was reseeded to waiting 1 (handbook v3) and
left for review; 4756 stopped and removed; 4750 untouched.

Round 12 (task-47) ran the live checks on the final 30,805,776-byte binary (10:25):
`--live-history-smoke` **7/7** on fresh verified `http://127.0.0.1:4796` (direct binary;
`run.sh live-history-smoke` also **7/7** on a separate fresh verified 4798, rebuilding the
same size at 10:29), `--live-trust-smoke` 10/10, `--live-members-smoke` 10/10,
`--live-graph-smoke` 15/15 on fresh verified 4798, `--live-journal-smoke` 13/13 on fresh
4768, `--live-search-smoke` 13/13 on 4798 after the history edit, `--live-thread-smoke`
17/17 on fresh verified 4797 (on the post-edit 4798 its page lookup failed `pageAvailable`
because the person edit had emptied the news/pages cache — the smoke expects a fresh
lab), `--live-smoke` 11/11, `--gui-action signout-confirm` 4/4 and `refuse-modal`
5/5, live `--gui-smoke 2` exit 0 (ready, Ana, larkmoor, waiting 1, 390×844), full
live-snapshot 21 scenarios = **42 PNGs** (`ok: true`, min ink 2,132; same names — `page`
now carries History (1) on a fresh lab). A first history run on the fresh 4764 lab was
also 7/7 at 10:21 (before the `fixture-only-clean` env-name fix made the final binary;
evidence was regenerated on 4796). 4764 was reseeded to waiting 1 (handbook v2) and left
for review (chioggia at version 2 by Ana, screen today, state ready); the extra labs were
stopped and removed; 4760 untouched. QA-lab incident to note: port 4766 was taken by
another run between a free-port check and the lab start; the fresh-lab seeding hit that
listener and the first trust/members/graph runs reported `signedOut`. While cleaning up I
stopped the 4766 listener PID 79215 believing it was my lab — it may have been another
run’s. 4766 was re-occupied by another lab afterwards and was left untouched; the smokes
were rerun on a verified own fresh lab (4798). Lesson: confirm the listener is yours
(`server.log` listening + CLI `ready 1` with your key file) before seeding or stopping
anything.

**Lead round-12 rebuild (after the core freshness fix, task-49).** The Android walk of the
new History section found that reopening a page from Search/Journal/Graph served the
remembered old version; the live core was fixed (74/74 tests, red-proven) and all
artifacts were rebuilt by the lead:
- UniFFI staticlib `mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a` —
  **137,428,400 bytes**, 10:37:25 (from task-49 sources; generated Swift unchanged, no
  binding change). `mobile/mvp/run.sh` now rebuilds the staticlib when
  `mobile/core/src`, `mobile/live/src` or `mobile/uniffi/src` are newer than it (it
  previously only built when absent, so a host could link an old core).
- Host binary `mobile/core/target/mvp/factkeep-mvp` — **30,804,480 bytes** (10:37:43,
  relinked again 10:40:21 with the same size), newer than the staticlib and all 22 Swift
  files.
- Fresh 4770 lab: `mobile/swift/Mvp/run.sh live-snapshot mobile/out/mvp-live-shots
  http://127.0.0.1:4770 /tmp/…/person.key` → 42 PNGs / 21 scenarios, `ok: true`;
  pre-record gate against the old 91-entry baseline reported **0 drift** (max Hamming
  5: `page-*`, `page-threads-*`, `comment-dialog-*`, `reply-dialog-*`,
  `search-page-*` moved 4–5 for the new History (1) block; `settings-*` 1 bit);
  baseline re-recorded after review → still **91 entries** (48 live-host unchanged),
  gate PASS, fresh min/max/mean 0/0/0.00.
- Smokes re-run on fresh labs with the final binary: `live-history-smoke` **7/7**
  (4772), `live-graph-smoke` 15/15 (4773), `live-journal-smoke` 13/13 (4774),
  `live-search-smoke` 13/13, `live-thread-smoke` 17/17, `live-members-smoke` 10/10,
  `live-trust-smoke` 10/10 and `live-smoke` 11/11 (4770). Evidence:
  `mobile/out/mvp-live-history/` plus the updated `mobile/reference/native-baselines.json`.

Round 13 (task-51) ran the live checks on the final **32,100,112-byte** binary (11:05;
relinked at the same size 11:06 by the wrapper):
`--live-tasks-smoke` **11/11** on fresh verified `http://127.0.0.1:4785` (direct binary)
and **11/11** via `run.sh live-tasks-smoke` on a separate fresh verified 4787 (after the
graph smoke; still an empty board), `--live-trust-smoke` 10/10, `--live-members-smoke`
10/10, `--live-search-smoke` 13/13 and `--live-thread-smoke` 17/17 on the seeded 4784,
`--live-graph-smoke` 15/15 on fresh 4787, `--live-journal-smoke` 13/13 on fresh 4788,
`--live-smoke` 11/11 on 4785, `--gui-action signout-confirm` 4/4 and `refuse-modal` 5/5
(no flake), live `--gui-smoke 2` exit 0 (ready, Ana, larkmoor, waiting 1, 390×844 on
4784), full live-snapshot on fresh 4785: 22 scenarios = **44 PNGs** (`ok: true`, min ink
1,107; the round-12 names plus `tasks`). Pre-record drift of the fresh default set against
the recorded 91-entry baseline (48 live-host entries): **`today-light` = 9** (ink 10,097
vs recorded 10,002), **`today-dark` = 8** (ink 10,110 vs 10,002) — the new `All tasks`
row; **`tasks-light` / `tasks-dark`** are new (ink 1,121 / 1,107); the page family and
`comment-dialog-light` showed 1–2 bits only because the 4785 lab had aged from “just now”
to “1 min ago” in the relative labels (a fresh 11:04 run had page at 5,696/5,778,
identical to the recorded baseline), and `settings-*` 1 bit for the clock in Last sync;
29 entries were identical. Baseline not re-recorded: the lead re-records `tasks-*` (new,
+2 entries → live-host 50, gate 93) and `today-*` (changed). All labs were mine and
verified (`server.log` listening + CLI `ready` with the key file) and were
stopped/removed afterwards (4782–4785, 4787, 4788); **4780** was only read (`/v1/tasks`
and the CLI `state`); 4781/4786 untouched.

Round 14 (task-54) ran the live checks on the final **32,415,968-byte** binary (11:33):
`--live-edit-smoke` **14/14** on fresh verified `http://127.0.0.1:4833` (direct binary;
after the trust/members/search/thread smokes on the same still-fresh page) and **14/14**
via `run.sh live-edit-smoke` on a separate fresh verified 4834, `--live-trust-smoke`
10/10, `--live-members-smoke` 10/10, `--live-search-smoke` 13/13 and
`--live-thread-smoke` 17/17 on 4833, `--live-graph-smoke` 15/15 and `--live-tasks-smoke`
11/11 on fresh 4837 (after the graph smoke, still an empty board), `--live-journal-smoke`
13/13 on fresh 4838, `--live-smoke` 11/11 on 4834 (after the edit smoke; waiting item
still there), full live-snapshot on fresh 4832: 23 scenarios = **46 PNGs** (`ok: true`,
min ink 1,107; the round-13 names plus `edit`), seeded `--only edit-saved,edit-conflict`
on 4835: 4 PNGs, min ink 6,181. Pre-record drift of the fresh default set against the
recorded 93-entry baseline (live-host 50): **`edit-light` / `edit-dark` new** (ink 3,252 /
3,300); the Page family moved for the new `Edit page` button — `page-light` **4** /
`page-dark` **10** (ink 5,965 / 6,054 vs recorded 5,696 / 5,778), `page-threads-*` 4/10,
`reply-dialog-*` 4/10, `search-page-*` 4/10, `comment-dialog-light` **5** /
`comment-dialog-dark` **10** (the dialog over the same page); 34 entries identical
(including `today-*`, `tasks-*`, `settings-*`). So live-host 50 → 52 and baseline 93 →
95; baseline not re-recorded (the lead re-records `edit-*` and the Page family). All labs
were mine and verified (`server.log` listening + CLI `ready` with the key file) and were
stopped/removed afterwards (4831–4835, 4837, 4838); 4836 (not mine) was left untouched;
4780 was free; 4760–4812 / 4790–4794 were not used.

Round 17 (task-58, release 1.0 M1-A) ran the live checks on the final **32,979,296-byte**
binary (12:43): `--live-devices-smoke` exit 0, **10/11 green + `keychainRoundTrip`
environment-blocked** on fresh verified `http://127.0.0.1:4861` (direct binary) and the
same via `run.sh live-devices-smoke` on fresh verified 4862; `--live-trust-smoke` 10/10
(fresh 4863 and 4867), `--live-members-smoke` 10/10 (fresh 4867), `--live-search-smoke`
13/13 and `--live-thread-smoke` 17/17 (4863, after the writer key was ended),
`--live-smoke` 11/11 (4863), `--live-graph-smoke` 15/15, `--live-edit-smoke` 14/14 and
`--live-tasks-smoke` 11/11 on fresh 4866 (tasks failed on that graph+edit lab at first —
the edit smoke had renamed Chioggia to “Chioggia greens”, so the `pageTitle` assertions
failed there; fresh 4868 gave 11/11), `--live-journal-smoke` 13/13 on fresh 4865; full
live-snapshot on fresh 4863: 24 scenarios = **48 PNGs** (`ok: true`, min ink 1,107; the
round-14 names plus `devices`), seeded `--only devices-ended` on 4863: 2 PNGs, min ink
5,633. Pre-record drift of the fresh default set vs the recorded 95-entry baseline
(live-host 52): **`devices-light` / `devices-dark` new** (ink 5,052 / 5,062);
`settings-light` = 1 / `settings-dark` = 3 (ink 7,407 / 7,471 vs recorded 7,382 / 7,438 —
the new Devices & keys row and Sign out subline); `today-light` = 2 / `today-dark` = 3 —
NOT from this change: the clock greeting read “Good afternoon” (12:43) where the
baseline recorded “Good morning” (11:41); 42 entries identical. So live-host 52 → 54 and
baseline 95 → 97; baseline not re-recorded (the lead re-records `devices-*` and
`settings-*`; `today-*` is only the greeting). Keychain: macOS denied writes in this
session — `SecItemAdd` → OSStatus **100001 `UNIX[Operation not permitted]`** (and
`security add-generic-password` failed the same way). `--remember` process 1 (4862)
exited 0 with the non-fatal Keychain-save stderr; the no-key-file process 2 exited 1
with `No saved sign-in for http://127.0.0.1:4862…`. The devices smoke recorded 10/11 +
`keychainRoundTrip` blocked (`blockedChecks`, top-level `keychain`), exit 0.
`fixture-only-clean` currently fails only on another session’s in-flight Android test
(`mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/state/SignInCryptoTest.kt`
contains `http://127.0.0.1:4864`); the host sources scan clean (27 Swift files, 0 key
patterns). Labs: my verified 4861, 4862, 4863, 4865, 4866, 4867, 4868 were stopped and
removed. **4864 was already the Android session’s lab** (`/tmp/fk-r17-android-live`); my
`serve.sh` on it failed to bind and its seed requests were rejected, the three smokes
against it reported `liveConnectionReady` false, and I did not kill or modify it — the
regressions were re-run on fresh 4866. (The smoke must verify a port is free before
starting; 4864 was not re-checked.)

Round 18 (task-60, release 1.0 UI quality pass — “composed calm”) ran on the
**33,816,896-byte** binary (19:10–19:12; the follow-ups rebuilt 33,820,928 bytes at 19:19
and **33,831,088** bytes at 19:31), on fresh verified labs 4880 and 4884–4889 (none
in 4790–4794 / 4890+): full live-snapshot on fresh 4880: 24 scenarios = **48 PNGs**
(`ok: true`, min ink 1,094); `--live-smoke` 11/11 (4884), `--live-search-smoke` 13/13
(4885), `--live-thread-smoke` 17/17 (4886), `--live-members-smoke` 10/10 and
`--live-trust-smoke` 10/10 (4887), `--live-devices-smoke` exit 0, **10/11 green +
`keychainRoundTrip` environment-blocked** (4888; `SecItemAdd` OSStatus 100001 still
blocked in this session), `--live-graph-smoke` 15/15, `--live-tasks-smoke` 11/11 and
`--live-edit-smoke` 14/14 (4889), `--live-journal-smoke` 13/13 (4880). (4882 was already
the Android session’s lab; it was not started or touched.) Fixture `--snapshot`:
**26 PNGs**, min ink 2,531. Fixture: `--smoke` 12/12,
`--gui-smoke` exit 0 (390×844), `mobile/mvp/smoke.sh` **20 PASS / 0 FAIL / 4 NOT RUN / 1
PENDING** (the round-17 `fixture-only-clean` Android hit is gone on the current tree);
`host-a11y-static` 45 labels / 14 header traits / 14 hidden icons / 16 hints (the static
header-site count dropped by one only because Trust’s heading now uses `FKSectionHeader`;
the trait itself is shared). `node mobile/harness/spec-gates.mjs`: **PASS** (7 specs, 37
states, 238/238 anchors, 244/244 evidence files); no spec was edited. Snapshot gate
(`check-snapshots.mjs`, no `--record`): **FAIL, 31 problems — expected** on the final
build, baseline not re-recorded: 14 fixture + 17 live-host entries drifted
(today, inbox, review, page, capture, settings, devices, edit, graph, trust, …);
the lead re-records both baselines after review. My verified labs 4880 and 4884–4889
were stopped/removed (4882 not mine).
Evidence: `mobile/out/design-r18/swift/` — 32 PNGs, `NOTES.md` and `checks/` (18 files;
live/fixture snapshot JSONs, ten live smoke JSONs, fixture smoke / gui-smoke JSONs,
`smoke-sh.log`, `spec-gates.log`, `check-snapshots.log`).

Round 18 follow-up (task-60; final **33,831,088-byte** binary, 19:31, after the lead’s
parity fixes and the design-review M1/M2 fixes): root top-bar titles now start at the 18 pt
content margin (bar pads 18; a pushed 44 pt Back slot is compensated −6 pt so Back stays at
12 and the pushed title keeps its x); section count chips sit in the trailing slot (Spacer
before the chip in `FKSectionHeader`; Today’s `Waiting for you`; Tasks passes no count,
matching Android); `Icons.swift` gains a `key` glyph for Other keys cards (lock kept for
This device and the helper note); **M1** — the 17 pt right inset on scrollable screens was
the macOS legacy-scroller gutter reserved by `.scrollIndicators(.hidden)`; switching every
ScrollView to `.scrollIndicators(.never)` (plus the overlay-scroller helper, now with
`tile()` and early/late passes) puts every card at 18..372 pt (measured 36..743 px on
live/fixture Today and Settings, fixture/live Page, Inbox, Devices, inbox-empty and
devices-ended; previously Today/Settings/Page were 36..709 px); **M2** — `FKWaitingRow` now
gives the title the full row width and puts the Waits chip + 14 pt chevron in the summary
band, with the kind chip + meta on the full column (so `Say what is sown in March` and
`by reporter · 41 min ago` stay on one line in Today/Inbox, as on Android; the chip stays
in the row and the a11y label is unchanged). Re-verified on fresh labs 4880/4881/4884/4885
(mine, stopped and removed; 4882 was free at 19:31): `--smoke` 12/12; `--gui-smoke` exit 0
(390×844); fixture `--snapshot` 26 PNGs, min ink 2,531; fresh 4880 `--live-snapshot` 24
scenarios = 48 PNGs, `ok: true`, min ink 1,094; fresh 4881 `--live-smoke` **11/11**; fresh
4884 `--live-devices-smoke` exit 0, **10/11 + `keychainRoundTrip` environment-blocked**;
fresh 4885 `--only devices-ended` → 2 PNGs (ink 8,920 / 8,788); `mobile/mvp/smoke.sh` **20
PASS / 0 FAIL / 4 NOT RUN / 1 PENDING**; `spec-gates` **PASS** 238/238, 244/244 evidence;
`check-snapshots` **FAIL, 31 problems — expected** (14 fixture + 17 live-host; `settings-*`
now joins the live-host drift from the card width; baseline not re-recorded). Evidence
refreshed: **32 PNGs** (the 28 design renders + `live-devices-ended-{light,dark}.png` +
`fixture-inbox-empty-{light,dark}.png`) and `checks/` **18 files** (adds
`devices-ended-snapshot.json`); the other eight live smoke JSONs remain from the
19:10–19:12 pass (visual-only follow-ups; those paths were not re-run).

Round 19 (task-63, release-1.0 design system — generated tokens + typed theme + gallery)
ran on the final **36,655,008-byte** binary (20:00; 29 Swift files). `GeneratedTokens.swift`
is generated from `mobile/design/tokens.json` by `node mobile/harness/design-tokens.mjs`
(`--check` in sync; the Android generated file is untouched by this task). `Theme.swift` now
builds `FKP` (16 colours + scrim/shadow alpha), `FKMetrics` (spacing/radius/size/platform.swift
keys, existing names and values kept), `FKMotion` and the typed `FKType` (32 roles: `FKFont`
with size/weight/tracking/lineHeight/family/tnum → `Font`; weights 400/500/600/700; mono →
monospaced design; tnum → monospaced digits) from `FKGenerated`. Adoption is pixel-neutral:
**124 of 157 `.font(...)` sites converted** to `FKType` (27 roles used in the app; 134
references; `FKButton` picks button/buttonSmall/smallButton through a role-aware `labelFont`;
greeting/section/detailTitle tracking read the role value) and **33 custom/one-off sites left**
explicit (16/500 field text, 14.5/500 Inbox caption, 14.5/600 emphasis, 15.5/400 summaries,
15.5/600 non-day titles, 11.5/500 weekday, Settings 14/600 stats + 13/400/12/400 copy, 20/700
sheet titles, 23/700/26/700 titles, 13/500, conditional 13.5, 12/400, avatar initial).
`FKToolPill` is now a real kit component (extracted from TodayScreen, pixel-neutral).
**Gallery (CLI only, not in navigation):** `--gallery DIR` / `run.sh gallery DIR` renders
`gallery-<page>-<light|dark>[-N].png` — **13 pages × 2 = 26 PNGs** into
`mobile/out/design-system/swift/` from the real components (FKTopBar, FKToolPill, FKTabBar,
FKCard, FKSectionHeader, FKWaitingRow, FKTaskRow, FKNewsRow, FKListButton, FKPropertyList,
FKEmptyState, FKToastView, FKButton, FKIconButton, FKIconTile, FKTag, FKAvatar, FKIcon,
FKHairline): tokens 5 (palette+alpha, type roles 1–11 / 12–22 / 23–32, spacing/radius/sizes/
targets/motion), controls 3 (buttons+icon buttons; chips every tone+tiles+avatars+all 32
icons; fields+appearance+toasts), patterns 5 (top bars+tool pills+tab bar; section+waiting
rows+task/news rows; settings rows+property list+stat grid; This-device+active/ended key
cards; history/Current+empty state+static confirm+toast). Not rendered by `--snapshot` or
`--live-snapshot`; root navigation untouched. **Verified on the final binary:** `--smoke`
12/12; `--gui-smoke` exit 0 (390×844); fixture `--snapshot` 26 PNGs, min ink 2,531 (in /tmp);
fresh verified lab 4880 `--live-snapshot` 24 scenarios = 48 PNGs, `ok: true`, min ink 1,094
(in /tmp; lab stopped/removed); **`check-snapshots` PASS 97/97, 0 drift** — Swift fresh-render
distance min 0 / max 0 / mean 0.00, live-host 54 checked 0 drifted, Android 17 checked 0
drifted — baseline NOT re-recorded; `mobile/mvp/smoke.sh` **20 PASS / 0 FAIL / 4 NOT RUN / 1
PENDING** (29 Swift files; 45 labels / 14 header traits / 14 hidden icons / 16 hints; raw hex
now allowed only in Theme.swift + GeneratedTokens.swift); `spec-gates` **PASS** 238/238,
244/244 evidence; `design-tokens --check` in sync. Role mismatches reported (not changed to
keep pixels: topbarPushed 16 vs pushed 17, weekday 400 vs 500, reviewTitle tracking −0.2 vs
−0.22/−0.44, dialogTitle 19 vs sheet 20/700, statNumber/statLabel vs Settings 14/600/13/400,
no 15.5/400 or 14.5/500 roles, fields/appearance/device rows/stat grid are inline patterns).
Evidence: `mobile/out/design-system/swift/` — 26 PNGs, `NOTES.md`, `checks/` (7 files: gallery
JSON, fixture/live snapshot JSONs, smoke-sh/spec-gates/check-snapshots/design-tokens logs).
App screenshot dirs (`mobile/out/mvp-shots`, `mobile/out/mvp-live-shots`, `design-r18/swift`)
and the baseline were left untouched.
Round 20 (task-69, architecture phase 2 — UiTree walking skeleton, slice P2a) added the
`--ui-tree` flag (default off): when on, **Today and Devices render from the Rust UiTree**
(`AppHandle.uiJson(contextJson: "{}")` / `LiveApp.uiJson(...)`); Settings and every other
screen stay legacy. Dialogs, toasts and the blocking signed-out/first-load screens stay
shell-native (the tree's `overlay` is decoded but ignored; `banner` is rendered for
non-blocking states). New files: `UiTree.swift` (tolerant Codable decoder for the golden
shape — topbar, banner, tools, body nodes section/card/heading/text/row(waiting/task/news/
settings/device/key/info)/divider/keyPill/chip/button/iconButton/emptyState/dayStrip/field/
propertyList/statGrid, overlay, tabbar, a11y), `UiRenderer.swift` (`FKUiTreeScreen` built
from the real kit: FKTopBar, FKToolPill, FKTabBar, FKCard, FKSectionHeader, FKWaitingRow,
FKTaskRow, FKNewsRow, FKKeyPill, FKTag, FKButton, FKIconButton, FKIconTile, FKEmptyState,
FKHairline, FKType), `UiTreeSmoke.swift` (`--ui-tree-smoke`). The listener
(`FKUiListener: UiListener`) only hops to the main queue; `uiTreeWake(revision:)` re-reads
`stateJson` + `uiJson` on main (no re-entrant dispatch), `applyState` re-fetches the tree
when the flag is on, and the tree `refresh` action calls `LiveApp.refreshAsync()` (worker;
UI updates when the listener fires) while fixture/first-load retry keeps the legacy sync
refresh. Actions map to the existing store methods (`tab`, `selectDay`, `openItem`,
`openPage`, `back`, `openDevices`, `openSearch`/`openJournal`/`openGraph`/`openMembers`/
`openTrust`, `openTasks`, `openTask`, `requestEndKey`, `requestSignOut`, `requestReset`,
`endKey`, `signOut`, `refresh`, `clearToast`, `reset`, `confirmDialog`/`cancelDialog`; unknown
ids are ignored + logged); `requestEndKey`/`requestSignOut` still open the existing native
dialogs. **Parity on the same state and binary: PIXEL-IDENTICAL (0 changed px of 1,316,640)
for Today fixture, Today live ready, Devices live ready, Today live after writer key ended
and Devices live ended (light + dark); `devices-ended` tree content is identical below the
toast band (the band is the unchanged shell FKToastView; the legacy-after capture has no
toast).** Devices busy is not reachable in `--live-snapshot`; it is rendered from golden
`devices_live_busy` (End shows the core's `Ending…`, disabled — legacy busy keeps `End`
disabled, a core-owned text difference). Golden-only states rendered via
`--ui-tree-golden`: today_live_error (warn banner + Retry), today_live_signed_out (error
banner), devices_end_dialog / toasts (overlay ignored), devices_fixture (empty state).
`--ui-tree-smoke` on a fresh 4880 lab: **19/19** — initial Today tree (5 tools, waiting 1),
`tab`→Settings, `openDevices`→Devices tree, `requestEndKey`→native end-key dialog + cancel,
`back`, `refresh`→`refreshAsync` listener wake revision 4→5 (ready, tree Today), then with
the lab stopped (`--kill-server-pid`) `refresh`→ listener revision 5→6, connection
`offline`, tree warn banner with the connection-refused message and Today body kept.
**Zero visual change when off: `check-snapshots` PASS 97/97, 0 drift; baseline not
re-recorded.** Verified on the final **39,386,992-byte** binary (20:48, 32 Swift files):
`--smoke` 12/12; `--gui-smoke` exit 0; `--ui-tree --gui-smoke` exit 0; fixture `--snapshot`
26 PNGs (min ink 2,531); fresh 4880 `--live-snapshot` 48 PNGs (min ink 1,094) in /tmp;
`mobile/mvp/smoke.sh` **20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING** (54 labels / 16 header
traits / 15 hidden / 21 hints; `host-nav-static` passes with the literal Inbox-badge
default); `spec-gates` **PASS** 238/238, 244/244; `cargo xtask check` exit 0. `FKKeyPill`
was extracted from DevicesScreen as the shared key pill (pixel-neutral); `FKTabBar` gained
optional `selectedOverride`/`badgeOverride` used only by the tree tabbar. Gaps: only Today +
Devices use the tree (Settings has goldens but stays legacy in this slice); overlay dialogs/
toasts and signed-out/first-load blocking screens stay shell-owned; `a11y.announce` ignored;
`field`/`propertyList`/`statGrid` renderers basic/unexercised. Evidence:
`mobile/out/architecture/r20/swift/` — 40 PNGs, `NOTES.md` (parity table, action map,
listener proof, gaps), `checks/` 30 files (parity diff, ui-tree-smoke, legacy/tree/golden
snapshot JSONs, smoke/spec/xtask/check-snapshots logs).
Round 21 (task-71 — owner direction: the mobile app presents the current web app) adds
`--web URL`: a **native WKWebView shell** at 390×844 hosting the **current web app** served
by the same Factkeep server (`mobile/live/serve.sh` / the lab). The web app is the full,
phone-aware product (every screen — Today, Inbox, Review, Page with the Tiptap editor,
Search, History, …); the shell puts **no native topbar/tabbar/kit chrome** around it.
Native stays native for platform sign-in (and later Keychain/push/share). Default stays the
native host; `--live`/fixture modes, the native smokes and the 97-entry baseline are
untouched.

**Sign-in + cookie (native; no key/cookie in JS).** `fkWebSignIn` (background queue) POSTs
`{origin}/sign-in` with an ephemeral `URLSession` that follows **no redirects**, with
`Origin: {origin}`, `Accept: text/html`, `Content-Type: application/x-www-form-urlencoded`
and body `key=<pct-encoded>`. It reads the `303 See Other` → `Location` (`/today` in the
lab) and `Set-Cookie` (`factkeep-4880=<token>; Path=/; HttpOnly; SameSite=Strict;
Max-Age=604800`), builds an `HTTPCookie` from the response and puts it in
`WKHTTPCookieStore` (`WKWebsiteDataStore.default()`) for the origin, then loads
`{origin}{Location}`. **`SameSite=Strict` is not representable in Foundation `HTTPCookie`**,
so the cookie is stored without a SameSite attribute; every SPA request is same-origin and
the server still checks `Origin` on writes (documented gap). The cookie set is proven by the
signed-in probes reaching `/today` (no sign-in form): snapshot `web-today` path `/today`,
`signInForm:false`, `nodes:102`. The key is read from `--key-file` (wins) or a Keychain entry
saved for this origin by `--remember`; it is never printed, shown, passed on argv, or
injected into JavaScript. No key → `{origin}/` (the server sign-in page) is loaded in the
WebView so a key can be pasted there. On a refused key/HTTP error/server down the native
error view replaces the page: title “Couldn’t open the web app”, the message, the origin and
**Retry** / **Open sign-in page** (Retry signs in again; Open sign-in page loads `/` with
auto sign-in off).

**What loaded (final binary, fresh 4880 lab, 390×844; `takeSnapshot` PNGs are 780×1688 = 2×).**
`web-signin` (no key, non-persistent store) → server sign-in page, title `Sign in to Factkeep`,
`signInForm:true`, nodes 0. `web-today` → `/today`, title `Today · Factkeep`, nodes 102,
`signInForm:false`, no editor. `web-page` → `/pages/notes/chioggia`, title `Chioggia ·
Factkeep`, nodes 69, **`editor:true`** (Tiptap `.ProseMirror` in the DOM — the key proof).
`web-search` → `/pages?find=chioggia`, title `Found · Factkeep`, nodes 42, `find:true`.
**Dark follows the appearance**: per-scheme `window.appearance`/`webView.appearance` +
`underPageBackgroundColor`; probes show `dark:true` and `bodyBg rgb(25, 25, 25)` in dark vs
`dark:false` and `rgb(255, 255, 255)` in light, and the PNGs are dark/light accordingly; the
window follows `--appearance` (system followed the OS dark appearance in `--gui-smoke`).
Scenarios are captured scenario-outer so Today light and dark are back-to-back before the
Page is opened (the web app marks its news “seen” when a page is read; earlier captures had
dark Today showing “Nothing new.” after the page was opened — not a shell bug).

**Errors, no key, external links, shell semantics.** Bad key → `web-error-{light,dark}.png`
(native error view, message “The key wasn’t accepted. Check the key file or sign in with
another key.”, `authFailure:true`; the key appears in no JSON/log/stderr — scanned).
Unreachable server with a key → `web-error-{light,dark}.png` (“The server didn’t answer:
Could not connect to the server.”, `authFailure:false`). No key → only
`web-signin-{light,dark}.png` (+ JSON note). `--web URL --gui-smoke` against a dead port →
exit 1, `{"ok":false,"state":"error: The server didn’t answer: Could not connect to the server.",
"windowVisible":true,…}`. Invalid `--web` URL → exit 2 message; `--web` with a native smoke →
exit 2 message. Navigation policy: same-origin allowed; cross-origin links and
`target=_blank`/`window.open` (also `createWebViewWith` → nil) open in the system browser via
`NSWorkspace.shared.open` and are cancelled in the WebView; `didFailProvisionalNavigation`/
`didFail` (except `NSURLErrorCancelled`) show the native error view; the loading spinner is
shown on the first load only (SPA route changes do not re-trigger it). Esc goes back when
`canGoBack`, else leaves; the menu is just Reload ⌘R / Back ⌘[ / Quit ⌘Q + Edit
cut/copy/paste/select all (no other native chrome).

**Verified on the final 39,652,720-byte binary (21:03, 33 Swift files; fresh 4880 lab,
stopped after).** Web: `--web --snapshot` 8 PNGs + JSON (`ok:true`, signedIn, location
`/today`; light+dark 390×844); bad-key 2 PNGs; no-key 2 PNGs; unreachable 2 PNGs; `--web
--gui-smoke 2` → `ok:true`, `state:"ready"`, `windowVisible:true`, `contentWidth:390`,
`contentHeight:844`, probe `/today`; `run.sh web-snapshot` → 8 PNGs; `run.sh web URL KEY
light` launched the window process and it stayed alive 4 s (then cleaned up). `--remember`
with `--web` → Keychain refused (OSStatus 100001), non-fatal, sign-in still ready. Native
(no `--web`) unchanged: `--smoke` 12/12; `--gui-smoke` ok (390×844, today); `--snapshot` 26
PNGs (min ink 2,531); fresh 4880 `--live-snapshot` 48 PNGs (min ink 1,094); `check-snapshots`
**PASS 97/97, 0 drift** (baseline untouched); `mobile/mvp/smoke.sh` **20 PASS / 0 FAIL /
4 NOT RUN / 1 PENDING** (`host-source` 33 Swift files; `host-a11y-static` 55 labels / 17
header traits / 16 hidden / 21 hints; `host-nav-static` green; `host-binary` 39,652,720
bytes; `fixture-only-clean` green after the lead’s round-21 allowlist for the web shell);
`spec-gates` **PASS** 238/238, 244/244. `cargo xtask check` at hand-off: 13 ok / 1 fail —
the `private` check flags **Android Gradle build output only** (`mobile/android/mvp/.gradle`
and `mobile/android/mvp/app/build` contain home-folder paths; nothing from the Swift host);
reported to the lead and the Android owner. Evidence:
`mobile/out/architecture/r21-web/swift/` — 10 PNGs (8 web + 2 error view), `NOTES.md`,
`checks/` (snapshot/GUI/no-key/bad-key/unreachable/Keychain/run.sh JSON logs, curl HTTP
headers with the cookie redacted, gate logs).

**Not covered / gaps.** iOS WKWebView build and run (the macOS WKWebView host is the
testable proxy; no iOS build here); Keychain `--remember` round-trip (env-blocked OSStatus
100001); live click tests for external-link opening, the menu items, Esc-back and in-page
SPA interactions (code-level + page-load probes only; the Page was opened by URL, not by
clicking through from Today); Tiptap editing beyond the editor being present in the DOM;
200% Dynamic Type and VoiceOver over web content; push/share (later); `SameSite=Strict`
not preserved in the `HTTPCookie` store. The web app is the full product, so the native
Today/UiTree/etc. screens are not shown in `--web` mode (they remain the default host).
## Fixture QA snapshots (`--snapshot`)

`--snapshot DIR` renders 13 scenarios in light and dark (26 PNGs): `today`,
`today-empty`, `inbox`, `review`, `page`, `page-draft`, `capture`, `capture-title`,
`settings`, `inbox-approved`, `inbox-refused`, `inbox-empty`, `page-added`.
`today-empty` derives a QA-only empty fixture in `/tmp` from the real fixture; the
committed fixture is not modified. Rendering is real AppKit (`NSHostingView` in an
off-screen `NSWindow` + `cacheDisplay`), because `ImageRenderer` produced blank
`ScrollView` content on macOS. Both snapshot modes fail if the content band has fewer
than 250 non-background sample pixels. Last fixture run (task-60, round 18): 26 files, min ink 2,531.

## What the app does (fixture)

- **Today**: hero sun tile, `greeting`, `dateLabel`, selectable day strip (`selectDay`),
  full `waiting[]` list (open review), `tasks[]` (rows with a resolvable `pageId` open the
  page; others static), `news[]` (rows with `pageId` open the page), empty-section copy,
  `demo.note` footnote (same component in live).
- **Inbox**: `{n} waiting` when non-zero, the full waiting queue, explicit empty state.
- **Review**: kind/status chips, icon, `by … · when`, title, summary, every body
  paragraph, every property; pinned **Approve** / **Refuse** / **Keep for later**; back +
  `1 of 5` marker; defensive empty state with a real Go back. Live items (Rule, body,
  Version/Waiting since properties) render through the same screen.
- **Page**: kind + Approved/Draft/status chip, approval line, title, `author · updated`,
  summary (hidden only when exactly equal to the first body paragraph), all properties,
  all body paragraphs, comments or `No comments yet.`; no approve/refuse on Page.
- **Capture**: persistent Title/Note labels, soft borders, placeholder hints, helper `Add
  a title to save.`, **Save page** disabled while the trimmed title is empty (readable
  disabled fill), pinned Save bar; valid save clears the form and opens the new Page with
  the core `Saved “…”` toast; draft survives tab switches; **Cancel** clears it. Live
  savePage goes to the server through the same event.
- **Settings**: fixture shows demo workspace/person/server (`Not connected`),
  `demo.note`, seven stats + `savedStory.note`, **Reset demo** (confirm), **Sign out**
  (info toast, stays), host-only appearance picker with a caption, build caveat. Live
  differences are listed under Live mode.
- **Shell**: persistent bottom tabs Today / Inbox (count badge) / Capture / Settings;
  push/pop cross-fade (24 pt slide for details, cut/fade under Reduce Motion); toast above
  the tab bar (and above Review's action bar / Capture's Save bar), tap or auto-dismiss
  via `clearToast` (4 s; warn 5 s); native confirm alerts for fixture; live reason/thread
  sheets; `fkAnnounce` posts the toast to macOS accessibility. Live blocking states replace the
  shell (no tabs, no data).
- **Keyboard**: Escape closes the live reason sheet or thread composer, cancels a fixture
  dialog, or dispatches `back` on Review/Page/Search/Journal/Graph/Members/Trust; Cmd+1–4 switch tabs (swallowed while
  a live sheet — refusal or thread composer — is open); dialog Cancel is the default
  Return target. Return in the Search field submits the trimmed query (the Search button
  is the same store path); the live reason/thread editor takes focus when its sheet opens;
  Tab is held in the editor; Cmd+Return sends when enabled; Escape cancels; Return inserts
  a newline there.
- **Appearance**: window appearance follows `--appearance` and the Settings picker; all
  colours come from `FKP` (light/dark values identical to `web/design/app.css` and
  `mobile/design/mvp.md` §5.1). No raw hex in views.

## Refuse / Reset confirmations and “say why”

- **Fixture** (`mobile/design/mvp.md` §4.5 / D4): the fixture core has no undo and no
  reason field, so Refuse opens a native alert (“Refuse this change?”, item title +
  consequence, Cancel default, destructive Refuse) and dispatches only on confirm;
  Reset demo has the matching alert. There is no free-text reason in fixture mode.
- **Live**: the real server requires a no to say what is wrong, so Refuse uses the
  “What is wrong?” modal sheet with a required reason field described above. The reason
  is sent as `{"type":"refuse","id":…,"reason":…}`; an empty or whitespace-only reason is
  never dispatched (button disabled + store guard). Reload from server is immediate (it
  keeps the session). **Sign out asks once** through the same native confirm alert
  (“Sign out on this Mac?” / “The workspace data on screen is cleared. You’ll need a
  valid key and a restart to review again.” / Cancel default / destructive Sign out);
  Cancel or Escape dismisses with no state change, and only confirm dispatches
  `signOut` → the blocking signed-out screen.

## Accessibility intent (static only; device audit NOT RUN)

- 41 `.accessibilityLabel` sites across the host; icon-only Back is 44×44 labelled
  `Back`; rows are one labelled button; tabs expose labels, selected traits and the Inbox
  count; day cells expose the full date, selected value/trait and hint; decorative
  icons/tiles are hidden; headings carry heading traits; live signed-out/error screens
  use headings, labelled Retry / Quit app buttons and a labelled reason editor (hint
  “Required before a refusal is sent. Press Command-Return to send the refusal, or Escape
  to cancel.”); the reason sheet is marked modal and the shell behind it is hidden from
  accessibility; the sheet announcement, blocking-state announcements and refresh-banner
  announcement use `fkAnnounce`.
- Thread actions are labelled by author: `Reply to <author>`, `Resolve thread started by
  <author>`, `Open thread started by <author> again`; `Add a comment` keeps its visible
  text. Both thread composer sheets are marked modal and the shell behind them is hidden
  from accessibility; opening one announces “Add a comment. Starts a new thread on this
  page.” / “Reply. Replying to <author>.”; the AppKit editor exposes the persistent label
  (`Comment`/`Reply`) and the hint “Write something first. Press Command-Return to post,
  or Escape to cancel.” (the placeholder is a hidden overlay); the primary button carries
  its label, disabled state and a hint (“Posts the comment as a new thread” / “Posts the
  reply to this thread”); the X is labelled `Cancel comment` / `Cancel reply`.
- Search: the Today magnifier is labelled `Search`; the field is labelled `Search pages`
  with a visible label and placeholder `Words to find`; the primary button is labelled
  `Search` and exposes its disabled state and hint; result rows are 44 pt buttons labelled
  `Open <title>` with a hint (matching line, `by`/`when`, “Opens the page”); Back is
  labelled `Back`. Entering or returning to Search announces “Search. <status>” and a
  finished find announces the status line (`1 page`, the no-hit copy) via `fkAnnounce`; a
  failed find’s warn toast is announced by the toast path. Results are a heading-less list
  after a static status line, read in server order.
- Journal: the Today history-clock button is labelled `Journal`; day group labels carry
  heading traits; each row is one labelled element with `sentence` as its label — a button
  with the hint `Opens the page` when `pageKey` is non-empty, otherwise plain labelled
  text (its `when` meta is folded into the element, not a separate stop); entering or
  returning to the Journal announces “Journal. N acts” (or the empty copy) and an in-place
  reload announces the new count through `fkAnnounce`.
- Graph: the Today tree button is labelled `Graph`; the `Things (N)` / `Connections (M)`
  section headings are headings; a page thing row is a button labelled `title. meta` with
  the hint `Opens the page`, every other thing is static text labelled `title. meta` (or
  the title when the meta is empty), and each connection is static text labelled by its
  sentence; entering or returning to the Graph announces “Graph. N things, M connections.”
  (or “Graph. Nothing here yet.”) and an in-place reload announces the new counts via
  `fkAnnounce`.
- Members: the Today group button is labelled `Members`; each member row is one static
  labelled node — `name` (+ `, you`) then the meta when present — with no button trait
  and no hint (nothing to tap); the visible `you` tag is folded into that label; entering
  or returning to Members announces “Members. 2 members.” (or “Members. Nobody is here
  yet.”) and an in-place reload announces the new count via `fkAnnounce`.
- Trust: the Today shield button is labelled `Trust`; section headings (`Who may say
  yes`, `Policies (N)`, `Waiting for a yes (N)`, `Rules (N)`) and each about group header
  are headings, with the group’s `aboutSays` as plain text under it; each policy row is
  one static labelled node (`title. meta`), each waiting row one static labelled node
  (`title. sentence. when`) and each rule row one static labelled node (`sentence`) — no
  button traits, no hints, nothing to tap; entering or returning to Trust announces
  “Trust. 36 rules.” (or “Trust. Nothing always needs a person.”) and an in-place reload
  announces the new count via `fkAnnounce`.
- History: the `History (N)` heading is an `FKSectionHeader` heading; each version row is
  one static labelled node with the version, `current` when true, then `by …`, `when` and
  `from …` joined with commas — e.g. `Version 2, current. by Ana, just now.`, `Version 1.
  by writer, just now.`, `Version 3.`, `Versions 3–5. by Ana, 2 min ago, from notes.`
  The `Current` chip is folded into that label; rows have no button trait, no hint and
  no action (nothing to tap).
- Tasks/Today: `All tasks` is a 44 pt button labelled `All tasks` with the hint `Opens all
  tasks`; each board row is a button labelled `title. stage. asked by …, on ….` (e.g.
  `Compare the two offers. To do. asked by You, on Chioggia.`) with the hint `Opens the
  task`; the group names (`You`, `writer`, `Nobody yet`), the `Tasks` heading and the task
  title are headings; the stage chip is folded into the row label; on the Task detail
  each step row is one static labelled node (`started it. by You, just now.`; the words
  are folded in when present) and each ref row one static labelled node (its title) — no
  button traits, no hints, no actions. Entering or returning to Tasks announces “Tasks. 3
  tasks.” (or “Tasks. No tasks.”); entering a task announces “Task. Compare the two
  offers.”; an in-place reload of the board announces the new count via `fkAnnounce`.
- Editor: the live Page `Edit page` button is labelled `Edit page` with the hint `Opens the
  editor`; the editor topbar title is a heading; `Title` and `Body (Markdown)` are
  persistent labels and the fields’ accessibility labels; the empty body placeholder is a
  hidden overlay; the `Add a title to save.` helper is a combined labelled element when
  the title is blank; `Save page` carries its label, disabled state and a hint (`Saves the
  title and Markdown as a new version` / `Add a title to save.`); Back is labelled `Back`.
  Entering the editor announces “Edit page. Based on version 1.”; the save/conflict/
  failure toasts are announced by the toast path.
- Devices: the Settings `Devices & keys` row is a list button labelled `Devices & keys.
  This device and the other keys in this space.` with the hint `Opens devices`; the
  `This device` and `Other keys (N)` section headings and the `Devices` topbar carry
  heading/label roles; each key’s text block is one static labelled node (`Ana, manage,
  this device, key 0715952a, made just now.` / `writer, work, key 9c2e41b0, made just now,
  ended just now.`), with the `This device` / `Ended` chips folded into that label; the
  End button is labelled `End {name}'s key` with the hint `Ends that key; it will stop
  working`; `Sign out on this device` carries the hint `Asks once, then signs out and
  forgets this key on this device`; Back is labelled `Back`. Entering Devices announces
  “Devices. 2 keys.”; the `Ended “…”` / refusal / `Sign out` toasts go through the toast
  path; the sign-out and end-key confirmations are native alerts (Cancel is the Return
  default, the confirm is destructive).
- Round 18 (task-60) a11y: the five Today tool pills are buttons labelled `Search`,
  `Journal`, `Graph`, `Members` and `Trust` (the same labels the icon-only topbar
  buttons had), in a horizontal scroll with 44 pt hit targets; the compact `Edit page`
  button keeps its label and `Opens the editor` hint; the Devices rows keep the static
  row labels above with the `End {name}'s key` label and hints; no existing label, trait
  or hint was removed.
- 44 pt minimum targets for icon buttons, day cells, tabs, quiet actions and fields.
- Toast announces through `NSAccessibility` (`announcementRequested`).
- Not done / not verified: VoiceOver/TalkBack walks, Dynamic Type, focus traversal,
  focus moves onto blocking-state headings/banners (they are announced; focus is not
  moved programmatically), a custom focus ring on SwiftUI buttons, real touch, contrast
  of rendered pixels. The live reason editor's auto-focus, 2 pt `act` ring, Tab hold and
  responder restore are AppKit-based and verified by the scripted `--gui-action
  refuse-modal` check (not by a VoiceOver walk). Restoring focus on dismiss is best
  effort to the previous AppKit responder; SwiftUI buttons are not NSResponders, so when
  focus was nowhere the window simply regains key focus. Host buttons rely on the system
  focus ring.

## What is NOT verified here

- **No iOS or Android build**, no simulator/device run. No Xcode/SwiftPM or Android
  SDK/Java on this machine. This is a macOS host app rendered with AppKit.
- **Round 21 web shell (`--web`)**: the macOS **WKWebView** host is the testable proxy for an
  iOS WKWebView shell; an iOS build/run is still NOT RUN. The web app is served by the local
  loopback lab (no public HTTPS/TLS). Keychain `--remember` is env-blocked (OSStatus 100001).
  External-link opening, the minimal menu (Reload/Back/Quit/Edit), Esc-back and in-page SPA
  interactions were checked at code level / by page-load probes; only the snapshot scenarios
  (sign-in, Today, Page, Search) and the GUI ready check were exercised end-to-end. Tiptap
  editing beyond the editor being present in the DOM, push/share, 200% Dynamic Type and
  VoiceOver over web content are NOT covered.
- **Live mode** was exercised against a local lab server over loopback HTTP only
  (`mobile/live`). Public HTTPS/TLS with a real certificate, real auth flow, Keychain/
  Keystore, push, offline queue, in-app re-authentication after `signedOut`, reconnection
  backoff, editing pages, and editing/deleting/paginating threads are **NOT RUN** (not
  implemented in this slice; live Search does exist — see below).
  Non-ready UIs were seen for `offline` (dead address, killed server) and `signedOut`
  (bad key + Sign out); `forbidden`, `version`, `busy`, `invalid`, `notFound` and `server`
  use the same error screen/banner path but were not individually produced against the
  lab server.
- Live `approve`, `keep for later` and Capture `savePage` go through the same events as
  the fixture path; the live smoke run covers refuse-with-reason, refresh, reload and
  sign out; `--live-thread-smoke` covers Add a comment, Reply, Resolve, Open again and
  server truth; `--live-search-smoke` covers openSearch, find, open-result, Back-to-
  results, no-results, Back-to-Today and server truth. The live core's own lab test suite
  covers its other actions.
- **Thread actions** were exercised only against a disposable loopback lab: no public
  HTTPS, no multi-user/concurrent thread activity, no long-thread/page pagination, no
  edit/delete, no optimistic UI, no offline queue; thread ordering, `mayResolve` and
  relative `when` labels come from the core. Real VoiceOver reading order of the thread
  cards is **NOT RUN**.
- **Search** was exercised only against a disposable loopback lab: no pagination/cursor
  beyond the first server page, no highlighting of matched words, no search-as-you-type
  or history, no drafts; the `The best N of M pages` branch (`total > results.count`) is
  implemented and covered by the core’s tests but was not produced by the lab (the lab
  returns `total == results.count`); a failed `find` (previous search kept + warn toast)
  was not produced against the lab — core tests cover it. Return in the real field was
  not driven through the GUI (the TextField’s `.onSubmit` wiring is source-only; the
  `submitSearch` path it calls is exercised by `--live-search-smoke`), and no
  `--gui-action` scripts the Search screen. Real VoiceOver reading order of the result
  rows is **NOT RUN**.
- **Journal** was exercised only against a disposable loopback lab: no pagination (the
  core fetches `/v1/journal?limit=50`; `complete` is decoded but there is no “Show older”
  control), no by-kind/by-person filters or search within the feed, no time-of-day
  grouping (only the core’s `day` labels), no optimistic rows. Sentences are the core’s
  plain one-liners: the web’s rich `Said` rendering (bold names/acts, multiple links,
  unreadable-act notes) and its “By kind”/“Filter” views are not replicated. The live lab
  only has `Today` rows, so multi-day headers and the `Nobody did anything yet.` empty
  state were not produced live: the day grouping helper is checked with synthetic rows in
  `--live-journal-smoke` and the empty copy is source-only. A value row key
  (`price/chioggia`) stays on the Journal with the core’s warn toast. Real VoiceOver
  reading order of the rows is **NOT RUN**.
- **Graph** was exercised only against a disposable loopback lab: the host is a reading
  list, not a drawing (no positions/layout, no zoom/pan, no filters, no by-kind or
  by-person views), no pagination (fixed `/v1/graph`; `total`/`complete` are decoded but
  unused), no optimistic rows. Only page things are tappable (`pageKey`); non-page rows
  dispatch nothing. The live fresh lab only has kinds agent/page/person/value and
  standings waits/nobody; `task`/`mandate`, the `approved`/`refused` standings, and an
  empty Graph were not produced live — the kind/standing label + meta helpers are checked
  with synthetic rows in `--live-graph-smoke`, the empty copy is source-only, and
  `behind`/`(older version)` lines were not produced live (lines render the core’s
  sentence verbatim; the core tests cover them). Real VoiceOver reading order of the rows
  is **NOT RUN**.
- **Members** was exercised only against a disposable loopback lab, read-only: no role
  editing, invite or remove, no member detail page, no “coming agents”, no “at work”
  join, no filters/sorting controls; the host rows render only kind, `may`, `you` and the
  agent standing (role, seat place, byHand and key are decoded but not shown). The fresh
  lab only has a person (`manage`) and an agent (`work`, `stands team`, quiet false): the
  `out` → `Let go`, quiet → `Away since …` and `sees`/`says yes` words were not produced
  live — the label/standing helpers are checked with synthetic rows in
  `--live-members-smoke`; an empty Members list (`Nobody is here yet.`) is source-only;
  agents with a failed best-effort `/v1/agents` were not produced live. Real VoiceOver
  reading order is **NOT RUN**.
- **Trust** was exercised only against a disposable loopback lab, read-only: no policy
  editing/creating, no mandates page, no approve/refuse of waiting policies, no views,
  sorting or filters; the fresh lab has no policies and no waiting rows, so those rows
  (meta composition, `more`, `and N more`, the waiting sentence/when) were not produced
  live — the policy meta/label and waiting label helpers are checked with synthetic rows
  in `--live-trust-smoke`; `Begins later`/`Ended` stands, non-empty `onlyFor`, `more > 0`
  and `newer`/`trashed` waiting flags are decoded and helper-tested only; empty policies
  or waiting copy is source-only (no lab data), as is an empty rules list (`Nothing
  always needs a person.`). `rules.words`/`needs` and `waiting.newer`/`trashed` are not
  shown separately. Real VoiceOver reading order and the below-the-fold groups in a
  render are **NOT RUN** (the smoke JSON covers all 36 rules).
- **Page history** was exercised only against a disposable loopback lab, read-only: no
  restore/rollback, no diff view, no opening a version or page from a history row, no
  paging/cursor and no “show older” control; the decisions log is ignored by the host and
  the core serves the versions list only. `folder` is shown raw (`from {folder}`) — no
  friendly folder names. The fresh lab produced only single-version lines (`from ==
  version`, 1 line then 2 after the person edit); the merged-burst shape (`version:2,
  from:1` → `Versions 1–2`) is covered by the label-helper check in
  `--live-history-smoke`, and an empty `by`/`folder` meta is helper-tested only. A failed
  `/v1/page/versions` (page still opens, history empty or cached, connection ready, no
  toast) was not produced against the lab — core tests cover it. Long lines wrap through
  the usual `.fixedSize(horizontal: false, vertical: true)`; 200% Dynamic Type was not
  tested, and real VoiceOver reading order of the rows is **NOT RUN**.
- **Tasks / Task** were exercised only against disposable loopback labs, read-only: no
  creating tasks in the host, no claiming, taking, asking, answering, finishing, dropping,
  ticking or state menus, no page or task links from the detail, no filters/sort/search
  or “Show more” (the board is the core’s first part; `more` only shows `Not all tasks are
  shown.`), no paging, no editing. The seeded lab only produced `To do` tasks with empty
  made/needsYes/blockedBy/missing/note, one step (`started it` by `You`, empty words) and
  a single-paragraph goal: the `In work`/`Waits for a yes`/`Done`/`Dropped` chips and
  tones, `made`/`and N more`, `until`, multi-step and words rows, the `What came out of
  it` / `Needs a yes` / `Waits for` / `Missing results` / `Note` sections and a
  multi-paragraph goal are covered by the helper checks and the core/live tests only; an
  empty task detail or a `more` note were not produced live. The 4780 lab’s agent-asked
  tasks show `asked by writer`; the smoke seeds all three as the person (`asked by You`).
  The `All tasks` row is hidden while the connection is not `ready` (not produced in a
  live banner state). Real VoiceOver reading order is **NOT RUN**; 200% Dynamic Type was
  not tested (long titles/meta wrap through `.fixedSize(horizontal: false, vertical:
  true)`).
- **Page editor** was exercised only against disposable loopback labs: whole title +
  whole Markdown only — no rich text/Tiptap, no per-part merge or conflict-merge UI (a
  `both` conflict keeps the editor and the draft; Back then Edit refetches the newest
  version), no autosave/dirty tracking/unsaved-changes prompt, no delete/trash/restore/
  decide/comment from the editor, no joined-detail beyond the toast (the smoke produced no
  `joined` save, so the `— both changes are kept.` toast is source/core-tested only),
  no `Couldn’t open the editor` / `Couldn’t save the page` live failures (core tests
  cover them), no saving an empty body live, no long-body scrolling render (the 240 pt
  editor scrolls internally; the render shows the seeded body which fits), and no
  keyboard focus traversal in the editor fields. The draft is AppStore state keyed by
  `edit.key@edit.version` (the host build has no SwiftUI macro plugin, so the view-state
  macros are unavailable and banned): it persists across the conflict toast and resets on
  a new baseline/leaving, verified headlessly; the two seed scripts set the draft
  directly for the conflict render. Real VoiceOver reading order and 200% Dynamic Type
  are **NOT RUN**.
- **Devices & keys and saved sign-in** were exercised only against disposable loopback labs:
  the Devices screen is a reading of `/v1/keys` plus Sign out on this device and End on
  another active key — no creating keys, no renaming, no per-key details, no ending this
  device’s key (the server refuses it; the self-end refusal was only called through the
  store to prove the warn, never offered in the UI), no revival of ended keys, no Keychain
  access from the UI, no password/passkey sign-in, no multi-account picker, no
  “are you sure” beyond the two native alerts. The Keychain itself was **blocked in this
  session** (`SecItemAdd` → OSStatus 100001; `security add-generic-password` the same), so
  the save/load/clear round-trip and the `--remember` → no-key-file launch could not be
  proven; process 2 correctly failed `No saved sign-in for …`. The `--remember` test used
  `--gui-smoke 2` (a real window check) but no Keychain prompt appeared because the write
  was refused before that. The `settings`/`devices` renders are QA evidence, not a pixel
  baseline; the Ended-key render came from a filter-only scenario that mutates the lab.
  Real VoiceOver reading order and 200% Dynamic Type are **NOT RUN**.
- Real gestures, haptics, safe areas, status bar/home indicator, keyboard/IME, VoiceOver/
  TalkBack, Dynamic Type at 200%, performance, memory, app size: **NOT RUN**.
- Native fixture confirm alerts are not in off-screen snapshots (a native alert is a
  separate sheet window); eyeball them in `run.sh run`. The live reason sheet and all
  live blocking/banner screens ARE in the live snapshots.
- The fixture `mobile/mvp/smoke.sh` gate still reports `live-transport: NOT RUN` by
  design: that fixture pipeline is not the live evidence. Live evidence is the
  `--live-smoke` run, live snapshots, live GUI check and `mobile/live/README.md`.
- Human review is **PENDING**; automated checks never approve a screen.

## Acknowledged MVP debt / mapping differences

- **Fonts**: fixed `.system(size:)` (host-only); Dynamic Type/font scale not wired.
  Buttons wrap; fixed sizes match the design defaults at 390×844.
- **Tokens** live in `Theme.swift` (design D10) until the generator emits light+dark.
- **Appearance picker** is a host-demo addition (labelled in Settings).
- **Page approval status** derives from the `approved` prefix, and summary dedupe
  compares `page.summary` to `body[0]`; live “Waiting for approval” renders as the raw
  status chip. Both are view-side derivations to move into the core.
- **Live day strip is one day**; the live core loads only today and `selectDay` on
  another index would toast “Only today is loaded in this live slice.” Tapping the
  selected single day is a no-op.
- **Live retry** dispatches `refresh` for every non-ready, non-signed-out status; for
  non-retryable kinds (`forbidden`, `invalid`, `version`, `notFound`) Retry re-asks and
  will usually repeat the same server message rather than fix the cause. Signed-out has
  no in-app re-auth: it says to restart with a valid key, and Quit app closes the app.
- **One UniFFI binary for fixture + live**: `--live`/`--live-smoke`/`--live-snapshot` work
  on `factkeep-mvp` itself; `factkeep-mvp-live` is an identical copy kept for older
  commands. There is no fixture-only binary any more.
- **Live snapshot QA hook** `--kill-server-pid` is destructive to the given PID and is
  only for a disposable own server; it exists solely to render the refresh-failure banner.
- **Live snapshot UI state**: live snapshots are renders of the live core's real state
  against a lab server; they are QA evidence, not a visual gate, and the live core's
  date/greeting come from the machine clock (`TimeZone.current`) at load time.
- **Focus moves / custom focus ring**: blocking-state headings/banners are announced
  but not focused; SwiftUI buttons have no custom ring. The live reason editor auto-
  focuses, shows a 2 pt `act` AppKit ring, holds Tab and restores the previous responder
  best-effort. Cancel/Refuse are clickable or reached with Escape/Cmd+Return (Tab is
  intentionally held in the editor while the sheet is open).
- **Raw transport copy (L-03, partly open)**: the server's `error.message` is shown
  verbatim, including “io: … os error 61”; the lead error title/fallback is plain, the
  address is de-duplicated and a non-retryable kind explains that Retry will repeat the
  answer. Mapping transport jargon to plain copy belongs in the core.
- **Live sign-out confirm (L-01 fixed)**: one confirm, Cancel default, Escape cancels, only
  confirm clears the workspace; recovery is still quit/restart with a valid key (no
  in-app re-auth).
- **No swipe-back / toast drag** on the host (design §7.3); motion is press feedback,
  push/pop, toast and blocking-surface fades.
- **Capture** keeps its quiet **Cancel** (lead requirement).
- **Live threads (task-29)**: add/reply/resolve/reopen only — no edit/delete of comments
  or threads and no pagination (the Page ScrollView renders all threads); `mayResolve`,
  open-first ordering and relative `when` labels come from the core; when an action
  fails the page stays and the core's warn toast shows (no optimistic UI). `Add a
  comment` and thread actions exist only in live mode; the fixture comment list is
  unchanged. Long threads push `Add a comment` below the fold (the page scrolls);
  snapshots render at the top of the page.
- **Thread composer debt**: the same AppKit-editor caveats as the refusal sheet
  (auto-focus, 2 pt ring, Tab held, Escape/Cmd+Return, best-effort responder restore;
  buttons rely on the system focus ring). The dimmed tab-bar sliver under the bottom
  sheet on the host is an accepted non-functional cosmetic (the shell is disabled,
  hit-testing off and hidden). `reply-dialog` is a no-op when the page has no open
  thread; thread renders are QA evidence, not a pixel baseline (the core's relative
  `when` labels change with time).
- **Live search (task-32)**: the field draft is host view state — reset on entering
  Search and synced from `state.search.query` when Search appears or is returned to (a
  typed-but-unsubmitted draft is replaced when coming back from a result). `find` is
  synchronous like the other live calls (no spinner/loading state); results are never
  invented optimistically; the Search button is disabled while blank/action-locked. No
  pagination/cursor, no highlighting, no search-as-you-type, no history, no drafts.
  `complete` is decoded but the copy uses `total > results.count` (as the web does). The
  Today entry is hidden while the connection is not ready (the core ignores `openSearch`
  then). Search renders are QA evidence, not a pixel baseline (relative `when` labels
  tick).
- **Live journal (task-35)**: rows render in server order (newest first) under the core’s
  per-row `day` labels — the host does not re-sort or re-date them; relative `when`
  labels tick between renders (Journal renders are QA evidence, not a pixel baseline).
  No pagination/“Show older”, filters, by-kind view, search-within-feed or rich sentence
  styling; `complete` is decoded but unused. There is no reload button on the Journal
  screen: `openJournal` again reloads in the store (the Today entry is not visible on the
  Journal), and the app never refetches on Back. A value row (`price/chioggia`) is
  presented as tappable because `pageKey` is set; the core answers with the warn toast
  “That page has no readable text.” and stays on the Journal (not special-cased in the
  host). `--live-journal-smoke` needs a fresh lab (it approves the seeded waiting item).
- **Host focus timing**: the scripted `--gui-action refuse-modal` check depends on the
  window becoming key and the AppKit editor taking first responder; one round-8 run
  failed `reasonEditorFocused`/`tabStaysInReasonEditor` on first activation while
  `sheetOpenOnReview`, `cmd1BlockedWhileSheetOpen` and `escapeCloses…` passed; three
  immediate reruns passed 5/5. Not caused by the Journal changes (unrelated screen/code
  path).
- **Live graph (task-38)**: reads the core’s `graph` state as two lists in server order —
  no drawn layout, positions, zoom, filters or views; `total`/`complete` decoded but
  unused; no pagination; no reload button (calling `openGraph` again on the Graph reloads
  in the store; the Today entry is not visible there) and the app never refetches on Back.
  Kind/standing labels are host mappings (unknown raw values fall back to a capitalised
  raw string; an empty kind shows `Thing`). Only rows with a non-empty `pageKey` are
  buttons; the rest are static labelled text. `--live-graph-smoke` needs a fresh lab (it
  approves the seeded waiting item). Graph renders are QA evidence, not a pixel baseline.
- **Live members (task-41)**: a read-only list in the core’s order — no role editing,
  invite/remove, member detail, coming-agents, at-work join or filters; only kind, `may`,
  `you` and the agent standing are shown (role, seat place, byHand and key are decoded but
  not rendered). Agent standing is deterministic: `out` → Let go; else quiet → Away since
  heard (Away when heard is empty); else Here, nothing to do — so a non-quiet agent’s
  “last here {heard}” is not shown. `complete` is decoded but unused; no pagination; no
  reload button (calling `openMembers` again on Members reloads in the store; the Today
  entry is not visible there) and the app never refetches on Back. `--live-members-smoke`
  is read-only. Members renders are QA evidence, not a pixel baseline.
- **Live trust (task-44)**: a read-only page in server order — no policy editing or
  creating, no mandates page, no approve/refuse of waiting policies, no views/sorting/
  filters. The host renders approvers, policy title + meta, waiting title/sentence/when,
  and rule sentences; `stands`, `onlyFor`, `newer`, `trashed`, `words` and `needs` are
  decoded but not shown separately (the core’s `standsLabel`/`sentence` copy already
  carries them). `more` only drives `and N more`; `complete` is decoded but unused; no
  pagination; no reload button (calling `openTrust` again on Trust reloads in the store;
  the Today entry is not visible there) and the app never refetches on Back. Five 44 pt
  Today icons + title fit at 390 pt without tightening. `--live-trust-smoke` is read-only.
  Trust renders are QA evidence, not a pixel baseline.
- **Live history (task-47)**: a read-only display — no restore/rollback, diff, version
  link, paging or “show older”; only the server’s list order is rendered (no re-sorting)
  and only version/from/by/when/current/folder are shown (there is no per-version content
  or decisions log). `current` is the core’s flag (true only for the read version; a
  reload moves it); merged same-author bursts stay one line and render `Versions
  {from}–{version}`; `by`/`when`/`folder` empty parts drop out; `folder` is raw. The
  fetch is best-effort (silent failure; page still opens; history empty or cached); there
  is no History loading/error/empty state and no reload button (refresh/re-open reloads).
  `--live-history-smoke` needs a fresh lab, the repository root (it runs
  `target/debug/factkeep artifact edit notes/chioggia` via Foundation `Process`) and edits
  `notes/chioggia` once; its env-var name is assembled at runtime so the host carries no
  `FACTKEEP_KEY`-shaped literal (the cleanliness gate scans for it). The `page` QA
  scenario falls back to `notes/chioggia` when the loaded news is empty (post-edit lab).
  History renders are QA evidence, not a pixel baseline.
- **Live tasks (task-51)**: a read-only reading of the core’s board and one task story —
  no creating, claiming, taking, asking, answering, finishing, dropping or ticking, no
  page/task links, no filters/sort/search, no pagination (“Show more”); `total` drives
  the count line and `more` only adds `Not all tasks are shown.` (there is no next-page
  fetch). The list renders the board groups in the core’s order and each group’s lines
  in server order; `whereLabel`/`forName`/`askedBy`/`pageTitle`/`until`/`made` are the
  core’s fields (the host only picks the chip tone from the raw `where`). The detail
  shows goal paragraphs, `What happened` steps and the four ref lists and `Note`; refs
  are titles only (their keys are decoded but unused). `complete` is decoded but unused;
  no reload button on Tasks (calling `openTasks` again reloads; the Today entry is not
  visible there) and the app never refetches on Back. `--live-tasks-smoke` needs a fresh
  lab and the repository root (it runs `target/debug/factkeep assign <temp.json>`, which
  POSTs /v1/do/task.assign as the person; the env-var name is assembled at runtime so
  the host carries no `FACTKEEP_KEY`-shaped literal). The `task` snapshot scenario is
  filter-only so the default fresh-lab baseline stays deterministic. Today’s “Your day”
  task rows are unchanged (the core’s `/v1/my-tasks` view); the new `All tasks` row sits
  after them (or after `Nothing planned for this week.`). Tasks/Task renders are QA
  evidence, not a pixel baseline.
- **Live page editor (task-54)**: whole title + raw stored Markdown only — no rich text,
  no structured/per-part edits, no merge UI (`both` keeps the editor + draft; Back then
  Edit refetches; `clashes`/`newest` are not exposed), no `joined` detail beyond the
  toast, no autosave/dirty tracking/unsaved prompt, no delete/trash/restore/decide/
  comment from the editor. `edit` is the loaded baseline and never changes on a failed
  save; the draft lives in `AppStore` (`editTitle`/`editBody`, keyed by
  `edit.key@edit.version`) because the host build has no SwiftUI macro plugin — a
  conflict/failure toast on the same edit keeps it, a newer baseline or leaving the
  editor resets it. The editor’s Save page is a pinned bar above the tab bar like
  Capture, so `toastBottomInset` adds 69 for `edit` (so the conflict toast sits above the
  Save bar); otherwise the screen behaves like Page/Trust (pushed detail, tab bar
  visible, Back/Escape cancel to the cached page). `refresh` while editing is the core’s
  no-op. `--live-edit-smoke` needs a fresh lab, the repository root and the writer key
  `agent.key` next to the person key file; it mutates `notes/chioggia` (v1 → v3); the
  `edit-saved` / `edit-conflict` snapshot scenarios are filter-only and mutate their lab.
  Editor renders are QA evidence, not a pixel baseline.
- **Live devices & Keychain saved sign-in (task-58)**: Devices is a read-only list plus two
  confirm-guarded actions (Sign out on this device; End on another active key). No
  creating/renaming keys, no per-key detail, no reviving ended keys, no ending this
  device’s key from the UI (the server refuses it; the self-end success path is kept in
  the core for other servers and never offered). Rows show name, role, key id, made/ends/
  ended and active state; `kind` and `yours` are decoded but `kind` is not shown; `complete`
  is decoded but unused; no pagination. `--live-devices-smoke` ends the writer key and signs
  out (fresh lab only) and its Keychain round-trip was **blocked by macOS** in this session
  (`SecItemAdd` → 100001 `UNIX[Operation not permitted]`), reported as `blockedChecks` +
  top-level `keychain` and excluded from `failures`; the default entry save/clear on
  sign-out is skipped as blocked. The saved sign-in (`--remember` / `--live URL` with no
  `--key-file`) is implemented but could not reach ready here because the Keychain cannot
  be written in this session; process 2 failed with the clear `No saved sign-in for …`
  error. Keychain entry: one generic password (`dev.factkeep.mobile.live` / `device`)
  holding address+key JSON; cleared on any live `signedOut` transition (confirmed sign out,
  ended key, Sign out on this device) and on a `--live URL` launch that fails `signedOut`
  using only the saved key. `--key-file` always takes precedence. Keychain findings and the
  exact `--remember` commands are in `keychain-findings.txt` / `remember-saved-signin.json`.
- **CSV/JSON report keys**: live smoke uses `mode: "live-smoke"`, thread smoke uses
  `mode: "live-thread-smoke"`, search smoke uses `mode: "live-search-smoke"`, journal
  smoke uses `mode: "live-journal-smoke"`, graph smoke uses `mode: "live-graph-smoke"`,
  members smoke uses `mode: "live-members-smoke"`, trust smoke uses
  `mode: "live-trust-smoke"`, history smoke uses `mode: "live-history-smoke"`, tasks
  smoke uses `mode: "live-tasks-smoke"`, edit smoke uses `mode: "live-edit-smoke"`,
  devices smoke uses `mode: "live-devices-smoke"`; live snapshots use `mode:
  "live-snapshot"`; fixture outputs are unchanged (`smoke`, `snapshot`).

## Files

| File | Role |
| --- | --- |
| `main.swift` | CLI parsing (fixture + live + QA kill hook + `--gui-action`), `--smoke`, `--snapshot`, AppKit window/delegate, keys, `--gui-smoke`, scripted modal checks; `--live-smoke`/`--live-thread-smoke`/`--live-search-smoke`/`--live-journal-smoke`/`--live-graph-smoke`/`--live-members-smoke`/`--live-trust-smoke`/`--live-history-smoke`/`--live-tasks-smoke`/`--live-edit-smoke`/`--live-devices-smoke`/`--live-snapshot`/`--gallery` dispatch; `--remember` (Keychain saved sign-in with `--live URL --key-file PATH`; a later `--live URL` with no key file reads it) is parsed and handled in `fkRunGUI`/`fkLoadLiveKey`. Round 20 adds `--ui-tree`, `--ui-tree-golden FILE` and `--ui-tree-smoke` (and `--gallery`).  Round 21 adds `--web URL` (parsing + help) and the web-mode dispatch in `fkMain` (`--web` with the window or `--gui-smoke` → `fkRunWebGUI`; with `--snapshot` → `fkRunWebSnapshots`; native smokes exit 2 with a message); `webURL` in `FKRuntimeOptions`. |
| `AppStore.swift` | Single `ObservableObject` store over generated UniFFI `AppHandle` (fixture) or `LiveApp` (live); maps a first-load `FkError.Live` to a synthesized connection-error state; Retry re-attempts `LiveApp(...)`; live refresh/refuseWithReason/reload; live thread composer state + `beginPageComment`/`beginReply`/`submitThreadComposer`/`dismissThreadComposer` and `resolveThread`/`reopenThread`; live Search field draft (`searchText`) + `openSearch`/`submitSearch`/`syncSearchFieldFromState`; live Journal `openJournal`; live Graph `openGraph`; live Members `openMembers`; live Trust `openTrust`; live Tasks `openTasks`/`openTask(_:)` (openTask only from the board); live Page editor `editPage`/`saveEdit(title:body:)`/`cancelEdit` + the `editTitle`/`editBody` draft keyed by `edit.key@edit.version` (reset on a new baseline / leaving; kept on a conflict/failure toast); live Devices `openDevices`/`requestEndKey`/`endKey(_:)` + the end-key confirm dialog (`End “{name}”'s key?` / `That key will stop working.` / `End key`); `FKKeychain.clear()` on a live `signedOut` transition; `isModalOpen` send guard covering both sheets; sign-out confirm dialog (used by Settings and Sign out on this device); toast timer; capture draft; appearance; action lock; Escape (including Search, Journal, Graph, Members, Trust, Tasks, Task, Edit and Devices). Round 20: UiTree mode (`--ui-tree`, default off): `uiTreeEnabled`/`uiTree`/`uiRevision`, `FKUiListener: UiListener` (main-queue hop only), `enableUiTree`/`syncUiTree`/`uiTreeWake` (re-read stateJson + uiJson on main), `refreshFromUiTree` (live `refreshAsync` worker; fixture/first-load sync fallback), `handleUiAction` action map; applyState re-fetches when on. |
| `Models.swift` | Codable `FKAppState` (optional `connection`), `FKConnection`, `FKConnectionError`, `FKThread` (id, when, resolved, mayResolve, said) + optional `FKPage.threads`/`threadList`, `FKPageVersion` (version, from, by, when, current, folder) + non-optional `FKPage.history` (fixture pages carry `history: []`), `FKSearch`/`FKSearchResult` + optional `search`, `FKJournal`/`FKJournalEntry` + optional `journal`, `FKGraph`/`FKGraphThing`/`FKGraphLine` + optional `graph`, `FKMembers`/`FKMember` + optional `members`, `FKTrust`/`FKTrustPolicy`/`FKTrustWaiting`/`FKTrustRule` + optional `trust`, `FKTaskLine`/`FKTaskGroup`/`FKTaskBoard`/`FKTaskRef`/`FKTaskStep`/`FKTaskDetail` + optional `taskBoard`/`task` (`whereRaw` maps the JSON `where`), `FKPageEdit` (key, title, body, version) + optional `edit`, `FKDeviceKey` (id, name, role, kind, made, ends, ended, you, active)/`FKDevices` (keys, yours, complete) + optional `devices`, `FKScreen.search`/`FKScreen.journal`/`FKScreen.graph`/`FKScreen.members`/`FKScreen.trust`/`FKScreen.tasks`/`FKScreen.task`/`FKScreen.edit`/`FKScreen.devices`, `FKAppEvent` (12 shared + `refresh` + refuse-with-reason + `pageComment`/`threadReply`/`threadResolve`/`threadReopen` + `openSearch`/`find` + `openJournal` + `openGraph` + `openMembers` + `openTrust` + `openTasks` + `openTask` + `editPage` + `saveEdit` + `cancelEdit` + `openDevices` + `endKey`). |
| `LiveBackend.swift` | `FKLiveBackend` protocol + `FKLiveBackendUniffi` over generated `LiveApp` (`stateJson`/`dispatch`/`refresh`/`refuseWithReason`) and the in-memory `FKLiveConfig` (address+key only) used to retry a failed first load. Round 20: `uiJSON()` (`uiJson(contextJson: "{}")`), `setListener`, `refreshAsync`, `revision()`. |
| `LiveUI.swift` | Live blocking surfaces (`liveBlock`), error banner, signed-out screen, first-load error screen, required-reason modal Refuse sheet, `FKThreadComposerSheet` (Add a comment / Reply), status/title/fallback copy. |
| `ReasonEditor.swift` | AppKit `NSTextView` multiline editor shared by the refusal and thread composer sheets: configurable label/hint, first responder on open, 2 pt `act` focus ring, previous-responder restore on dismiss. |
| `LiveModes.swift` | Key-file reader, connection summary, `--live-smoke`, `--live-thread-smoke`, `--live-search-smoke`, `--live-journal-smoke`, `--live-graph-smoke`, `--live-members-smoke`, `--live-trust-smoke`, `--live-history-smoke`, `--live-tasks-smoke`, `--live-edit-smoke`, `--live-devices-smoke`, `--live-snapshot` (incl. `page-threads`/`comment-dialog`/`reply-dialog`, `search-empty`/`search-results`/`search-price`/`search-none`/`search-page`, `journal`, `graph`, `members`, `trust`, `tasks`, `edit` and `devices`; the `task` detail, the `edit-saved` / `edit-conflict` editor renders and `devices-ended` are appended only when the `--only` filter names them; the `page` scenario falls back to `notes/chioggia` when the loaded news is empty), the Keychain loader in `fkLoadLiveKey` (`--key-file` precedence; otherwise Keychain for the URL; clear `noSavedSignIn`/`savedSignInFor` errors), QA kill hook scenario (no C ABI; drives the UniFFI-backed store). |
| `Theme.swift` | `FKAppearance`; round 19: `FKP` (16 colours + scrim/shadow alpha) from `FKGenerated.palette*`/`*Alpha`, `FKMetrics` from `FKGenerated.metrics` (existing names kept: sidePadding 18, cardRadius 16, controlRadius 12, minTarget 44, cardGap 12, headerGap 10, cardPadding 14, screenStart 8, sectionGap 28, screenWidth 390, screenHeight 844, topBarHeight 46, tabBarHeight 62, rowInset 14), `FKMotion` from `FKGenerated.motion`, and the typed `FKType` (32 roles via `FKFont`: size, weight map 400/500/600/700, tracking, lineHeight, family mono, tnum → `Font`). `Color(hex:)` + `fkHex` (gallery). Values identical to round 18 (zero visual change). |
| `GeneratedTokens.swift` | GENERATED from `mobile/design/tokens.json` by `node mobile/harness/design-tokens.mjs`; do not edit. Palette light/dark, scrim/shadow alpha, metrics (spacing.*, radius.*, size.*, platform.swift.*), motion, 32 type roles. Checked in sync by `design-tokens.mjs --check` (and the design-system gate). |
| `GalleryScreen.swift` | Round 19 design-system gallery (CLI only: `--gallery DIR` / `run.sh gallery DIR`): `FKDesignGallery` pages (tokens 5 / controls 3 / patterns 5, light+dark = 26 PNGs) built from the real kit components + FKP / FKType / FKMetrics; rendered via off-screen NSHostingView + cacheDisplay. Not reachable from `FKRootView`; never in app snapshots or the baseline. |
| `UiTree.swift` | Round 20: tolerant Codable decoder for the Rust UiTree golden shape (`UiTree`, `UiNode` flexible kind+optional fields, `UiAction`/`UiParam`, chip/trailing/button/iconButton/keyPill/emptyState/banner/dayStrip/field/propertyList/statGrid/a11y/overlay/tabbar structs; `fkDecodeUiTree`). Unknown fields ignored; `renderer: "legacy"` trees fall back to the legacy view. |
| `UiRenderer.swift` | Round 20: `FKUiTreeScreen(store:p:tree:onAction:)` renders a UiTree with the real kit — FKTopBar + back/action icon buttons, tree banner, FKToolPill row, heading/text/dayStrip/section/card/row(waiting via FKWaitingRow; task/news via FKTaskRow/FKNewsRow; settings/info quiet rows; composed device/key cards with FKKeyPill + small-danger FKButton)/divider/chip/button/iconButton/emptyState/keyPill/propertyList/statGrid, FKTabBar with tree selected/badge; tree a11y labels/hints; overlay ignored (shell-native). |
| `UiTreeSmoke.swift` | Round 20: `--ui-tree-smoke` headless live proof (fresh lab): initial Today tree, tab/openDevices/back/tab actions, requestEndKey → native dialog → cancel, refresh → refreshAsync listener wake, and with `--kill-server-pid` the async-refresh error state + tree warn banner. 19 checks, exit 0 iff ok. |
| `WebShell.swift` | Round 21 **web-app shell** (`--web`): origin normalisation + key loading (`--key-file` wins; else a Keychain entry saved for this origin; unreadable/empty key file → native error); native sign-in `fkWebSignIn` (ephemeral URLSession, **no redirect following**, `Origin`/`Accept`/form `key=…`, reads `303` `Location` + `Set-Cookie`, `HTTPCookie` name/value/path/domain/expires/secure/httpOnly; key never logged); `FKWebController` (WKWebView, default shared cookie store, JS on, `underPageBackgroundColor`/appearance; navigation policy: same-origin allowed, cross-origin and `target=_blank`/`window.open` → `NSWorkspace.open` + cancel; `didFail`/`didFailProvisional` → native error, cancelled ignored; loading overlay on the first load only); `FKWebHost` (webView + SwiftUI overlay: `FKWebLoadingView` spinner, `FKWebErrorView` title/message/origin + `FKButton` Retry and Open sign-in page); `fkWebInstallMenu` (Reload ⌘R, Back ⌘[, Quit ⌘Q, Edit cut/copy/paste/select all) + `FKWebMenuTarget`; `FKWebAppDelegate` (390×844 window, Esc → back in web history else leave, `--gui-smoke` JSON probe); `fkRunWebGUI`; `fkRunWebSnapshots` (WKWebView `takeSnapshot` — scenario-outer so Today light+dark are back-to-back, `web-signin` on a non-persistent store with no key, signed-in `web-today`/`web-page`/`web-search` on the default store, native error view for a bad key/unreachable server, sign-in only when no key; JSON report); read-only JS probe (href/path/title/ready/nodes/signInForm/editor/find/dark/bodyBg/text — never injects the key or cookie). |
| `Icons.swift` | Native vector icon family (Canvas), incl. `lock` for signed-out / This device, `key` (bow, shaft, two teeth) for Other keys cards, `search` (magnifier), `journal` (history clock), `graph` (tree), `members` (group) and `trust` (shield with a check) for the Today entries; unknown falls back to `page`. |
| `Components.swift` | Press style, card (round 18: `side` fill + 1px `line` + radius 16, no shadow), chips (`FKTag` optional `fill` tint), icon tile, buttons (optional `a11yLabel` override, `radius`/`fontSize` for the 38 pt danger End; secondary `side` + line), topbar, tab bar, rows (min 56, tile 36/r10, title 16/600, summary 14.5, meta 12.5, trailing chip + 14 pt chevron; `FKHairline` `trailing` inset), section header (17.5/700 tracking −0.2, count chip in the trailing slot after a Spacer; long titles wrap), topbar (18 pt margin; pushed Back slot compensated −6 pt), list rows (`FKListButton`: optional `a11yHint`), property list, toast, empty state, settings rows. Round 19: `FKToolPill` (extracted from TodayScreen), role-aware `FKButton` label font and `FKType` adoption. Round 20: `FKKeyPill` (shared monospaced key pill), `FKTabBar` optional `selectedOverride`/`badgeOverride` (legacy default literal unchanged), `FKToolPill` (round 19). |
| `TodayScreen.swift`, `InboxScreen.swift`, `ReviewScreen.swift`, `PageScreen.swift`, `CaptureScreen.swift`, `SettingsScreen.swift` | The six screens (live banner slot, live Settings/workspace/caveat, `demo.note` footnote; `PageScreen` adds live-only thread cards + Add a comment while the fixture flat list is untouched, the live-only `Edit page` button after the author/updated + approved lines and before the summary/body, and the live-only read-only `History (N)` section after the comments when `page.history` is non-empty — `Version N` / `Versions A–B`, `Current` chip, `by · when · from folder` meta, static 44 pt rows with hairlines, `fkVersionLabel`/`fkHistoryMeta`/`fkHistoryRowLabel` helpers; `TodayScreen` shows the live-ready horizontally scrolling tool pills Search, Journal, Graph, Members, Trust under the title-only topbar (order Search → Journal → Graph → Members → Trust; 36 high / 44 hit; fixture Today and not-ready states have none), and the live-only `All tasks` row under “Your day” (after the task rows or the empty copy; ready only) that dispatches `openTasks`; round 18 cards, section headers, rows and buttons are shared by all six). |
| `RootView.swift` | Shell switch incl. live blocking states + Search + Journal + Graph + Members + Trust + Tasks + Task + Edit + Devices, persistent tab bar (kept on pushed live routes, as on Trust/Page), toast placement (the editor adds 69 for its pinned Save bar, like Capture), live reason/thread composer overlays, shell disabled/hit-testing off/accessibility-hidden while a sheet is open, composer + Search + Journal + Graph + Members + Trust + Tasks + Task + Edit + Devices announcements (the editor: `Edit page. Based on version N.`; Devices: `Devices. N keys.`; and the board-reload count), Search field sync on screen change, native alerts (incl. the end-key confirm), Reduce Motion. Round 20: Tree routing for Today + Devices when `--ui-tree` (`FKUiTreeScreen` incl. its tab bar; legacy screens/tab bar otherwise); blocking screens, alerts, sheets and toasts unchanged. |
| `SearchScreen.swift` | Live-only Search screen: topbar Back + `Search`, `Search pages` field (`Words to find`, Return submits) + primary Search button, status copy (`Type a word.` / no-hit copy / `N page(s)` / `The best N of M pages`), server-order result rows (`Open <title>`, line hidden when empty/equal to title, `by · when`), `fkSearchStatusText` shared with the announcement. |
| `JournalScreen.swift` | Live-only Journal screen: topbar Back + `Journal`, subtitle `Everything that happened, the newest first`, consecutive `day` groups (`fkJournalDayGroups`), sentence + `when` rows (44 pt; buttons only when `pageKey` is set, `Opens the page` hint; otherwise labelled text), `Nobody did anything yet.` empty copy, `fkJournalStatusText` shared with the announcements. |
| `GraphScreen.swift` | Live-only Graph screen: topbar Back + `Graph`, subtitle `Everything here, and how it ties together.`, **Things (N)** rows (title + kind/place/value/standing meta; buttons only for things with `pageKey`, `Opens the page` hint; other rows static labelled text), **Connections (M)** rows (core `sentence` verbatim, static), `Nothing here yet.` empty copy; `fkGraphKindLabel`/`fkGraphStandingLabel`/`fkGraphThingMeta`/`fkGraphThingRowLabel`/`fkGraphStatusText` helpers shared with the smoke and announcements. |
| `MembersScreen.swift` | Live-only Members screen: topbar Back + `Members`, subtitle `Everyone in the space, what they may do here, and what they do now.`, a read-only list in core order (people then agents) with `name` + `you` tag + meta (kind · may · agent standing: Let go / Away since heard / Away / Here, nothing to do; no standing for people), `Nobody is here yet.` empty copy; `fkMemberKindLabel`/`fkMemberStandingText`/`fkMemberMeta`/`fkMemberRowLabel`/`fkMembersStatusText` helpers shared with the smoke and announcements. |
| `TasksScreen.swift` | Live-only Tasks list: topbar Back + `Tasks`, `Tasks` heading, subtitle `All tasks of all pages`, count line `{n} task`/`{n} tasks`/`No tasks` (server `total`), one `FKSectionHeader` group per board group (`You` first, others by name, `Nobody yet` last), 44 pt button rows (title, stage chip with `fkTaskWhereTone`, soft meta `asked by … · on … · until … · made … and N more`, soft chevron, hint `Opens the task`, label via `fkTaskRowLabel`), `Nobody asked for anything yet.` empty copy, `Not all tasks are shown.` when `more`; `fkTaskWhereTone`/`fkTaskRowMetaParts`/`fkTaskRowMeta`/`fkTaskRowLabel`/`fkTaskCountText`/`fkTasksStatusText` helpers shared with the smoke and announcements. |
| `TaskScreen.swift` | Live-only Task detail: topbar Back + `Task`, stage chip, large title, `For … · asked by …, when` meta + optional `On …`/`Until …` second meta, goal paragraphs split on blank lines, then only non-empty sections — `What happened (N)` (step rows: action, `by … · when`, words; static label via `fkTaskStepLabel`), `What came out of it (N)`, `Needs a yes (N)`, `Waits for (N)`, `Missing results (N)` (static ref titles) and `Note`; all rows static (no links/actions). `fkTaskDetailMeta`/`fkTaskDetailSecondMeta`/`fkTaskStepMeta`/`fkTaskStepLabel`/`fkTaskParagraphs` helpers shared with the smoke. |
| `TrustScreen.swift` | Live-only Trust screen: topbar Back + `Trust`, subtitle `Who may say yes, the policies that hold, and what always needs a person.`, four read-only sections — Who may say yes (approvers joined / `Nobody may say yes yet.`), Policies (N) (title + `standsLabel · by … · for everyone/for … · when`, `and N more` when `more > 0`, `No policy holds now.`), Waiting for a yes (N) (title + sentence + when, `Nothing waits for a yes.`), Rules (N) (rules grouped by consecutive `about`: `aboutName` heading + `aboutSays`, then static `sentence` rows; `Nothing always needs a person.`) — plus `fkTrustApproversText`/`fkTrustPolicyMeta`/`fkTrustPolicyRowLabel`/`fkTrustWaitingRowLabel`/`fkTrustRuleGroups`/`fkTrustStatusText` helpers shared with the smoke and announcements. |
| `EditScreen.swift` | Live-only Page editor (`FKEditScreen`): topbar Back + `Edit page` (heading), `Based on version {N}` (`fkEditBasedOnText`), `Title` field + `Body (Markdown)` multiline editor (Capture style, 240 pt tall, placeholder `Write the page in Markdown.`), helper `The body is Markdown. Every save keeps an older version.`, reserved `Add a title to save.` helper, pinned `Save page` button (disabled while the trimmed title is empty; hint); the fields bind to the store draft (`editTitle`/`editBody`) and Save dispatches `saveEdit(title:body:)`; Back cancels; defensive empty state `The editor is not open`; `fkEditAnnouncement`/`fkEditTrimmedTitle` helpers. |
| `DevicesScreen.swift` | Live-only Devices & keys sub-screen (`FKDevicesScreen`): topbar Back + `Devices`; quiet `N keys` caption; **This device** card (teal lock tile 40/r12; name 17/600; `sel`-tint `This device` chip; role 13.5; monospaced `Key {id}` pill; soft `made/ends/ended` meta; helper note with lock icon; hairline; quiet `Sign out on this device` row 46 pt → `requestSignOut()` confirm; no End for this device); **Other keys (N)** cards (grey `key` tile 36; name/role; `Key {id}` pill; soft meta; active → red-tint small danger `End` button 38/r10 → `requestEndKey` confirm → `endKey(id)`; ended → grey `Ended` chip + soft text, no button; `No other keys.` in a quiet card); static labelled nodes per key row; `.fixedSize` wrapping; empty state `No devices to show`; `fkDeviceRowLabel`/`fkDeviceKeyMeta`/`fkDevicesStatusText` helpers. Round 20: `keyPill` now returns `FKKeyPill` (same pixels). |
| `FKKeychain.swift` | Keychain saved sign-in (`FKKeychain`): generic password, service `dev.factkeep.mobile.live`, account `device`, JSON `{address, key}`; `save` (SecItemUpdate/SecItemAdd), `load` (SecItemCopyMatching), `clear` (SecItemDelete), `describe(OSStatus)`; key never logged or put in state. |
| `run.sh` | Builds one UniFFI-linked binary (generated Swift in place + UniFFI staticlib) and runs `build`, `run`, `smoke`, `snapshot`, `gallery`, `gui-smoke`, `build-live`, `live`, `live-smoke`, `live-thread-smoke`, `live-search-smoke`, `live-journal-smoke`, `live-graph-smoke`, `live-members-smoke`, `live-trust-smoke`, `live-history-smoke`, `live-tasks-smoke`, `live-edit-smoke`, `live-devices-smoke`, `live-snapshot`, `live-gui-smoke`; `live URL KEYFILE [appearance] [--remember]` passes `--remember` through; rebuilds the UniFFI staticlib when `mobile/core/src`, `mobile/live/src` or `mobile/uniffi/src` are newer (round 12), so a host cannot link an old core. Round 20: `ui-tree-smoke URL KEYFILE [--kill-server-pid PID]` passthrough.  Round 21 adds `-framework WebKit` to the link flags and the `web URL [KEYFILE] [appearance] [--remember]`, `web-snapshot DIR URL [KEYFILE] [--remember]` and `web-gui-smoke URL [KEYFILE] [seconds]` cases. |

**Lead round-13 verification (final 32,100,112-byte binary, fresh labs).** The lead independently re-ran `--live-tasks-smoke` **11/11** on fresh 4789 (empty board → 3 seeded tasks → groups You/writer/Nobody yet → detail → Back → Today → server truth), plus search 13/13, thread 17/17, members 10/10, trust 10/10 and live 11/11 on 4789, graph 15/15 (4810) and journal 13/13 (4811); fresh `live-snapshot` 44 PNGs / 22 scenarios → 0 drift against the 91-entry baseline (max Hamming 8 on `today-*`), baseline reviewed and re-recorded to **93 entries**; seeded list/detail evidence in `mobile/out/mvp-live-tasks/`; combined record `mobile/out/mvp-live-tasks/R13-TASKS.md`. The Android lead re-walk is in `mobile/out/android/r13-live-tasks/R13-LIVE-TASKS.md`.

**Lead round-14 verification (final 32,415,968-byte binary, fresh labs).** The lead independently re-ran `--live-edit-smoke` **14/14** on fresh 4840 (open → editor → empty title → save → History (2) → refresh no-op → writer edit v3 → stale conflict keeps the draft → Back → newest → cancel → server truth), plus thread 17/17, members 10/10, trust 10/10 and live 11/11 on 4840, graph 15/15 (4842), journal 13/13 (4843), tasks 11/11 (4844) and search 13/13 (4844 — the edit smoke mutates Chioggia, so search/tasks must run on a fresh lab); fresh `live-snapshot` 46 PNGs / 23 scenarios → 5 dark page-family entries at Hamming 10 (over the 8 tolerance; reviewed) + light 4–5 + new `edit-*`; baseline re-recorded to **95 entries**; seeded editor/saved/conflict evidence in `mobile/out/mvp-live-edit/`; combined record `mobile/out/mvp-live-edit/R14-EDIT.md`. The Android lead re-walk is in `mobile/out/android/r14-live-edit/R14-LIVE-EDIT.md`.

**Lead round-17 verification (final 32,979,296-byte binary, fresh lab 4870).** The lead independently re-ran `--live-devices-smoke` on a fresh lab: exit 0, **10/11 green + `keychainRoundTrip` environment-blocked** (`SecItemAdd` → OSStatus 100001 UNIX[Operation not permitted]); the lead also re-ran the regressions on fresh labs (search 13/13, thread 17/17, members 10/10, trust 10/10, live 11/11), ran a fresh 24-scenario / 48-PNG snapshot, and re-recorded the baseline **95 → 97** after reviewing drift: `devices-light`/`devices-dark` new; `settings-light` 1 / `settings-dark` 3 (the new `Devices & keys` row and Sign out subline); `today-light` 2 / `today-dark` 3 (time-of-day greeting only — recorded morning, run afternoon). Not proven: Keychain save/read/clear and the saved-sign-in-without-`--key-file` ready path (environment-blocked); the error paths are exercised (`--remember` warns; saved `--live` fails with a clear message). No VoiceOver, 200% text or physical-device walk.
**Lead round-18 verification (final 33,831,088-byte binary, fresh labs 4890/4891).** The lead re-ran on fresh labs: fixture `--snapshot` 26 PNGs and live `--live-snapshot` 24 scenarios = 48 PNGs into `mobile/out/mvp-shots` / `mobile/out/mvp-live-shots`; `--live-smoke` **11/11**; `--live-devices-smoke` **10/11 + keychainRoundTrip environment-blocked** (OSStatus 100001, unchanged); `mobile/mvp/smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** (27 Swift files; 45 labels / 14 header traits / 14 hidden / 16 hints); spec gates 238/238. Card extents measured after the `.scrollIndicators(.never)` fix: 36..743 px = 18..371.5 pt on Today/Settings/Page/Inbox/Devices (before: 36..709 = 354.5 pt on Today/Settings/fixture Page from the legacy-scroller gutter). The baseline was re-recorded after review (97 entries; 14 fixture + 17 live-host beyond tolerance; 72 entries changed; Android groups untouched) and `check-snapshots` is **PASS 97/97**. Independent design review: **PASS after fixes, no blockers**; Swift Today/Inbox now read finished. Not proven: 200%/Dynamic Type, VoiceOver, physical device, iOS.
**Lead round-19 verification (final 36,655,008-byte binary, 29 Swift files, 20:00).** The lead verified: `design-tokens --check` in sync; `design-system-gate` **7/7 PASS** (tokens schema, contrast min 4.95:1, generated sync, theme wiring/no raw colours, 24-block inventory, 94 gallery PNGs incl. 26 from Swift, handbook); `mobile/core` **47 lib + 5 integration (52)** tests; `mobile/live` **113/113**; `check-snapshots` **97/97 with 0 drift and the baseline NOT re-recorded** (the token adoption + `FKToolPill` extraction are pixel-neutral); `mobile/mvp/smoke.sh` **20 pass / 0 fail / 4 not run / 1 pending** (29 Swift files, 45 a11y labels / 14 header traits / 14 hidden / 16 hints); spec gates **238/238**; `cargo xtask check` **14/14**; Android **132/132 JVM** + 4/4 UI; gallery `--gallery` re-rendered on the final binary (26 PNGs, min ink 4,074). Not proven: Swift Dynamic Type (fixed fonts; `FKType` covers 124/157 font sites = 79%, 33 explicit one-offs; role/code mismatches recorded in [R19-DESIGN-SYSTEM.md](../../../out/design-system/R19-DESIGN-SYSTEM.md)); VoiceOver, physical device, iOS; gallery pages are static 390×844 blocks.
**Lead round-20/21 verification (final 39,652,720-byte binary, 33 Swift files).** Round 20 (walking skeleton): additive FFI (`uiJson`/`revision`/`setListener`/`refreshAsync`; 18 UniFFI tests), `--ui-tree` renderer for Today + Devices **pixel-identical** to legacy (0 changed px across Today fixture/live, Devices ready/ended), `--ui-tree-smoke` **19/19** with listener + `refreshAsync` worker (rev 4→5 ready; lab stopped → rev 5→6 offline warn banner); native `--snapshot` 26 + fresh-lab `--live-snapshot` 48 unchanged; baseline **97/97, 0 drift**; 40 evidence PNGs in `mobile/out/architecture/r20/swift/`. Round 21 (owner: web mobile): `--web URL [KEYFILE]` **WKWebView 390×844 shell** — native URLSession sign-in (no redirects; key never in argv/logs/JS) → `WKHTTPCookieStore` → `/today`; no-key → server sign-in page; bad key/unreachable → native error with Retry/Open sign-in page; external links → system browser; dark follows appearance; **10 snapshots** (sign-in, web Today, Page with Tiptap `.ProseMirror`, Search, error × light/dark) + 26 checks in `mobile/out/architecture/r21-web/swift/`; GUI smoke ok (probe `/today` nodes 102, dark true); `--remember` Keychain refused OSStatus 100001 (non-fatal; `--key-file` used). Gates: `--smoke` 12/12, `--gui-smoke`, `check-snapshots` 97/97, `smoke.sh` **20/0/4/1** (55 labels/17 header traits/16 hidden/21 hints), spec 238/238, `cargo xtask check` 14/14. Not proven: iOS build (macOS host is the proxy), Keychain round-trip, live click tests for external links/menu/Esc, Tiptap editing on macOS, push/share, 200%/VoiceOver.
## Verification summary

- **Round 21 (task-71, final binary)**: `--web` WKWebView web-app shell — native sign-in
  (303 → `/today` cookie in `WKHTTPCookieStore`), 8 web PNGs at 390×844
  (sign-in/Today/Page with Tiptap editor/Search × light+dark), dark verified (probes +
  bodyBg), bad-key/no-key/unreachable paths, GUI smoke ready 390×844, `--remember`
  Keychain env-blocked (non-fatal); native unchanged: `--smoke` 12/12, `--gui-smoke`,
  `--snapshot` 26, fresh `--live-snapshot` 48, `check-snapshots` **PASS 97/97, 0 drift**,
  `smoke.sh` **20/0/4/1**, `spec-gates` 238/238 & 244/244; `cargo xtask check` 13 ok /
  1 fail (`private` = Android Gradle build artifacts only). 33 Swift files; binary
  **39,652,720 bytes** (21:03). Details/gaps: `mobile/out/architecture/r21-web/swift/NOTES.md`.
- **Round 20 (task-69, final binary)**: `--ui-tree` (default off) renders Today + Devices
  from the Rust UiTree; `--ui-tree-smoke` 19/19 (listener + refreshAsync + error path);
  parity **PIXEL-IDENTICAL** (Today fixture/live, Devices live ready/ended, light+dark; 0 px);
  `check-snapshots` **PASS 97/97, 0 drift** (baseline untouched); 32 Swift files; binary
  **39,386,992 bytes** (20:48); `--smoke` 12/12; `--gui-smoke` and `--ui-tree --gui-smoke`
  exit 0; `--snapshot` 26 PNGs; fresh 4880 `--live-snapshot` 48 PNGs; `smoke.sh` **20 PASS /
  0 FAIL / 4 NOT RUN / 1 PENDING**; `spec-gates` PASS 238/238, 244/244; `cargo xtask check`
  exit 0. Details/gaps: `mobile/out/architecture/r20/swift/NOTES.md`.
- **Round 19 (task-63, final binary)**: generated tokens in sync (`design-tokens.mjs --check`
  exit 0: GeneratedTokens.swift + GeneratedTokens.kt); `--gallery` / `run.sh gallery` → 26
  PNGs (13 pages × light/dark) in `mobile/out/design-system/swift/`, min ink 4,074; 29 Swift
  files; binary **36,655,008 bytes** (20:00); `--smoke` 12/12; `--gui-smoke` exit 0
  (390×844); fixture `--snapshot` 26 PNGs (min ink 2,531); fresh 4880 `--live-snapshot` 48
  PNGs (`ok: true`, min ink 1,094); **`check-snapshots` PASS 97/97, 0 drift** (baseline
  untouched); `smoke.sh` **20 PASS / 0 FAIL / 4 NOT RUN / 1 PENDING** (45 labels / 14 header
  traits / 14 hidden / 16 hints unchanged); `spec-gates` PASS 238/238, 244/244. FKType:
  124/157 font sites converted (27 roles; 33 custom left explicit); details + role
  mismatches in `mobile/out/design-system/swift/NOTES.md`.
- **Fixture + live (round 18 / task-60, final binary)**: `mobile/mvp/smoke.sh` **20 PASS /
  0 FAIL / 4 NOT RUN / 1 PENDING**; host gates: `host-source` 27 Swift files / 45
  accessibilityLabel sites; `host-a11y-static` 45 labels, 14 header traits, 14 hidden
  decorative icons, 16 hints; `host-binary` (33,831,088 bytes, current);
  `snapshot-scenarios` (26 PNGs, ink 2,531..15,215); `docs`; etc. Fixture `--smoke`
  12/12; `--gui-smoke` exit 0 (390×844); `--snapshot` 26 non-blank PNGs (min ink 2,531);
  binary **33,831,088 bytes** (UniFFI-linked; rebuilt 19:04, 19:06, 19:10, 19:19 and
  19:31 — final — with the round-18 design pass and its follow-ups; the UniFFI staticlib
  was already fresh and generated Swift unchanged);
  newer than sources + generated UniFFI Swift + UniFFI staticlib. Live smokes on fresh
  labs: live 11/11, search 13/13, thread 17/17, members 10/10, trust 10/10, devices 10/11
  + `keychainRoundTrip` environment-blocked, graph 15/15, tasks 11/11, edit 14/14,
  journal 13/13; full live-snapshot on fresh 4880: 24 scenarios = 48 PNGs (`ok: true`,
  min ink 1,094). The follow-up passes re-ran live 11/11 (fresh 4881), devices 10/11 +
  keychain blocked (fresh 4884) and the `devices-ended` render (fresh 4885); the M1/M2
  fixes put every card at 372 pt and keep long waiting titles/metas on one line. Spec
  gates: **PASS** (7 specs, 37 states, 238/238 anchors, 244/244 evidence files). Snapshot
  gate (`check-snapshots.mjs`, no `--record`): **FAIL, 31 problems — expected** until the
  lead re-records the baseline (14 fixture + 17 live-host drifted; baseline not edited
  here). Full details and evidence: the Round 18 block above
  and `mobile/out/design-r18/swift/NOTES.md`.
- **Fixture (task-58, final binary)**: `mobile/mvp/smoke.sh` — **19 PASS / 1 FAIL / 4 NOT
  RUN / 1 PENDING** at hand-off. Every host gate passes: `host-source` 27 Swift files /
  41 accessibilityLabel sites; `host-a11y-static` 41 labels, 15 header traits, 14 hidden
  decorative icons, 14 hints; `host-nav-static`; `host-binary` (32,979,296 bytes, current);
  `snapshot-scenarios` (26 PNGs, ink 2,362..14,852); `docs`; `abi-boundary`; `host-events`;
  `core-tests` 12/12; etc. The one failure is `fixture-only-clean`, and it is **not a host
  or task-58 file**: another session’s in-flight Android test
  `mobile/android/mvp/app/src/test/java/dev/factkeep/mobile/mvp/state/SignInCryptoTest.kt`
  (mtime 12:42) contains a `http://127.0.0.1:4864` literal. The host sources scan clean
  (0 remote URLs / 0 key patterns / 0 network APIs); no Android file was edited here.
  Fixture `--smoke` 12/12; `--gui-smoke` exit 0; `--snapshot` 26 non-blank PNGs (min ink
  2,362); binary **32,979,296 bytes** (UniFFI-linked; rebuilt 12:41–12:43 with Devices &
  keys + Keychain; the UniFFI staticlib at 12:36:37 from task-57’s `mobile/core` +
  `mobile/live` was fresh — 140,593,464 bytes, generated Swift unchanged), newer than
  sources + generated UniFFI Swift + UniFFI staticlib. Gate quotes: `host-source` — “27
  Swift file(s) under mobile/swift/Mvp; use generated UniFFI AppHandle + LiveApp
  (stateJson/dispatch/refuseWithReason/refresh) and no fk_app_*/fk_live_* C ABI calls;
  screens Today/Inbox/Review/Page/Capture/Settings; no @State macros; 41
  accessibilityLabel site(s)”; `host-binary` — “mobile/core/target/mvp/factkeep-mvp
  present (32979296 bytes; Mach-O 64-bit executable arm64); newer than sources +
  generated UniFFI Swift + UniFFI staticlib”; `host-a11y-static` — “41 accessibilityLabel
  sites; 15 header trait(s); 14 hidden decorative icon(s); 14 hint(s)”; `host-nav-static`
  — “FKTab = today,inbox,capture,settings; … Back/Escape covers item + page” (Search,
  Journal, Graph, Members, Trust, Tasks, Task, Edit and Devices are additional cases; live
  Page History is a display inside Page, not a screen); `abi-boundary` — “app/live C ABI
  retired … Android, SwiftUI and the UniFFI crate use AppHandle/LiveApp”;
  `fixture-only-clean` — the host sources scan clean; the gate’s only hit is the Android
  test file above. Snapshot gate (`node mobile/harness/check-snapshots.mjs`, no
  `--record`): **PASS**, 95 entries at hand-off, 0 problems, Swift fresh-render distance
  min 0 / max 0 / mean 0.00 over 26 scenarios; the fresh fixture PNGs match the committed
  QA renders (26/26). (95 = the lead’s recorded sets after task-54; task-58’s new `devices`
  pair and changed `settings` pair are for the lead to re-record: live-host 52 → 54,
  baseline 95 → 97.)
- **Live (round 6, final binary, 4702)**: `mobile/swift/Mvp/run.sh live-smoke
  http://127.0.0.1:4702 /tmp/fk-r6-swift-live/person.key` exit 0, **11/11** checks (same
  steps; `coreStateMatches` compares `LiveApp.stateJson()`); live `--gui-smoke 2` exit 0
  (`connectionStatus` ready, user Ana, workspace larkmoor, waiting 1, visible, 390×844);
  scripted GUI checks exit 0 for `signout-confirm` (4/4) and `refuse-modal` (5/5);
  `--live-thread-smoke` exit 0, **17/17** checks; live thread renders 6 PNG + 2 JSON in
  `mobile/out/mvp-live-threads/` (all non-blank, min ink 8,767). No new `--gui-action`
  was added. Round-5 live-shots evidence (bad-key 2 + dead-address 2 + refresh banner 2,
  full set 18) remains as recorded; `mobile/out/mvp-live-shots/` was not edited in
  task-29 and the lead regenerates/re-records the live-host baseline.
- **Live threads (task-29)**: `--live-thread-smoke` on `http://127.0.0.1:4702` exit 0,
  17/17 (modal tab blocked; Escape/Cancel without send; blank comment/reply blocked;
  `pageComment` → `Commented` + open thread; `threadReply` → `Replied` + `said` appended;
  `threadResolve` → `Resolved` + resolved-after-open order; `threadReopen` → `Opened
  again`; second comment resolved; final page open thread A + resolved thread B; server
  truth via a second `AppStore`). See the `--live-thread-smoke` section above and
  `mobile/out/mvp-live-threads/live-thread-smoke.json`.
- **Live (round 7, final binary, 4713)**: `mobile/swift/Mvp/run.sh live-smoke
  http://127.0.0.1:4713 /tmp/fk-r7-swift-live/person.key` exit 0, **11/11**; `run.sh
  live-search-smoke …` exit 0, **13/13**; `--live-thread-smoke` exit 0, **17/17**;
  `--gui-action signout-confirm` 4/4 and `refuse-modal` 5/5 exit 0; live `--gui-smoke 2`
  exit 0 (`connectionStatus` ready, Ana, larkmoor, waiting 1, 390×844); full live-snapshot
  17 scenarios × light/dark = **34 PNGs**, `ok: true`, min ink 2,418 (names: today, inbox,
  review, page, page-threads, comment-dialog, reply-dialog, search-empty, search-results,
  search-price, search-none, search-page, capture, settings, refuse-empty, refuse-reason,
  signed-out). Search evidence in `mobile/out/mvp-live-search/` (14 files: 12 PNG + 2
  JSON). `run.sh live-search-smoke` was exercised too (13/13). 4713 was reseeded to
  waiting 1 (handbook v2) after `live-smoke`, and a final search smoke + live gui check
  confirmed ready/waiting 1.
- **Live (round 8, final binary, 4724)**: `run.sh live-smoke http://127.0.0.1:4724 …` exit
  0, **11/11**; `--live-search-smoke` 13/13; `--live-thread-smoke` 17/17;
  `--live-journal-smoke` 13/13 on the fresh lab (wrapper `run.sh live-journal-smoke` also
  13/13 on a fresh 4726); `--gui-action signout-confirm` 4/4; `--gui-action refuse-modal`
  5/5 (one first-activation focus flake, then three clean reruns); live `--gui-smoke 2`
  exit 0 (ready, Ana, larkmoor, waiting 1, 390×844); full live-snapshot 18 scenarios =
  **36 PNGs**, `ok: true`, min ink 2,399 (the round-7 names plus `journal`). Evidence in
  `mobile/out/mvp-live-journal/` (11 files: 8 PNG + 3 JSON). 4724 was reseeded to waiting 1
  (handbook v3); a final live gui check confirmed ready/waiting 1.
- **Live (round 9, final binary, 4734)**: `--live-graph-smoke` 15/15 on a clean fresh lab
  (4736; the first run on 4734 exposed a missing full stop in the status text, fixed
  before the clean run); `run.sh live-graph-smoke` 15/15 on a fresh 4740;
  `--live-journal-smoke` 13/13 on a fresh 4738; `--live-search-smoke` 13/13;
  `--live-thread-smoke` 17/17; `run.sh live-smoke` 11/11; `--gui-action signout-confirm`
  4/4; `--gui-action refuse-modal` 5/5 (no flake this round); live `--gui-smoke 2` exit 0
  (ready, Ana, larkmoor, waiting 1, 390×844); full live-snapshot 19 scenarios = **38
  PNGs**, `ok: true`, min ink 2,399 (the round-8 names plus `graph`). Evidence in
  `mobile/out/mvp-live-graph/` (11 files: 8 PNG + 3 JSON). 4734 was reseeded to waiting 1
  (handbook v3); extra labs 4736/4738/4740 were stopped and removed.
- **Live (round 10, final binary, 4744)**: `--live-members-smoke` 10/10 (direct binary and
  `run.sh live-members-smoke`, read-only on the fresh lab); `--live-graph-smoke` 15/15 on
  fresh 4744; `--live-journal-smoke` 13/13 on fresh 4746; `--live-search-smoke` 13/13;
  `--live-thread-smoke` 17/17; `run.sh live-smoke` 11/11; `--gui-action signout-confirm`
  4/4; `--gui-action refuse-modal` 5/5 (no flake); live `--gui-smoke 2` exit 0 (ready,
  Ana, larkmoor, waiting 1, 390×844); full live-snapshot 20 scenarios = **40 PNGs**,
  `ok: true`, min ink 2,132 (the round-9 names plus `members`). Evidence in
  `mobile/out/mvp-live-members/` (6 files: 4 PNG + 2 JSON). 4744 was reseeded to waiting 1
  (handbook v3); 4746 stopped and removed; 4740 untouched.
- **Live members (task-41)**: `--live-members-smoke` on fresh `http://127.0.0.1:4744` exit
  0, 10/10 (`membersStartsNil`; `labelMapping` for kind labels, the `out`/quiet/else agent
  standing rules, meta and row labels; `statusText`; `openMembers` 2 rows Ana then writer,
  complete, all other routes null; `freshMembersMapped` incl. `you`, `stands team`,
  `place writes`, `byHand`, non-empty `heard`; `reloadOnMembers`; `crossClear`
  search→journal→graph→members each clearing the others; `backToToday` + `members: null`;
  server truth via a second `AppStore`). Renders: `today-*` (four icons) and `members-*`
  in `mobile/out/mvp-live-members/`, inspected light + dark. No new `--gui-action`.
- **Live (round 11, final binary, 4754)**: `--live-trust-smoke` 10/10 (direct binary and
  `run.sh live-trust-smoke`, read-only on the fresh lab); `--live-graph-smoke` 15/15 on
  fresh 4754; `--live-members-smoke` 10/10; `--live-journal-smoke` 13/13 on fresh 4756;
  `--live-search-smoke` 13/13; `--live-thread-smoke` 17/17; `run.sh live-smoke` 11/11;
  `--gui-action signout-confirm` 4/4; `--gui-action refuse-modal` 5/5 (no flake); live
  `--gui-smoke 2` exit 0 (ready, Ana, larkmoor, waiting 1, 390×844); full live-snapshot
  21 scenarios = **42 PNGs**, `ok: true`, min ink 2,132 (the round-10 names plus `trust`).
  Evidence in `mobile/out/mvp-live-trust/` (6 files: 4 PNG + 2 JSON). 4754 was reseeded to
  waiting 1 (handbook v3); 4756 stopped and removed; 4750 untouched.
- **Live trust (task-44)**: `--live-trust-smoke` on fresh `http://127.0.0.1:4754` exit 0,
  10/10 (`trustStartsNil`; `labelMapping` for approvers/policy meta/waiting label/about
  grouping; `statusText`; `openTrust` Ana + policies 0 + waiting 0 + more 0 + 36 rules;
  `freshTrustMapped` groups rules 7 / agents 3 / rights 9 / decided 6 / waits 11, names and
  says present, first and last sentences; `reloadOnTrust`; `crossClear`
  search→journal→graph→members→trust each clearing the others; `backToToday` + `trust:
  null`; server truth via a second `AppStore`). Renders: `today-*` (five icons) and
  `trust-*` in `mobile/out/mvp-live-trust/`, inspected light + dark. No new `--gui-action`.
- **Live (round 12, final binary, 4796/4798)**: `--live-history-smoke` 7/7 on fresh
  verified 4796 (direct binary; wrapper `run.sh live-history-smoke` also 7/7 on fresh
  verified 4798); `--live-trust-smoke` 10/10, `--live-members-smoke` 10/10 and
  `--live-graph-smoke` 15/15 on fresh verified 4798; `--live-journal-smoke` 13/13 on fresh
  4768; `--live-search-smoke` 13/13 on 4798; `--live-thread-smoke` 17/17 on fresh verified
  4797; `--live-smoke` 11/11; `--gui-action signout-confirm` 4/4; `--gui-action
  refuse-modal` 5/5; live `--gui-smoke 2` exit 0 (ready, Ana, larkmoor, waiting 1,
  390×844); full live-snapshot 21 scenarios = **42 PNGs**, `ok: true`, min ink 2,132.
  Evidence in `mobile/out/mvp-live-history/` (8 files: 4 PNG + 4 JSON). 4764 was reseeded
  to waiting 1 (handbook v2) and left for review (chioggia v2 by Ana); 4760 untouched;
  4766 was a port collision (see Round 12 above).
- **Live page history (task-47)**: `--live-history-smoke` on fresh `http://127.0.0.1:4796`
  exit 0, 7/7 (`liveConnectionReady`; `historyLabelMapping` — Version N / Versions A–B,
  meta parts and row labels; `freshHistory` — 1 line `{version:1, from:1, by:writer,
  current:true, folder:""}`, old body; `seedSecondVersion` — person edit exit 0,
  `notes/chioggia  version 2  written`; `refreshTwoLines` — 2 lines newest first
  `{version:2, from:2, by:Ana, current:true}` then `{version:1, from:1, by:writer,
  current:false}`, new body, connection ready; `backToToday` — today + page null;
  `serverTruth` — second `AppStore` matches the 2 lines and new body). Raw
  `/v1/page/versions`: `[(2,2), (1,1)]`, `complete: true`. Renders: `page-history-1-*`
  (History (1)) and `page-history-2-*` (History (2)) in `mobile/out/mvp-live-history/`,
  inspected (History (1) light; History (2) light and dark); min ink 5,696 fresh / 6,258
  seeded. No new `--gui-action`.
- **Live (round 13, final binary, 4785/4787)**: `--live-tasks-smoke` **11/11** on fresh
  verified `http://127.0.0.1:4785` (direct binary; wrapper `run.sh live-tasks-smoke` also
  **11/11** on fresh verified 4787 after the graph smoke, still an empty board);
  `--live-trust-smoke` 10/10, `--live-members-smoke` 10/10, `--live-search-smoke` 13/13
  and `--live-thread-smoke` 17/17 on the seeded 4784; `--live-graph-smoke` 15/15 on fresh
  4787; `--live-journal-smoke` 13/13 on fresh 4788; `--live-smoke` 11/11 on 4785;
  `--gui-action signout-confirm` 4/4; `--gui-action refuse-modal` 5/5; live
  `--gui-smoke 2` exit 0 (ready, Ana, larkmoor, waiting 1, 390×844 on 4784); full
  live-snapshot on fresh 4785: 22 scenarios = **44 PNGs**, `ok: true`, min ink 1,107
  (the round-12 names plus `tasks`; the populated `task` detail is filter-only and was
  rendered on the seeded 4784). Pre-record drift of the fresh default set vs the
  recorded 91-entry baseline: `today-light` **9** (ink 10,097 vs 10,002), `today-dark`
  **8** (ink 10,110 vs 10,002); `tasks-light` / `tasks-dark` new (ink 1,121 / 1,107);
  page family + `comment-dialog-light` 1–2 bits (lab age: relative `when` ticked from
  “just now” to “1 min ago”; a fresh 11:04 run had page at 5,696/5,778, identical);
  `settings-*` 1 bit (clock in Last sync); 29 entries identical. Evidence in
  `mobile/out/mvp-live-tasks/` (15 files: 8 PNG + 7 JSON/TXT). All labs were mine and
  verified, then stopped/removed (4782–4785, 4787, 4788); 4780 only read;
  4781/4786 untouched.
- **Live tasks (task-51)**: `--live-tasks-smoke` on fresh `http://127.0.0.1:4785` exit 0,
  **11/11** (`liveConnectionReady`; `taskLabelMapping` — stage tones, row meta/label
  variants, count text, detail meta/second meta, step labels, paragraph split;
  `openTasksEmpty` — Trust opened first then `openTasks`: screen `tasks`, tab unchanged,
  no toast, `task nil`, Trust and other routes cleared, `total 0`, no groups, `complete`,
  `more false`; `seedThreeTasks` — `factkeep assign` exit 0, three `asked for` lines;
  `boardThreeGroups` — groups `You`, `writer`, `Nobody yet` with `check-price`,
  `compare-offers`, `tidy-notes`; `total 3`, all `To do`, `askedBy You`, `pageTitle
  Chioggia` on compare-offers only; `openTaskDetail` — `Compare the two offers`, goal,
  `To do`, `forName writer`, `askedBy You`, non-empty `askedWhen`, `pageKey
  notes/chioggia`, `pageTitle Chioggia`, 1 step `started it` by `You`, board kept;
  `liveLabels` — live rows/detail match the real values; `backToTasks` — board kept, task
  nil; `backToToday` — `today`, `taskBoard nil`, `task nil`; `openTaskOnlyFromBoard` —
  from Today nothing changes; `serverTruth` — second `AppStore` matches groups/total,
  stable line fields and the detail). Server truth `/v1/tasks`: 3 lines in server order
  (`compare-offers`, `check-price`, `tidy-notes`), `total 3`, `complete true`;
  `/v1/task?task=…compare-offers`: `task {title, goal, for: agents/writer, asked_by:
  people/ana, page: notes/chioggia, state: open}` with step version 1. Renders (seeded
  4784): `tasks-*` (3 groups) and `task-*` (compare-offers detail), inspected light and
  dark; fresh 4785: `tasks-empty-*` and `today-*` (`All tasks` row). No new
  `--gui-action`.
- **Live (round 14, final binary, 4833/4834)**: `--live-edit-smoke` **14/14** on fresh
  verified `http://127.0.0.1:4833` (direct binary; after the trust/members/search/thread
  smokes on the same still-fresh page) and **14/14** via `run.sh live-edit-smoke` on fresh
  verified 4834; `--live-trust-smoke` 10/10, `--live-members-smoke` 10/10,
  `--live-search-smoke` 13/13, `--live-thread-smoke` 17/17 on 4833; `--live-graph-smoke`
  15/15 and `--live-tasks-smoke` 11/11 on fresh 4837; `--live-journal-smoke` 13/13 on
  fresh 4838; `--live-smoke` 11/11 on 4834; full live-snapshot on fresh 4832: 23
  scenarios = **46 PNGs**, `ok: true`, min ink 1,107; seeded `--only
  edit-saved,edit-conflict` on 4835: 4 PNGs, min ink 6,181. Pre-record drift of the fresh
  default set vs the recorded 93-entry baseline (live-host 50): `edit-light` / `edit-dark`
  new (ink 3,252 / 3,300); `page-light` 4 / `page-dark` 10 (ink 5,965 / 6,054 vs recorded
  5,696 / 5,778), `page-threads-*` 4/10, `reply-dialog-*` 4/10, `search-page-*` 4/10,
  `comment-dialog-light` 5 / `comment-dialog-dark` 10 — the new `Edit page` button; 34
  entries identical (incl. `today-*`, `tasks-*`, `settings-*`). Evidence in
  `mobile/out/mvp-live-edit/` (13 files: 6 PNG + 7 JSON/TXT). All labs were mine and
  verified, then stopped/removed (4831–4835, 4837, 4838); 4836 (not mine) untouched;
  4780 free; 4760–4812 / 4790–4794 not used.
- **Live page editor (task-54)**: `--live-edit-smoke` on fresh `http://127.0.0.1:4833`
  exit 0, 14/14 (`liveConnectionReady`; `editorLabels`; `openChioggia`; `editPage` — raw
  `# Chioggia` Markdown, title, version 1, page kept, draft initialised; `emptyTitle` —
  warn `A page needs a title.`, edit unchanged; `saveEdit` — title `Chioggia greens`, body
  `Markdown body from the phone.`, History [v2 Ana current, v1 writer], toast ok `Saved
  “Chioggia greens”`; `editPageAgain` — v2 with the saved raw Markdown;
  `refreshWhileEditing` — no-op; `writerEdit` — `artifact edit --saw 2 …` as writer exit
  0; `conflict` — stays edit, edit unchanged v2, warn `Someone else changed this page
  while you were editing. Nothing was saved.`, connection ready/error nil, cached page
  unchanged, losing draft kept, server still v3; `backToPage` — cached v2, draft cleared;
  `editPageNewest` — v3 raw writer Markdown, draft reset; `cancelEdit` — cached page;
  `serverTruth` — v3 title/body, History 3 lines [v3 writer current, v2 Ana, v1 writer]).
  Server truth `/v1/page?key=notes/chioggia`: version 3, title `Chioggia greens`, markdown
  `# Chioggia greens\n\nMarkdown body edited by writer.\n`; `/v1/page/versions`: [(3,3
  agent), (2,2 person), (1,1 agent)], complete. Renders: `edit-*` (fresh editor v1),
  `edit-saved-*` (Page after save: new title/body + History (2) v2 current + Saved toast),
  `edit-conflict-*` (editor with the losing draft in the fields + conflict toast, no
  banner) in `mobile/out/mvp-live-edit/`. No new `--gui-action`.
- **Live (round 17, final binary, 4861/4862)**: `--live-devices-smoke` exit 0, **10/11 green
  + `keychainRoundTrip` environment-blocked** on fresh verified `http://127.0.0.1:4861`
  (direct binary; `live-devices-smoke.json`) and the same via `run.sh live-devices-smoke`
  on fresh verified 4862; `--live-trust-smoke` 10/10 (4863, 4867), `--live-members-smoke`
  10/10 (fresh 4867; on 4863 it failed because ending the writer key legitimately removes
  writer from Members — 4/6), `--live-search-smoke` 13/13 and `--live-thread-smoke` 17/17
  (4863), `--live-smoke` 11/11 (4863), `--live-graph-smoke` 15/15, `--live-edit-smoke`
  14/14 and `--live-tasks-smoke` 11/11 on fresh 4866 (the tasks run there needed a still-
  fresh Chioggia — after the edit smoke renamed the page to “Chioggia greens” its
  `pageTitle` assertions failed; fresh 4868 gave 11/11), `--live-journal-smoke` 13/13 on
  fresh 4865. Full live-snapshot on fresh 4863: 24 scenarios = **48 PNGs** (`ok: true`,
  min ink 1,107); seeded `--only devices-ended` on 4863: 2 PNGs, min ink 5,633. Evidence
  in `mobile/out/mvp-live-devices/` (14 files: 4 PNG + 10 JSON/TXT). Labs: my verified
  4861, 4862, 4863, 4865, 4866, 4867, 4868 stopped and removed; **4864 was already the
  Android session’s lab** (`/tmp/fk-r17-android-live`) — my serve on it failed to bind,
  its seed requests were rejected, the three smokes against it reported
  `liveConnectionReady` false, and I did not kill or modify it; re-ran on fresh 4866.
- **Live devices & Keychain (task-58)**: `--live-devices-smoke` on fresh
  `http://127.0.0.1:4861` exit 0, **10/11 green + 1 blocked**
  (`liveConnectionReady`; `deviceLabels` — row/meta/count helpers; `goToSettings`;
  `openDevices` — 2 keys, Ana (you, manage, active, made `just now`) then writer (work, not
  you, active), `yours` = Ana’s id, complete; `backToSettings` — settings, devices nil;
  `openDevicesReload` — same 2 keys, this device first; `endOtherKey` — stays devices, ok
  toast `Ended “writer”`, list reloaded [Ana active, writer inactive with `ended`];
  `serverTruthEnded` — second AppStore sees writer ended; `selfEndRefusal` — direct
  `endKey(Ana id)`: stays devices, connection `invalid`, warn starting `Couldn't end that
  key: this is the key you are signed in with`, list kept, Ana active, writer ended;
  `keychainRoundTrip` — **blocked** OSStatus 100001; `signOutOnThisDevice` — connection
  `signedOut`, address kept, devices nil; Keychain save/clear skipped as blocked).
  `--remember` on 4862: process 1 (`--live URL --key-file PATH --remember --gui-smoke 2`)
  exit 0, ready JSON, stderr Keychain-save refused (non-fatal); process 2 (`--live URL
  --gui-smoke 2`, no key file) exit 1, `No saved sign-in for http://127.0.0.1:4862…`.
  Server truth `GET /v1/keys`: initial Ana (you, active) + writer (active); after writer
  `ended_at` set, Ana active. Renders: `devices-{light,dark}.png` (fresh: This device Ana +
  Other keys (1) writer with End), `devices-ended-{light,dark}.png` (writer with Ended
  chip, no button), ink 5,052/5,062 and 5,634/5,633. No new `--gui-action`.
- **Live graph (task-38)**: `--live-graph-smoke` on fresh `http://127.0.0.1:4736` exit 0,
  15/15 (`graphStartsNil`; `labelMapping` for all six kinds/four standings/meta/row
  labels; `openGraph` 5 things/3 lines; `freshThingsMapped`; `freshLinesMapped`;
  `onlyPageThingsTappable`; `statusText`; `openPageThing` handbook/how-we-work; `backToGraph`
  same graph; `approveWaiting`; `openGraphAfterApprove` handbook `approved` + 4 lines incl.
  `How we work here was approved by Ana`; `reloadOnGraph`; `backToToday` + `graph: null`;
  server truth via a second `AppStore`). Renders: `today-*`, `page-*` (Chioggia),
  `graph-*` (5/3), `graph-after-approve-*` (5/4) in `mobile/out/mvp-live-graph/`,
  inspected light + dark. No new `--gui-action`.
- **Live journal (task-35)**: `--live-journal-smoke` on fresh `http://127.0.0.1:4724` exit
  0, 13/13 (`journalStartsNil`; `dayGrouping`; `openJournal` 3 fresh rows all Today with
  mapped pageKey/by/act/title/when/unique ids; the value row warns `That page has no
  readable text.` and stays; the Chioggia row opens `notes/chioggia`; Back → the same
  rows; approve → waiting 0/approved 1; `openJournal` → 4 rows with `You approved How we
  work here` first; reload on the Journal keeps 4; Back → today + `journal: null`; server
  truth via a second `AppStore`). Renders: `today-*`, `journal-*` (fresh 3 rows),
  `page-*` (Chioggia), `journal-after-approve-*` (4 rows) in
  `mobile/out/mvp-live-journal/`, inspected light + dark. No new `--gui-action`.
- **Live search (task-32)**: `--live-search-smoke` on `http://127.0.0.1:4713` exit 0,
  13/13 (`openSearch` empty state/tab; blank blocked; `find chioggia` → 1 result
  `notes/chioggia` title `Chioggia` + when; `find price` → the price line; open result →
  page; Back → search with the same results and field synced to `price`; `find zzzz` →
  empty/total 0; blank keeps the previous search; Back → today + `search: null`; server
  truth via a second `AppStore`). Renders: `today-{light,dark}`, `search-empty-*`,
  `search-results-*`, `search-price-*`, `search-none-*`, `search-page-*` in
  `mobile/out/mvp-live-search/` (min ink 4,249), inspected in light and dark. No new
  `--gui-action` was added.
- **Live page comments (round 5)**: after the comments slice landed in `mobile/live`, the host
  was rebuilt on the new UniFFI library (27,201,312 B, 07:32). Against a fresh lab on 4691:
  `live-snapshot` 24 PNGs regenerated into `mobile/out/mvp-live-shots/` (snapshot gate 67
  entries, Hamming 0) and `live-smoke` 11/11; with seeded threads on `notes/chioggia`, the
  live Page renders **Comments (3)** — open thread then resolved thread
  (`mobile/out/mvp-live-comments/page-{light,dark}.png`; see
  `mobile/out/android/r5-live-comments/R5-LIVE-COMMENTS.md`). Read-only.
- **Error mapping**: bad key → `FkError.Live(kind: signedOut, code: no_key)` → synthesized
  connection state → blocking signed-out screen (render checked); dead address →
  `FkError.Live(kind: offline, retryable: true)` → synthesized state → first-load error
  screen with Retry (render checked). Retry after a failed first load re-attempts
  `LiveApp(...)`; that reconnect path is covered by source, not separately scripted.
- **Lab C ABI retired (round 5)**: the Swift host contains zero `fk_app_*`/`fk_live_*`
  calls (the `host-source` gate fails on any). The hand-written app/live C ABI was then
  removed from `mobile/core/src/app.rs`, `mobile/live/src/lib.rs` and
  `mobile/core/include/factkeep_mobile.h`; only the Today-lab `fk_today_view` /
  `fk_string_free` remain (not linked by any app). The old `core-abi` gate was replaced by
  `abi-boundary`, which proves the retired symbols are absent from sources, header and
  staticlib and that both shells + the UniFFI crate use `AppHandle`/`LiveApp`. Historical
  mentions in `mobile/design/mvp.md` / `docs/research/mobile/mvp-review.md` describe the
  earlier lab and are kept as a record.
- **Not run**: iOS/Android builds (Android evidence is separate), devices/simulators,
  public HTTPS, Keychain, push, VoiceOver/TalkBack walks, Dynamic Type, gestures/haptics,
  performance. Human review PENDING.

Scope for task-24: `mobile/swift/Mvp/` only, plus the lead-authorized minimal edits to
`mobile/mvp/run.sh`, `mobile/mvp/README.md` and `mobile/harness/mvp-gates.mjs`, and
refreshed git-ignored evidence under `mobile/out/mvp-live-shots/`. `mobile/mvp/smoke.sh`
was unchanged (it contained no false C ABI claim). `mobile/core`, `mobile/live`,
`mobile/uniffi`, `mobile/android` and root docs were not edited.

Scope for task-29: `mobile/swift/Mvp/` only (AppStore, Models, Components, ReasonEditor,
PageScreen, RootView, LiveUI, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-threads/` evidence directory (8 files). `mobile/live`, `mobile/core`,
`mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The lead regenerates `mobile/out/mvp-live-shots/` and the live-host baseline
after this change (the live Page gains Add a comment).

Scope for task-32: `mobile/swift/Mvp/` only (new `SearchScreen.swift`; Models, Icons,
TodayScreen, RootView, AppStore, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-search/` evidence directory (14 files). `mobile/live`, `mobile/core`,
`mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The UniFFI staticlib was rebuilt read-only from the existing `mobile/live`
source (task-31) so the linked `LiveApp` includes `openSearch`/`find`. The lead regenerates
`mobile/out/mvp-live-shots/` and re-records the live-host baseline for the five new Search
scenarios (`search-empty`, `search-results`, `search-price`, `search-none`, `search-page`).

Scope for task-35: `mobile/swift/Mvp/` only (new `JournalScreen.swift`; Models, Icons,
TodayScreen, RootView, AppStore, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-journal/` evidence directory (11 files). `mobile/live`, `mobile/core`,
`mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The UniFFI staticlib was rebuilt read-only from the existing `mobile/live`
source (task-34) so the linked `LiveApp` includes `openJournal`. The lead regenerates
`mobile/out/mvp-live-shots/` and re-records the live-host baseline for the new `journal`
scenario (`journal-light.png` / `journal-dark.png`).

Scope for task-38: `mobile/swift/Mvp/` only (new `GraphScreen.swift`; Models, Icons,
TodayScreen, RootView, AppStore, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-graph/` evidence directory (11 files). `mobile/live`, `mobile/core`,
`mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The UniFFI staticlib was rebuilt read-only from the existing `mobile/live`
source (task-37) so the linked `LiveApp` includes `openGraph`. The lead regenerates
`mobile/out/mvp-live-shots/` and re-records the live-host baseline for the new `graph`
scenario (`graph-light.png` / `graph-dark.png`).

Scope for task-41: `mobile/swift/Mvp/` only (new `MembersScreen.swift`; Models, Icons,
TodayScreen, RootView, AppStore, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-members/` evidence directory (6 files). `mobile/live`, `mobile/core`,
`mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The UniFFI staticlib was rebuilt read-only from the existing `mobile/live`
source (task-40) so the linked `LiveApp` includes `openMembers`. The lead regenerates
`mobile/out/mvp-live-shots/` and re-records the live-host baseline for the new `members`
scenario (`members-light.png` / `members-dark.png`).

Scope for task-44: `mobile/swift/Mvp/` only (new `TrustScreen.swift`; Models, Icons,
TodayScreen, RootView, AppStore, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-trust/` evidence directory (6 files). `mobile/live`, `mobile/core`,
`mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The UniFFI staticlib was rebuilt read-only from the existing `mobile/live`
source (task-43) so the linked `LiveApp` includes `openTrust`. The lead regenerates
`mobile/out/mvp-live-shots/` and re-records the live-host baseline for the new `trust`
scenario (`trust-light.png` / `trust-dark.png`).

Scope for task-47: `mobile/swift/Mvp/` only (Models, PageScreen, LiveModes, main, run.sh,
this README) plus the new `mobile/out/mvp-live-history/` evidence directory (8 files). No
new Swift file (still 22). `mobile/live`, `mobile/core`, `mobile/uniffi`,
`mobile/android`, `mobile/harness`, `mobile/mvp`, `mobile/reference/native-baselines.json`,
`mobile/out/mvp-live-shots/` and root docs were not edited. The UniFFI staticlib was
rebuilt read-only from the existing `mobile/live` source (task-46) so the linked `LiveApp`
includes `page.history` (no UniFFI binding change; generated Swift unchanged). The lead
regenerates `mobile/out/mvp-live-shots/` and re-records the baseline for the changed
`page` renders (`page-light.png` / `page-dark.png`, now with History (1) on a fresh lab);
no scenario was added or removed (still 21).

Scope for task-51: `mobile/swift/Mvp/` only (new `TasksScreen.swift` and `TaskScreen.swift`;
Models, AppStore, TodayScreen, RootView, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-tasks/` evidence directory (15 files). Now 24 Swift files. `mobile/live`,
`mobile/core`, `mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The UniFFI staticlib was already fresh (10:56, 139,806,528 bytes, from task-50
sources) and generated Swift was unchanged (no binding change); the host relinked at
32,100,112 bytes (11:05; the wrapper rebuilt the same size at 11:06). The lead regenerates `mobile/out/mvp-live-shots/` and re-records the
live-host baseline for the new `tasks` scenario (+2 entries: live-host 48 → 50, baseline
91 → 93) and the changed `today` renders (`today-light.png` / `today-dark.png`, the `All
tasks` row); `task` is filter-only and not part of the default set.

Scope for task-54: `mobile/swift/Mvp/` only (new `EditScreen.swift`; Models, AppStore,
PageScreen, RootView, LiveModes, main, run.sh, this README) plus the new
`mobile/out/mvp-live-edit/` evidence directory (13 files). Now 25 Swift files. `mobile/live`,
`mobile/core`, `mobile/uniffi`, `mobile/android`, `mobile/harness`, `mobile/mvp`,
`mobile/reference/native-baselines.json`, `mobile/out/mvp-live-shots/` and root docs were
not edited. The UniFFI staticlib was already fresh (11:26, 139,890,248 bytes, from task-53
sources) and generated Swift was unchanged (no binding change); the host relinked at
32,415,968 bytes (11:30; rebuilt at the same size at 11:33 with the gate fixes). The lead
regenerates `mobile/out/mvp-live-shots/` and re-records the live-host baseline for the new
`edit` scenario (+2 entries: live-host 50 → 52, baseline 93 → 95) and the changed Page
family (`page-*`, `page-threads-*`, `comment-dialog-*`, `reply-dialog-*`, `search-page-*`,
from the `Edit page` button); `edit-saved` / `edit-conflict` are filter-only and not part
of the default set.

Scope for task-71 (round 21 web shell): `mobile/swift/Mvp/` only — new `WebShell.swift`;
`main.swift` (`--web` parsing, help, web-mode dispatch), `run.sh` (`-framework WebKit`,
`web` / `web-snapshot` / `web-gui-smoke` cases), this README — plus the new
`mobile/out/architecture/r21-web/swift/` evidence directory (10 PNGs, `NOTES.md`,
`checks/`). Now **33 Swift files**. Final binary 39,652,720 bytes (21:03). The generated
bindings + staticlib are used as delivered and not edited. Not edited by this task:
`mobile/core`, `mobile/live`, `mobile/uniffi`, `mobile/android`, `mobile/harness` (the lead
updated `fixture-only-clean` for round 21), `mobile/spec`, `mobile/mvp`, `mobile/design`,
`mobile/design/tokens.json`, `mobile/reference/native-baselines.json`, root docs and the app
screenshot dirs. Baseline not re-recorded: `check-snapshots` PASS 97/97, 0 drift. The native
host (no `--web`) is unchanged: `--smoke` 12/12, `--snapshot` 26 PNGs, fresh
`--live-snapshot` 48 PNGs.
Scope for task-69 (round 20 UiTree skeleton): `mobile/swift/Mvp/` only — new `UiTree.swift`,
`UiRenderer.swift`, `UiTreeSmoke.swift`; `Components.swift` (`FKKeyPill`, `FKTabBar` overrides),
`DevicesScreen.swift` (`FKKeyPill`), `AppStore.swift` (UiTree mode, listener, action map,
worker refresh), `LiveBackend.swift` (uiJSON/setListener/refreshAsync/revision), `RootView.swift`
(tree routing), `main.swift` (`--ui-tree`, `--ui-tree-golden`, `--ui-tree-smoke` + help),
`run.sh` (`ui-tree-smoke`), this README — plus the new `mobile/out/architecture/r20/swift/`
evidence directory (40 PNGs, `NOTES.md`, `checks/` 30 files). Now **32 Swift files**. The
generated bindings + staticlib (delivered by uniffi-live at 20:27/20:28) are used as
delivered and not edited; `mobile/core`, `mobile/live`, `mobile/uniffi`, `mobile/android`,
`mobile/harness`, `mobile/spec`, `mobile/mvp`, `mobile/design`, `mobile/design/tokens.json`,
`mobile/reference/native-baselines.json`, root docs and the app screenshot dirs were not
edited. Final binary 39,386,992 bytes (20:48). Baseline not re-recorded: `check-snapshots`
PASS 97/97, 0 drift.

Scope for task-63 (round 19 design system): `mobile/swift/Mvp/` only — `Theme.swift`
(rewritten to build from `FKGenerated` + `FKType`), the new `GalleryScreen.swift`, the
generated `GeneratedTokens.swift` (read-only, produced by `node mobile/harness/design-tokens.mjs`;
not hand-edited), `Components.swift` (`FKToolPill`, `FKButton` labelFont, FKType),
`TodayScreen.swift` (FKToolPill calls, FKType), all other screen files + `LiveUI.swift`
(FKType adoption only), `main.swift` (`--gallery`, `fkRunGallery`, help), `run.sh`
(`gallery` passthrough), this README — plus the new `mobile/out/design-system/swift/`
evidence directory (26 PNGs, `NOTES.md`, `checks/` 7 files). Now **29 Swift files**.
`mobile/design/tokens.json`, `mobile/harness/design-tokens.mjs`, the Android generated
file, `mobile/core`, `mobile/live`, `mobile/uniffi`, `mobile/android`, `mobile/harness`,
`mobile/spec`, `mobile/mvp`, `mobile/reference/native-baselines.json`, root docs,
`mobile/design` and the round-18 evidence/app shot dirs were not edited. The binary was
rebuilt (36,655,008 bytes, final 20:00) against the same fresh UniFFI staticlib. Verified
zero visual change: `check-snapshots` PASS 97/97, 0 drift — the baseline was not
re-recorded.

Scope for task-60 (round 18 design pass): `mobile/swift/Mvp/` only — `Theme.swift`,
`Components.swift`, `TodayScreen.swift`, `InboxScreen.swift`, `ReviewScreen.swift`,
`PageScreen.swift`, `CaptureScreen.swift`, `SettingsScreen.swift`, `DevicesScreen.swift`,
`SearchScreen.swift`, `JournalScreen.swift`, `GraphScreen.swift`, `MembersScreen.swift`,
`TrustScreen.swift`, `TasksScreen.swift`, `TaskScreen.swift`, `EditScreen.swift`, this
README — plus new evidence under `mobile/out/design-r18/swift/` (32 PNGs, `NOTES.md`,
`checks/` 18 files). Still 27 Swift files. `RootView.swift`, `LiveUI.swift`, `Models.swift`,
`AppStore.swift`, `FKKeychain.swift`, `LiveModes.swift` and `run.sh` were not edited; the
follow-ups added the `key` glyph to `Icons.swift`, `fkHideLegacyScrollers` early/late
passes + `tile()` to `main.swift`, the top-bar / trailing-chip / waiting-row changes to
`Components.swift`, the key tile to `DevicesScreen.swift`, and `.scrollIndicators(.never)`
on the 17 ScrollViews across the screen files (M1). The binary was rebuilt (33,831,088
bytes, final 19:31) against the same fresh UniFFI staticlib. `mobile/out/mvp-shots/` (26 fixture PNGs) and
`mobile/out/mvp-live-shots/` (48 fresh live PNGs; the 6 pre-existing error/bad-key PNGs
remain) were re-rendered as the lead asked; `mobile/reference/native-baselines.json`,
`mobile/core`, `mobile/live`, `mobile/uniffi`, `mobile/android`, `mobile/harness`,
`mobile/spec`, `mobile/mvp`, `mobile/design` and root docs were not edited. No strings,
labels, events, navigation, confirm dialogs or accessibility hints were removed or
renamed; the five Today tool pills carry the existing labels Search/Journal/Graph/Members/
Trust, and the Devices End / Sign out labels and hints are unchanged. Follow-up (lead
parity): root top-bar title margin 18 with the −6 pt Back-slot compensation, section count
chip moved to the trailing edge in `FKSectionHeader` (Today call site; Tasks passes no
count, matching Android), and a `key` tile for Other keys cards (lock kept for This device
and the helper note); M1/M2: `.scrollIndicators(.never)` removes the legacy-scroller
gutter (every card ends at 372 pt) and the waiting row gives the title the full width with
the Waits chip + chevron in the summary band — no copy, label, behaviour or accessibility
change.

Scope for task-58: `mobile/swift/Mvp/` only (new `DevicesScreen.swift` and `FKKeychain.swift`;
Models, AppStore, SettingsScreen, RootView, Components, LiveModes, main, run.sh, this
README) plus the new `mobile/out/mvp-live-devices/` evidence directory (14 files). Now 27
Swift files. `mobile/live`, `mobile/core`, `mobile/uniffi`, `mobile/android`,
`mobile/harness`, `mobile/mvp`, `mobile/reference/native-baselines.json`,
`mobile/out/mvp-live-shots/` and root docs were not edited. The UniFFI staticlib was
already fresh (12:36:37, 140,593,464 bytes, from task-57 sources) and generated Swift was
unchanged (no binding change); the host relinked at 32,979,296 bytes (12:41–12:43). The
lead regenerates `mobile/out/mvp-live-shots/` and re-records the live-host baseline for
the new `devices` scenario (+2 entries: live-host 52 → 54, baseline 95 → 97) and the
changed `settings-*` renders (`Devices & keys` row + Sign out subline); `devices-ended` is
filter-only and not part of the default set. `fixture-only-clean` fails only on another
session’s Android test file (SignInCryptoTest.kt: `http://127.0.0.1:4864`), not on a host
source; it is the lead’s call to re-run once that file settles.
