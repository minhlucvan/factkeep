# Mobile screen specs — implemented behaviour

These files are **semantic specs for screens and states that exist in the native MVP**. They describe what the SwiftUI host and the Compose source actually do today, and they point at the implementation anchors and the QA renders that evidence each state. They are not a design wish list.

**Scope and honesty.** `mobile/spec/today.json` is the lab's only *web-referenced* spec: Today-empty was captured from the web at 390×844 and is compared by the visual gate. Everything under `screens/` is **mobile-only or live-extension behaviour with no web reference capture or web spec**:

| Spec | States | Web reference |
| --- | --- | --- |
| `today-populated.json` | `today-data`, `today-empty` (QA-only empty fixture) | None for populated/dark. Today-empty is covered by `mobile/spec/today.json` + `mobile/reference/today/web.png`; that comparison is not repeated here. |
| `inbox.json` | `inbox-data`, `inbox-empty`, `inbox-approved`, `inbox-refused` | None — mobile-only screen. |
| `review.json` | `review-item`, `review-refuse-confirm` | None — mobile-only detail. |
| `page.json` | `page-approved`, `page-draft`, `page-added` | None — mobile-only reading view. |
| `capture.json` | `capture-empty`, `capture-validation`, `capture-filled`, `capture-saved` | None — mobile-only screen. |
| `settings.json` | `settings-fixture`, `settings-live` | None — mobile-only screen. |
| `live.json` | `live-connect-form`, `live-today`, `live-review`, `live-page`, `live-refuse-reason`, `live-offline-banner`, `live-first-load-error`, `live-signed-out`, `live-settings` | None — live mode exists only in the native hosts against a local seeded server. |

**No web parity is claimed for these states.** The absence of a web capture is recorded in each file's `reference.web_reference: null` plus `reference.note`; no pixel-diff against the web exists for them.

## What a state entry contains

Each `screens/<name>.json` has `schema`, `spec`, `title`, `kind` (`implemented-behaviour` or `live-extension`), `source_basis: "implemented"`, `design_contract`, a `reference` block, `sources`, and `states[]`. Each state has:

| Field | Meaning |
| --- | --- |
| `id`, `title`, `summary` | Stable state id (`<spec>-<state>`), human title and one-paragraph implemented behaviour. |
| `data` | Where the data comes from (Rust `AppState` / `connection` / host draft), the fields it reads, and what is fixture vs live. |
| `copy_ownership` | Which copy is owned by the core (`core`) and which is still view-owned MVP debt (`view`) — see design §9.2/§9.4/§10.5. |
| `accessibility` | Expected labels, roles and target tokens. Static source only; real VoiceOver/TalkBack, touch targets, Dynamic Type and motion are **NOT RUN** on a device. |
| `theme` | Token source (light + dark) and screen-specific notes. |
| `evidence` | Existing QA renders (or GUI-action JSON/smoke JSON) under `mobile/out/**` (git-ignored). The gate checks files exist and PNGs are plausible; missing evidence in a clean checkout is reported as NOT RUN, never as a pass. |
| `anchors` | `{ file, match }` entries proving the state maps to real source: at least one Swift anchor under `mobile/swift/Mvp/` and at least one Android anchor under `mobile/android/mvp/` (live states use `LiveUI.swift`/`FactkeepApp.kt`). |
| `known_gaps` | Implemented-vs-ideal gaps, platform differences and missing evidence. Open design-review findings are referenced by id where relevant. |

## Gates

```sh
# Specs parse, are internally consistent, cover the required screens/states, and every
# anchor exists in source and every listed evidence file exists.
node mobile/harness/spec-gates.mjs

# Specs + the perceptual-hash snapshot baseline regression gate.
node mobile/harness/spec-gates.mjs --snapshots

# Snapshot baseline only (dHash-64; fresh Swift fixture render compared with the committed
# baseline; Android/live evidence checked against recorded baselines; no re-render there).
node mobile/harness/check-snapshots.mjs
```

