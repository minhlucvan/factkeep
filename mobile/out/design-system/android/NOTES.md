# Android design system — round 19 evidence (task-64, 2026-12-31)

**Status: PASS on the Android 16 / API 36 arm64-v8a emulator.** The Design Gallery is debug-only; this
is emulator evidence, not a device or release claim. **Zero visual change** is intended on the app
screens and was checked by pixel diff on Today/Settings plus a Devices structure comparison.

## Debug-only entry

- Launch: `adb shell am start -n dev.factkeep.mobile.mvp/.MainActivity --ez gallery true`
  (MainActivity checks `BuildConfig.DEBUG && intent extra "gallery"`; the gallery is never in normal
  navigation). Debug builds only.
- Release check (R8 APK): 0 occurrences of `"Design gallery"` in the release dex; installing the
  release APK and launching with `--ez gallery true` shows the normal fixture Today (extra ignored).
- Gallery pages: **Tokens**, **Controls**, **Patterns** (top tab row, wraps at 200%); each page scrolls.

## Files changed (all under `mobile/android/mvp/app/src/main/java/dev/factkeep/mobile/mvp/` unless noted)

- `ui/theme/FactkeepTokens.kt` — rewritten to derive the palette (16 roles, light/dark), `FkSpace`,
  `FkRadius`, `FkSize` (incl. `platform.android.target/topBarHeight/tabBarHeight`) and all 32 `FkType`
  roles from `FkGenerated`. Public names/values unchanged. Zero tracking stays
  `TextUnit.Unspecified` so round-18 typography inheritance is exact; mono -> FontFamily.Monospace;
  tnum -> "tnum"; missing generated key -> error naming the key.
- `ui/design/DesignGallery.kt` (new) — the 3-page gallery built from the real kit components.
- `MainActivity.kt` — debug + intent-extra entry (no other change).
- `app/build.gradle.kts` — `buildFeatures { buildConfig = true }` so `BuildConfig.DEBUG` exists.
- `FactkeepApp.kt` (`FkLiveBanner`), `ui/screens/SettingsScreen.kt` (`ActivityCard`, `SettingRow`,
  `SettingDivider`, `SettingsActionRow`), `ui/screens/DevicesScreen.kt` (`ThisDeviceCard`, `OtherKeyCard`),
  `ui/screens/PageScreen.kt` (`PageHistoryRow`) — visibility `private` -> `internal` so the gallery
  reuses the real pattern composables (no behaviour/visual change).
- Pixel-neutral token adoption: 213 spacing/inset literals -> `FkSpace` tokens across 18
  component/screen files (Spacer height/width, inset dividers 16, padding 12/16/18/8, empty-state
  padding) + the 28 dp comment avatar -> `FkSize.iconTileSmall`. No value changed.
- `app/src/test/.../ui/theme/ThemeTokensTest.kt` (new, 4 tests).
- Docs: `mobile/android/mvp/README.md` (round-19 section/rows), `mobile/out/android/perf-a11y/PERF-A11Y.md`
  (round-19 APK row). Lead-owned files (tokens.json, generator, generated tokens, system.md) were NOT edited.
- Not touched: core/live/uniffi/swift/harness/spec/baseline/root docs/design docs.

## Token wiring + coverage

- In sync: `node mobile/harness/design-tokens.mjs --check` -> "design-tokens: in sync (2 files)".
- Theme derived from `FkGenerated`: 16 palette ARGB per light/dark, 10 spacing, 11 radius, 14 size,
  3 Android platform metrics (target 48, topBarHeight 48, tabBarHeight 58; sidePadding 18 ==
  spacing.screen), 32 type roles. Round-18 values are unchanged (ThemeTokensTest asserts both the
  generated mapping and a set of round-18 literals).
- Coverage after the sweep: **348 token refs vs 239 dp literals** in `ui/components` + `ui/screens`
  (before: 134 vs 453). Remaining literals: off-token values (14/6/26/56 dp, 1–3 dp hairlines,
  inline 14–16 dp icon sizes), row min-height 56, ±0/1/2 visual nudges, `FkSize.noteMinLines = 7`
  layout hint, and gallery-only sample sizes. None of the remaining literals has a generated token
  with the same value except the deliberate choices above.
