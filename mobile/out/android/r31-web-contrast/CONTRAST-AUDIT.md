# R31 — Web-shell contrast audit (computed from the app's CSS + rendered-pixel spot checks; revised R32)

**Status (revised R32 after the independent audit): computed audit of the web app's own text/background colour pairs on the R28 build's web app (web 153 files / 903 tests, asset `main-DOUSsXe-.js`); 20 distinct pairs found in 243 colour rules — 18 opaque token pairs + 2 same-rule-opacity pairs; 18 pass WCAG 2.2 AA in both themes; 2 below — C-1 `#title::placeholder` in `--line` at 1.25:1 light / 1.37:1 dark, and C-2 the Tiptap empty-editor placeholder `.tiptap .is-empty::before` using `--soft` with `opacity:.75` → 3.18:1 light / 4.05:1 dark (both web-app findings, not fixed). 7 opacity states set by a parent/group/hover selector are listed but not assessed; 6 disabled opacity rules are WCAG-exempt.** This replaces the earlier blanket “rendered web-content contrast not measured” with a computed-from-tokens audit + flat-fill pixel checks; **anti-aliased rendered text pixels are still not measured**, and this is not a human a11y review. R32 corrected the R31 count: the R31 run had ignored `opacity`, so it reported 18 pairs / 17 pass / 1 below and treated the editor placeholder as the passing `--soft on --bg` pair.

Tool: `node mobile/harness/web-shell-contrast.mjs` (harness script; report mode exits 0, `--check` exits 1 when a pair is below bar, `--json` for machines). It reads every CSS rule under `web/design`, `web/app`, `web/client` that sets `color` (**243 rules** of 1,751; 2 are hidden by default with `opacity:0` and skipped, so 241 measured), resolves the `light-dark(light, dark)` tokens (`--bg #fff/#191919`, `--ink #23211e/#e8e6e2`, `--soft #6f6b64/#9d9991`, `--act #1f5fbf/#7fb0f5`, `--on #fff/#0f1f36`, `--sel`, `--hover`, `--side`, `--line`, chips, `--bad`, …; 32 tokens), and computes WCAG 2.x contrast for each distinct text-on-background pair in both themes. A rule that sets both `color` and `opacity` (<1) is measured at the effective blended colour (`fg·a + bg·(1−a)`). Bars: 4.5:1 normal text; 3:1 for the `--line` non-text colour rule.

## Pairs (from `contrast.txt`; light / dark)

| Pair | Light | Dark | Bar | Result | Where (examples) |
| --- | --- | --- | --- | --- | --- |
| `--line on --bg` | **1.25** | **1.37** | 3 | **BELOW** | `#title::placeholder{color:var(--line)}` (app.css) — **C-1** |
| `--soft @ opacity 0.75 on --bg` | **3.18** | **4.05** | 4.5 | **BELOW** | `.tiptap .is-empty::before` editor placeholder (app.css:71, `opacity:.75`) — **C-2** |
| `--soft on --hover` | 4.58 | 5.12 | 4.5 | PASS | hover rows' secondary text |
| `light-dark(#757575, var(--soft)) on --bg` | 4.61 | 6.19 | 4.5 | PASS | quiet text |
| `--soft on --bg` | 5.30 | 6.19 | 4.5 | PASS | secondary text (meta, hints) |
| `light-dark(var(--soft), var(--ink)) on --bg` | 5.30 | 14.11 | 4.5 | PASS | quiet/secondary text |
| `--on on --act` | 6.09 | 7.43 | 4.5 | PASS | primary buttons (`.solid`, “Look at it”) |
| `--act on --bg` | 6.09 | 7.90 | 4.5 | PASS | links/accents |
| `light-dark(#8a5300, #f0c36a) on --bg` | 6.33 | 10.65 | 4.5 | PASS | warning tone |
| `light-dark(#8a5200,#f0b429) on --bg` | 6.39 | 9.43 | 4.5 | PASS | warning tone |
| `--bad on --bg` | 6.54 | 7.36 | 4.5 | PASS | bad/negative tone (`:root` `--bad` in shared.css) |
| `--ink @ opacity 0.75 on --bg` | 7.00 | 8.39 | 4.5 | PASS | `.review-answers kbd` (`color: inherit; opacity:.75`) keyboard hint |
| `light-dark(#a3271f, #f5a097) on --bg` | 7.32 | 8.67 | 4.5 | PASS | error tone |
| `--ink on --orange` | 13.17 | 8.48 | 4.5 | PASS | chips/tags |
| `--ink on --blue` | 12.93 | 8.62 | 4.5 | PASS | chips/tags |
| `--ink on --green` | 13.32 | 8.83 | 4.5 | PASS | chips/tags |
| `--ink on --sel` | 13.07 | 9.58 | 4.5 | PASS | selected day/tab |
| `--ink on --hover` | 13.87 | 11.66 | 4.5 | PASS | hovered row text |
| `--ink on --bg` | 16.06 | 14.11 | 4.5 | PASS | body text |
| `--bg on --ink` | 16.06 | 14.11 | 4.5 | PASS | inverse (toast) |

## Findings (web-app CSS; not fixed in the mobile programme)

**C-1 (Low/Medium accessibility) — `#title::placeholder` uses `--line` as its text colour: 1.25:1 on light, 1.37:1 on dark.** `--line` is the hairline/divider colour (`#e8e6e2/#33322f`), fine for dividers but far below any text bar as the “Title” field's placeholder. Suggested web-CSS fix: use `var(--soft)` (5.30:1 / 6.19:1) for the placeholder; it would also put this pair in the passing set. This is the web product's shared CSS (affects web/desktop too) — recorded for the owner/web owner, **not changed** in R31/R32. (Placeholder contrast is sometimes treated as a lower bar than body text, but 1.25:1 is barely visible regardless.)