`spec-gates.mjs` is standalone (it does not import `mvp-gates.mjs`). Missing git-ignored renders in a clean checkout make the evidence group **NOT RUN** (exit 2) rather than a fake PASS; in this workspace all listed evidence exists and the gate passes. `check-snapshots.mjs` re-renders the 13 Swift fixture scenarios × light/dark from the fixture binary into a temp directory and compares dHash-64 values with `mobile/reference/native-baselines.json` (Hamming tolerance 8 by default). Android fixture quality renders (`mobile/out/android/quality/`) and live host renders (`mobile/out/mvp-live-shots/`) are **recorded baselines only** — the gate checks them if the files are present and reports them as NOT RUN when absent; it never rebuilds or re-renders Android/live. `--record` is the only way to rewrite the baseline and is for an explicit, reviewed re-baseline; if a fresh render drifts, report it first — do not silently rebase.

## Snapshot baseline (committed text)

`mobile/reference/native-baselines.json` holds dHash-64 hashes recorded **once** from current renders (baseline tolerance 8, Hamming):

| Group | Entries | How it is checked |
| --- | --- | --- |
| `swift-fixture` | 26 (13 scenarios × light/dark) | Re-rendered fresh with the fixture binary into a temp dir, then compared. Falls back to `mobile/out/mvp-shots/` if the binary is missing or the render fails; the reused source is stated in the output. |
| `android-fixture-quality` | 8 | Recorded baseline only, no re-render: light/dark Today, dark Settings/Inbox, font200 Today/Settings, landscape Settings, review-before-back (`mobile/out/android/quality/`). |
| `android-live-emulator` | 9 key live captures | Recorded baseline only (`mobile/out/android/live-emulator/`): connect, live Today/Review, refuse reason/typed, live Page/Settings, offline banner, signed-out. |
| `live-host` | 54 | Recorded baseline only (`mobile/out/mvp-live-shots/`): live Today/Inbox/Review/Page/Capture/Settings, refusal empty/enabled, error banner, first-load error, signed-out, bad-key, the round-6 page-threads / comment-dialog / reply-dialog scenarios, the round-7 search-empty / search-results / search-price / search-none / search-page scenarios, the round-8 journal scenario, the round-9 graph scenario, the round-10 members scenario, the round-11 trust scenario, the round-12 page renders (History (1)), the round-13 tasks scenario (empty board on a fresh lab) plus the Today "All tasks" row, the round-14 edit scenario (the Edit page screen on a fresh lab) plus the Edit page button on the page-returning renders, and the round-17 devices scenario (Devices: This device + Other keys) plus the live Settings Devices & keys row, light + dark. |

**Recorded state (round 18, 31 Dec 2026):** the baseline was re-recorded once, after review, for the UI quality pass (“composed calm”). All 26 Swift fixture and 54 live-host renders were re-rendered on the 33,831,088-byte binary after the design pass (cards/surfaces, compact Today + labelled tool pills, trailing count chips, redesigned Devices, waiting-row parity, root title at 18pt, overlay-scroller gutter removed). Pre-record drift: 14 fixture + 17 live-host entries beyond tolerance (hamming 9–15), reviewed; 72 entries changed after recording; Android groups untouched (their evidence dirs did not change); entries remain 97. Independent design review: PASS after fixes ([R18-DESIGN.md](../../out/design-r18/R18-DESIGN.md)).

**Round 19 (31 Dec 2026):** no baseline re-record — the design-system tokens/kit/gallery and the additive Rust phase-1 foundation did not change the app screens (`check-snapshots` PASS **97/97**, 0 drift). Component-gallery/design-system evidence lives under `mobile/out/design-system/` and is verified by `mobile/harness/design-system-gate.mjs` (7/7 PASS), not by this snapshot baseline. The headless-UI goldens live in `mobile/core/tests/golden/` (24 trees).

**Rounds 20–21 (31 Dec 2026):** no baseline re-record — R20 (`--ui-tree` / `ui_tree`, default off) and R21 (web shell; fixture/native screens unchanged) leave the native renders identical (`check-snapshots` PASS **97/97**, 0 drift). R20 evidence: `mobile/out/architecture/r20/` (walking skeleton); R21 evidence: `mobile/out/architecture/r21-web/` + `mobile/out/android/r21-web/` (web-mobile shell).

