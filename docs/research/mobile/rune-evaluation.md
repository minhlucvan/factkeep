# Rune (`anomalyco/rune`) — could it be the solution for the mobile and desktop apps?

**Research note · 2 Jan 2027 · status: evaluated; pilot done — not adopted yet (owner decision).** **Pilot follow-up:** [rune-pilot.md](rune-pilot.md) — headless pilot: rich-text editor and interactive graph worked well (3/3 interaction tests, 5 snapshots). **The owner then tried the live pilot and found it “not really good” (2 Jan 2027) → verdict: HOLD Rune**, downgraded from “go for a try” until the live feel is explained (debug build vs pilot roughness vs framework). The 1.0 web-shell/Tauri path is unchanged. Checked at the owner's request against the current direction ([web-mobile shell decision](web-mobile-shell-decision.md): mobile = native shells around the current web app; desktop = Tauri). Facts below are from the Rune repository on its `dev` branch, fetched 2 Jan 2027.

## What Rune is

- **A native Rust UI framework**: own GPU renderer, text pipeline, layout (Flexbox/Grid/Block), springs/motion, accessibility tree, native platform hosts — **not a WebView shell and not an Electron/Tauri-style wrapper**. "Rune apps carry their own token-driven design language on every platform rather than imitating per-OS controls, while keeping behaviour native (IME, accessibility, windowing, clipboard, scroll momentum)."
- **Platforms**: macOS, Windows, Linux, iOS, Android, web (web target is *experimental*: WebGPU on one canvas with CPU fallback; no DOM text/ARIA parity yet — its changelog is still fixing web ARIA).
- **iOS host**: UIKit shell with `CAMetalLayer` `RuneView`, `CADisplayLink` 120 Hz pacing, `UITextInput`/`UIKeyInput` text input and IME, safe areas/keyboard insets, VoiceOver/Switch Control/Voice Control via `UIAccessibilityElement`, haptics, notifications, deep-link open URLs. **Android host**: Kotlin `SurfaceView`/`Choreographer` + JNI, IME/selection handles/ActionMode, TalkBack `AccessibilityNodeProvider`, haptics, intents, logcat. Examples exist: `ios-hello`, `android-hello`, `react-port`, `electron-port`, `kit-gallery`, `settings`, `web-*`.
- **Programming model**: one owned state `S` and a pure `view(&S, &mut Cx<S>) -> El`; components are plain Rust functions; identity via `.key(..)`; handlers mutate state. Companion crates: `rune-kit` (components), `rune-edit`, `rune-i18n`, `rune-notify`, `rune-mermaid`, `rune-headless`, `rune-cli` (`rune new`/`dev`/`check`/`doctor`/`bundle`), hot reload.
- **Agent-native tooling**: every app can run headless — render PNG, dump the element tree, scripted input (`--snap`, `--tree`, `--script`, `--trace`, `--video`, `--html`); docs explicitly say "give your coding agent this repo … check its own work headlessly".
- **Migration guides**: [REACT.md](https://github.com/anomalyco/rune/blob/dev/REACT.md) (React → Rune concept map, `examples/react-port`) and [ELECTRON.md](https://github.com/anomalyco/rune/blob/dev/ELECTRON.md) (Electron main-process features mapped to Rust, `examples/electron-port`).
- **Dogfooding**: OpenCode Desktop (same company) merged "delete electron and welcome opencode rune" (`anomalyco/opencode#70567`, 13 Dec 2026) and a Rune pin bump the next day.
- **Status**: **pre-release — no releases.** "Rune is pre-release. Pin a rev of `dev`; `dev` is never rewritten." 74-crate workspace, `0.0.0-dev.N` snapshots on crates.io under `rune-ui`; pin a git rev (or mirror) and bump with `scripts/check_rune_pins.py`. MIT; created 22 Oct 2026; ~15.7k stars, 9 open issues, commits daily (2 Jan 2027); "We don't take pull requests" — issues only, agents triage.

## Fit against Factkeep as it stands

**The key point: Rune cannot host the current web app.** It has no WebView widget; its own renderer draws the UI. So adopting Rune is not "a better shell" — it is **rewriting the Factkeep UI natively in Rust** for Android, iOS and desktop (a React → Rune port, as REACT.md describes), while the browser web app stays React (Rune's web target is experimental and not DOM-based).

| Aspect | Current direction | With Rune |
| --- | --- | --- |
| Where the UI comes from | The current React web app, reused as-is (153 files / 903 tests; Tiptap editor, graph, tables, comments) | Rewrite every screen in Rune's Rust view DSL; Tiptap/ProseMirror has no equivalent (`rune-edit` is a different editor) |
| Mobile | Android WebView + (when Xcode exists) iOS WKWebView shells; native sign-in/Keystore/Keychain/share/deep links | One native Rust app per platform; own renderer; platform hosts for IME/a11y/share/deep links exist but need verifying for our flows |
| Desktop | Tauri (owner decision, 31 Dec 2026), web app inside; Part 2 pending | Replaces Tauri with a native Rust UI (Electron/React migration path exists) |
| Web | The product, unaffected | Stays React; the "one UI" promise doesn't hold today because the web target is experimental |
| Backend | Rust server + `/v1`; mobile Rust core already exists (UniFFI) | Rune is Rust → could call Factkeep's Rust core directly, no UniFFI bridge — a real advantage *if* we rewrite |
| Evidence/gates | Design tokens, spec states, snapshot baselines, emulator walks, verify | Rune's headless PNG/element-tree/scripted-input tooling would fit our evidence culture very well |
| Effort | 1.0 path already built, tested and verified (only owner actions left) | A new UI programme (months); no stable API; Xcode/iOS toolchain still absent here |
| Risk | Owner-gated delays (store, HTTPS host, devices, sign-off) | Pre-release framework, 10 weeks old, 74 crates, output-changing commits on `dev`, one-company governance, no PRs; editor/graph/a11y parity unproven for our app |

## Recommendation

1. **Not for release 1.0 — and not a replacement for the current web-shell path.** 1.0 is blocked on owner-only evidence (store, public HTTPS host, devices, Xcode/iOS, sign-off), not on UI technology; switching to Rune would trade a near-complete, verified shell for a native rewrite on a pre-release framework. The owner's 31 Dec direction ("make the mobile like current web mobile") and the Tauri desktop decision both assume reusing the web app — Rune can't do that.
2. **Worth a time-boxed spike for a future native app (2.0+), after 1.0.** It is the most interesting native option we have seen: one Rust codebase for Android + iOS + desktop, direct access to Factkeep's Rust core, native platform behaviour, first-class headless/agent tooling that matches our gates, and migration guides for React (and Electron). OpenCode Desktop already dogfoods it.
3. **Spike scope (suggest 2–3 days, desktop only first — no Xcode needed):** port one screen (e.g. Today, or Page read) from React to Rune calling our Rust core or mock data; wire our design tokens from `mobile/design/tokens.json` into a Rune theme; produce `--snap` PNGs / `--tree` and compare against our existing spec states; measure time-to-port, startup/size, text input/IME, and what editor/graph pieces would cost. Then, if Xcode and an iPhone appear, run `ios-hello`-style build and a VoiceOver/TalkBack pass on device.
4. **Decision triggers to revisit:** a stable Rune release (tagged, semver), a WebView/native-content embedding story (would let one shell host our web app like today), Tiptap-class editor parity, or agreement that the native apps become a separate product from the web app. If none holds, keep the current path and do not start the rewrite.
5. **If the owner wants Rune as *the* solution now**, that is a direction change: replace the web-shell mobile + Tauri desktop with a native Rune programme (Android + iOS + desktop), accept a long rewrite and a separate web UI, and get Xcode/signing + NDK toolchains in place first. Do not start it under the 1.0 release gate.

## Sources

- Repository: https://github.com/anomalyco/rune (`README.md`, `ARCHITECTURE.md`, `PLAN.md`, `CHANGELOG.md`, `IOS.md`, `ANDROID.md`, `WEB.md`, `REACT.md`, `ELECTRON.md`, `examples/README.md`, `crates/rune/README.md`; fetched 2 Jan 2027, `dev` branch)
- Metadata: GitHub API `repos/anomalyco/rune` (Rust, MIT, created 22 Oct 2026, 15,738 stars / 764 forks / 9 open issues at 2 Jan 2027, `pushed_at` 2 Jan 2027 03:26 UTC, default branch `dev`)
- OpenCode Desktop migration: `anomalyco/opencode` PRs #70567 ("delete electron and welcome opencode rune", merged 13 Dec 2026) and #71044 (pin bump, merged 14 Dec 2026)
- Current direction: [web-mobile-shell-decision.md](web-mobile-shell-decision.md), [release-1.0-plan.md](release-1.0-plan.md), [owner-signoff-package.md](owner-signoff-package.md)

**Not adopted.** This note records the evaluation only; it does not change the 1.0 plan. 1.0 is not claimed; the goal stays blocked on the owner-only gate.