**C-2 (Medium accessibility) — the Tiptap empty-editor placeholder is `--soft` at `opacity:.75`: 3.18:1 light / 4.05:1 dark (below 4.5 in both themes).** `.tiptap .is-empty::before{content:attr(data-placeholder);color:var(--soft);opacity:.75}` (`web/design/app.css:71`) is the live editor placeholder: `web/app/page/editor/looks.ts:42` adds the `is-empty` class and `data-placeholder` when the document is empty. The rule-level opacity blends `--soft` over `--bg`, so the effective colour is ≈`#93908b` light / ≈`#7c7973` dark. **Suggested web-CSS fix:** remove `opacity:.75` (then `--soft` on `--bg` = 5.30/6.19) or darken the colour; **not changed**. Found by the R32 independent audit and now measured by the script (same-rule opacity).

## Opacity states not assessed (listed by the tool; follow-up for the web owner)

The script lists opacity states set by a selector that has no colour of its own (a parent/group dim, a hover rule or a state) — **not in the 20-pair pass/fail count**; WCAG applies to the rendered text, so these need a rendered check or a state-by-state review:

| Selector | Opacity | What it dims | Effective contrast if the dimmed text is `--ink` / `--soft` (light / dark) |
| --- | --- | --- | --- |
| `.graph-key .off` | 0.4 | graph legend toggle buttons that are off (text `--soft`) | − / `--soft`: **1.74 / 2.05** |
| `.prop:is(:hover, :focus-within) > .value > .change` and `.prop > .value > .change` | 0.7 | hover/touch-revealed “change” control (base `color:var(--soft); opacity:0`, so hidden by default) | − / `--soft`: **2.91 / 3.71** |
| `.alike .off > :not(input)` | 0.55 | unticked rows in the review “alike” choices (`review.tsx:439`) | `--ink`: **3.69 / 5.10**; `--soft`: **2.21 / 2.77** |
| `.would .off` | 0.5 | unticked “pages the agent would write” rows (`brief-window.tsx:183`) | `--ink`: **3.19 / 4.44**; `--soft`: **2.05 / 2.52** |
| `.pk [aria-checked=false]` | 0.55 | rows of the `.pk` list (selector not found in current web TS/TSX — possibly legacy CSS) | `--ink`: **3.69 / 5.10**; `--soft`: **2.21 / 2.77** |
| `.kind-lock` | 0.45 | lock icon (non-text; `kinds/has.tsx:57`) | not a text pair |

- **Disabled selectors (6 rules) are WCAG-exempt and not assessed:** `.switch:disabled` (.5), `.menu [data-disabled]` (.5), `.button:disabled` (.5), `.examples button:disabled` (.5), `.asks :is(.solid,.line):disabled` (.5), `.ck:disabled` (.45).
- **Hidden by default (`opacity:0`, 2 rules, not assessed):** `.adds`, `.prop > .value > .change` (shown by hover/touch as above).
- `.review-answers kbd` sets `color: inherit; opacity:.75` — measured as `--ink @ opacity 0.75`, **7.00 / 8.39 PASS** (in the 20 pairs).

The estimates blend the named token over `--bg`; the actual rendered text colour inside a dimmed group can differ (e.g. `--soft` secondary text inside `.pk` rows), and anti-aliasing is not modelled. These are recorded as follow-up, not as new counted findings; C-2 is the one same-rule opacity pair the tool can measure exactly.

## Rendered-pixel spot checks (`pixel-check.txt`, Pillow; R25 release-artifact screenshots)

- Light Today (`today-baseline.png`): page background **#ffffff**; “Look at it” button fill **#1f5fbf**, label pixels **#ffffff** → matches `--bg`, `--act`, `--on`; computed pair 6.09:1.
- Dark Today (`today-dark.png`): page background **#191919**; button fill **#7fb0f5**, label pixels **#0f1f36** → matches tokens; computed pair 7.43:1.
- Flat fills only. **Anti-aliased text pixels, focus rings, disabled states, group/opacity states (table above), and the 200% text reflow's contrast were not measured**; placeholder CSS rules are measured (C-1, C-2), but their rendered pixels are not. Only the Today/“Look at it” region was spot-checked.

## Coverage and skips

- 20 distinct text/background pairs resolved from the 243 colour rules (18 opaque + 2 same-rule opacity): **18 pass AA, 2 below (C-1, C-2)**. 7 opacity-state selector rules are listed above and not assessed; 6 disabled-selector rules are WCAG-exempt.
- Not assessed (reported by the script): 5 rules with `background: none`, 3 rules where `--on` text sits on a coloured surface set by another rule, 1 dynamic `--dot` (graph dots), 1 `color-mix(...)`, 1 unresolved `light-dark(...)` with a `color-mix` side, 2 rules hidden with `opacity:0`. `inherit` colour rules are treated as the body `--ink` (documented assumption).
- This is a **computed-from-tokens** audit (+ same-rule opacity) plus flat-fill spot checks — **not** a rendered-text contrast measurement, not an axe/DOM audit in a browser, not a human a11y review, not TalkBack/VoiceOver, not the sub-48 dp hit-area issue (still open from R25), and not every screen (the CSS is global, the pixel checks are Today only).

## Evidence

`contrast.txt` (report table, exit 0), `contrast.json` (machine-readable: tokens/pairs/skips/opacityStates/rows; revised R32), `pixel-check.txt` (unchanged), and the harness script `mobile/harness/web-shell-contrast.mjs`. Verified in R32: `node mobile/harness/web-shell-contrast.mjs` → 20 pairs, 18 pass, 2 below; `--json`; `--check` exits 1 while C-1/C-2 are open. `cargo xtask check` unaffected (the script is informational).