**Round 22 (31 Dec 2026):** no baseline re-record — the web-shell adapters and Android release engineering leave the native fixture/demo screens unchanged (`check-snapshots` PASS **97/97**, 0 drift). R22 evidence: `mobile/out/architecture/r22/`, `mobile/out/android/r22-adapters/`, `mobile/out/android/r22-release/`.


**Round 23 (31 Dec 2026):** no baseline re-record — share capture adds a web route (`/new?text=…`, new `web/app/sharing/`) and an Android `ACTION_SEND` share target; the native fixture/demo screens are unchanged (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 24 (31 Dec 2026):** no baseline re-record — the release-artifact walk and the HTTPS/TLS loopback lab add evidence, not screens; the native fixture/demo screens are unchanged (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 25 (31 Dec 2026):** no baseline re-record — the intent-replay fix, security review and web-shell a11y/perf evidence change no native screens (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 26 (1 Jan 2027):** no baseline re-record — the release security hardening (NSC, sign-out, Location, Keychain, Swift cookie picker) changes no native screens (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 27 (1 Jan 2027):** no baseline re-record — the fragment share route, the native Connect fallback and the WebView text zoom change no native screens (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 28 (1 Jan 2027):** no baseline re-record — the in-app notices asset/dialog and the instrumented shell-rule tests change no native screens (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 29 (1 Jan 2027):** no baseline re-record — the owner hand-off refresh and verification sweep are documentation only (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 30 (1 Jan 2027):** no baseline re-record — the `cargo xtask verify` attempt and status updates are documentation/tooling only (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 31 (1 Jan 2027):** no baseline re-record — the web-shell contrast audit, owner runbook and hand-off updates are documentation/evidence only (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 32 (1 Jan 2027):** no baseline re-record — the independent audit of R31 and the corrections are documentation/evidence only (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

**Round 33 (1 Jan 2027):** no baseline re-record — the final close-out, the host `cargo xtask verify` pass and the roadmap table-row fix are documentation only (`check-snapshots` PASS **97/97**, 0 drift). No baseline entry was added or changed; the 97 entries and the round-18 recording note are unchanged.

If the host is rebuilt mid-round and a fresh render fails or drifts: the gate reports the failure/distance; do not silently re-record. `--record` is the only re-baseline path and must be an explicit reviewed decision. In a clean checkout without the git-ignored `mobile/out` evidence and without a built binary, Swift falls back to nothing and recorded groups are NOT RUN (exit 2), never a fake PASS.

## What is not covered

- No web capture or pixel-diff for any state in these files (mobile-only screens, populated/dark Today, live states). Only Today-empty has a web reference and the existing visual gate.
- Android baselines are recorded hashes of existing emulator evidence, not a fresh emulator run; Android device runs, TalkBack, focus order, Dynamic Type behaviour and performance are NOT RUN.
- Live renders are from the host live binary against a local seeded loopback server with throw-away key files; production HTTPS/TLS, Keychain/Keystore, revocation and device runs are NOT RUN.
- Device accessibility (VoiceOver/TalkBack, real touch targets, focus traversal), keyboard/IME, motion/haptics, contrast measurement of rendered pixels and human sign-off are NOT covered.
- The specs describe implemented behaviour; open design-review findings (e.g. host H-02/H-03/H-04, live L-03 partial, L-05) remain open and are listed in `known_gaps`.

## Related records

- [MVP UX/design contract](../../design/mvp.md) · [MVP design review](../../design/mvp-review.md) · [mobile port program plan](../../../docs/research/mobile/plan.md) · [mobile-port skill](../../../.agents/skills/mobile-port/SKILL.md)
- [CONTRACT.md](../../mvp/CONTRACT.md) · [fixture.json](../../mvp/fixture.json) · [today.json](../today.json) · [native baselines](../../reference/native-baselines.json)
- Gates: [spec-gates.mjs](../../harness/spec-gates.mjs) · [check-snapshots.mjs](../../harness/check-snapshots.mjs) · [mvp-gates.mjs](../../harness/mvp-gates.mjs) (the MVP/DX gate the lead runs)