- **Zero visual change:** after the refactor + sweep, fresh captures of fixture Today and fixture
  Settings differ from the r18-design renders by **0 pixels** in the content area (crop y >= 130 to
  exclude the status-bar clock; bbox None). Devices: normalized a11y labels equal (key ids and
  "made …" times normalized), all 8 node bounds identical to r18
  (This-device row [89,466][991,645], Sign out on this device [47,863][1033,989], writer row
  [210,1184][846,1297], End writer's key [866,1177][992,1303], tab bar) — only fresh-lab key ids and
  relative times differ in text.

## Gallery captures (68 PNG + 68 UI XML, each PNG paired with `<name>-ui.xml`)

Naming: `gallery-<page>-<light|dark>[-N]` (N = scroll position, 1..N in order) and
`gallery-patterns-light-200-N` for 200% font.

| Page | Light | Dark | 200% | Blocks |
| --- | --- | --- | --- | --- |
| tokens | 12 | 11 | — | Colour (16 swatches + hex), Type (32 role specimens + metrics), Spacing (10), Radius (11), Size (14) + platform.android (6) samples |
| controls | 5 | 5 | — | Buttons (primary/secondary/danger/quiet/small danger incl. disabled + icons; 4 icon buttons), Chips all tones + count chip, Icon tiles 36/40 + Lock/Key + all 29 icons, Avatars, Text fields (Title, Body textarea, Search), Toasts (ok/warn) + live connection banner |
| patterns | 9 | 10 | 15 | Root + pushed top bars, Today tools, tab bar, section header + count chip + card with long Waiting/Task/News rows, Settings rows + workspace card with Connected chip + note row, Property list, Stat grid (ActivityCard), This-device card + active + ended key cards, History (Current) rows, Empty state, Confirm dialog |
| dialog | 1 | — | — | `gallery-patterns-dialog-light` (blue "Refuse this change?" FkConfirmDialog via "Open confirm dialog") |

- 200%: Patterns light, 15 screenshots (tabs wrap; rows/cards/chips wrap; no clipping seen).
- Captures were taken on the round-19 build before the pixel-neutral spacing sweep
  (debug 28,335,179 B `c6e2a7fd…`); the sweep changed 0 pixels on Today/Settings and the final debug
  is 28,329,709 B `bf7507da…`.
- `logcat-gallery.txt`: gallery pid, 64 lines, 0 FATAL/AndroidRuntime.

## Spot check on the app (vs `mobile/out/android/r18-design/`)

- App data was cleared first (the emulator had a saved sign-in for another session's lab 4892, which
  made launch auto-sign-in and fall back to Settings — not a regression); with clean data launch lands
  on fixture Today as before.
- `spot-today` / `spot-settings` (+ UI XML): pixel-identical to r18 (0 differing pixels, crop below the
  status bar). `spot-devices`: taken on a fresh lab 4882 (keys 6901d002/…; writer active); labels and
  bounds match r18 after normalizing key ids/times.
- `spot-final-fixture`: app left on fixture Today after sign out -> Back to demo.
- `logcat-app.txt`: 107 lines, 0 FATAL; whole-buffer FATAL 0.
- `--ez gallery true` on the release APK opened the normal fixture Today (no gallery in release).

## Builds / tests / gates

- **JVM 132/132** (25 classes; new `ThemeTokensTest` 4), **instrumented 4/4** `FactkeepUiTest`.
- **Debug APK:** `app-debug-live.apk` **28,329,709 bytes**, sha256
  `bf7507da4499f54585c1624d432182bc0fc0da1e25ae50c746140cab4b8ad193` (walked; installed hash matched).
- **R8 release APK:** `app-release-r8.apk` **17,100,692 bytes**, sha256
  `6d7f7aab6e187aeb7c7a74819e4cc0e9d982f7d6eb41450d0b4c1385de0138` (built; gallery unreachable).
- `design-tokens.mjs --check` in sync; `spec-gates.mjs` **PASS 238/238**; `mvp-gates.mjs` **PASS 20**;
  `smoke.sh` **20/0/4/1**; `cargo xtask check` **14/14**.

## Not covered

- 200% only on Patterns (light); no 200% capture of Tokens/Controls.
- Dialog captured light only (no dark dialog); dark pages captured for tokens/controls/patterns.
- No instrumentation test for the gallery launch (manual emulator walk); the 4 existing UI tests still
  cover the normal app.
- Devices was not pixel-diffed (relative key times change with the lab); normalized structure and
  bounds compared instead. Today/Settings pixel diff is exact (0).
- No visual change intended on any other screen; they share the same theme/components and none of the
  screen files changed pixels (only literal->token substitutions with identical values).
- Swift side, physical device, store signing, HTTPS/TLS, iOS, performance, human review PENDING.
