# Rune pilot — can the editor and the graph work natively? (2 Jan 2027)

**Status: pilot done; headless results good, but the owner tried the live pilot on 2 Jan 2027 and found it “not really good” — verdict: HOLD Rune (downgraded from “GO for a serious try”).** Both “make or break” complex pieces work well enough to justify a real trial: a **rich-text page editor** (headings, paragraphs, bullets, quote, code block; bold/italic/link marks; toolbar; undo/redo; HTML export; dark theme) and an **interactive graph** (30 nodes / 39 edges, force-directed layout, labels, click-select, node drag, background pan, zoom, dark). Verified headlessly with five rendered scenes and three `Runtime` interaction tests — all green. This does not change the 1.0 web-shell path; it is evidence for a **time-boxed vertical-slice trial**. Following the first evaluation in [rune-evaluation.md](rune-evaluation.md).

**Tested:** Rune `dev` rev `4be74ac979be55dcb3867abfc9e7f08f7c3e635f` (2 Jan 2027), macOS arm64, headless Metal, debug build. Rune pins Rust 1.99.1; built with 1.99.0 (`RUSTUP_TOOLCHAIN=1.99.0`) and worked. Not tested: iOS/Android (no Xcode here; Android toolchain removed), real phone, VoiceOver/TalkBack, Vietnamese IME, large graphs.

## What was built

[mobile/pilot/rune-fk](../../../mobile/pilot/rune-fk/README.md) — one Rune app, 566 lines including tests, five scenes: `editor`, `editor-dark`, `graph`, `graph-dark`, `graph-selected`. Outputs in `mobile/pilot/rune-fk/snapshots/` and `mobile/pilot/rune-fk/tree/`.

## Editor — works well

![Editor, light](../../../mobile/pilot/rune-fk/snapshots/editor.png)
![Editor, dark](../../../mobile/pilot/rune-fk/snapshots/editor-dark.png)

- **Sample page:** 16 lines / 514 chars — H2 and H3 headings, paragraphs, three bullet items, a quote with a left bar, a two-line code block, bold on *started, boiled, poured*, italic on *with a date*, a blue link on *kettle note*. Toolbar: B, I, U, S, inline code, H2, bullet, numbered, quote, code block, undo, redo. Readout: active marks, selection range, char/line count, `to_html()` preview (760 chars, `<h2>…<p>…` etc. — export includes the blocks).
- **Verified by tests** (`cargo test -p fk-pilot`, 3 passed): `bold_button_marks_the_selection` (select “note”, click B → `has_mark(Bold)` true); `heading_button_switches_blocks_on_and_off` (first press clears headings, second makes every line Heading(2)).
- **What Rune gives:** `rune-edit` `TextEdit` with marks **Bold, Italic, Underline, Strike, Code, Link, Pill (mentions/inline images), Color**; blocks **Paragraph, Bullet, Numbered, Quote, Code, Heading(1–6), Rule**; IME composition, multi-caret, undo/redo groups, selection, HTML import/export, spellcheck, rich clipboard (HTML/RTF; `rich-clipboard` example), floating selection bar over `field_selection_rects`. Rendering in both themes is clean and looks like the web product.
- **Gaps / notes:**
  - `text_input` needs `.color(t.text)` — without it body text was invisible on the card (fixed in the pilot; small trap).
  - `from_html` imports `p/div/br/ul/ol/li/blockquote/pre` + inline marks, **not `h1–h6`**; heading blocks are set through `blocks`/`set_blocks` (or built with `from_parts`) — `to_html` exports them.
  - Marks/blocks are a fixed set: **no tables**, no block-level images (inline images via Pills or `<img>` mapping); Tiptap extras — tables, mentions UI, comment threads, drag handles, custom node views — would be app work.
  - The pilot's block buttons set blocks for the whole document (simplification). Per-selection block formatting is app logic on top of `blocks()`/`set_blocks`; not built here.
  - IME composition was not exercised headlessly (API exists; Rune's `web-hello` has IME proofs) — must be tested on device, especially Vietnamese/emoji input.

## Graph — works well

![Graph, light](../../../mobile/pilot/rune-fk/snapshots/graph.png)
![Graph, dark](../../../mobile/pilot/rune-fk/snapshots/graph-dark.png)
![Graph, selected](../../../mobile/pilot/rune-fk/snapshots/graph-selected.png)

- **30 nodes / 39 edges** (20 pages, 5 people, 5 ideas), deterministic Fruchterman–Reingold layout in app code (160 iterations, ~60 lines). Edges via `Shape::stroke`; 18-gon nodes via `Shape::fill`; colours by kind; labels as absolutely positioned `text`; selected node gets a ring + “selected: Kettle (page)” readout; controls −, +, Reset.
- **Verified by test** `graph_click_selects_node_drag_moves_it_pan_and_zoom_work`: click selects the node under the pointer; dragging it (+30, +20 px) moves it exactly (+30, +20); dragging the background (+40, +10) pans by that delta; the zoom button sets 1.25×.
- **What Rune gives:** `Shape` vector drawing (fills, strokes, lines, rects, rounded rects, cubic/quadratic paths, SVG 2 path data, compound fills, gradients); pointer gestures (`on_drag` with element-local coordinates and deltas, `on_any_press`, `on_pointer_move_local`); springs/motion; headless rendering.
- **Costs / gaps:** no built-in graph widget or force layout — graph is app code (ours: ~60 lines layout + ~90 lines drawing/interaction); label placement and hit-testing are app-side; dense labels overlap slightly (cosmetic — tune spacing or LOD); big-graph performance and pan/zoom smoothness were not measured; graph animation not used yet.

## Headless & agent tooling — strong fit

- `--snap file.png` rendered all five scenes; `--tree file.json` writes the element tree (**46 KB** editor, **67 KB** graph; paths, roles, rects, labels); `--list-scenes` lists the scenes; `cargo test -p fk-pilot` ran the interaction tests in 0.05 s via `Runtime::new` + `pointer_down/up/move` + `find(key)` + `state`.
- This maps naturally onto our existing evidence pipeline (spec states → snapshots → trees → scripted interaction).
- Debug-build first-frame figures (headless, Metal): editor ~99–105 ms, graph ~58–60 ms; GPU init 450–790 ms; 741–786 instances. **Not** a performance claim for phones or steady state.

## Costs & risks observed

- **Pre-release:** pin a `dev` rev (`4be74ac…`); 74-crate workspace; Rune clone 489 MB; debug `target/` **9.7 GB**; first build (hello, fresh cargo home) **1 m 12 s**; `rune-cli` (`rune new/dev/bundle`) exists.
- **Toolchain:** Rune's `rust-toolchain.toml` wants 1.99.1; 1.99.0 compiled and ran fine (override).
- **Not tested:** iOS/Android builds, a real device, VoiceOver/TalkBack, Vietnamese IME, Tiptap-parity features, large-graph performance, app size/binary. The web product stays React (Rune's web target is experimental canvas/WebGPU).

## Owner's live try — 2 Jan 2027

After the headless pilot, the owner ran the windowed app (`./target/debug/fk-pilot`) and reported: **“it not really good”** (no further detail recorded at the time of writing). This is the owner's first-hand impression of the live app and outweighs the static snapshots. **Verdict is therefore downgraded to HOLD.**

Possible causes to separate before drawing a conclusion about Rune itself (not yet checked):

- the binary given to the owner was an **unoptimised debug build** (Rune is a GPU UI; debug can feel much worse than release);
- **pilot roughness** — e.g. the toolbar's active state lights up for any block type in the document and its block buttons rewrite every line rather than the current selection; graph labels overlap in dense spots;
- **framework gaps** — editor feel (caret/selection/IME), graph interaction, rendering scale on Retina, or window polish.

**Recommendation now:** do not start a vertical slice or change the 1.0 web-shell/Tauri path on this evidence; first reproduce the owner's try, build a **release** profile, and fix the obvious pilot roughness (per-selection blocks, caret-based active state). Revisit only if the live feel turns out to be a debug/pilot artifact.

## Verdict & next step

**Give it a try.** The editor and the graph — the two things that had to be good — both worked well and quickly (built, rendered and tested in this session). The open question is no longer “can Rune do a good editor/graph” but “can we port Factkeep's whole UI, with Tiptap parity, accessibility, Vietnamese IME and devices, in a reasonable time”.

Recommended: **a time-boxed vertical slice (1–2 weeks)**, after or parallel to 1.0 — Today, Page (read + edit) and Graph against the real Rust core/`/v1` and `mobile/design/tokens.json`; then Android emulator + iPhone (needs Xcode + device); measure porting speed, editor parity gaps, VoiceOver/TalkBack, IME, startup/size. Then GO (native Rune app for Android + iOS + desktop) or NO-GO (keep web-shell + Tauri). If GO, that is a direction change: a native app replacing the web-shell mobile + Tauri desktop, with the browser web app staying React.

**1.0 stays on the current web-shell path.** This pilot does not change it; the goal stays blocked on the owner-only gate and 1.0 is not claimed.

## Files

- Pilot: [mobile/pilot/rune-fk/README.md](../../../mobile/pilot/rune-fk/README.md), `src/main.rs` (566 lines incl. 3 tests), `Cargo.toml` (pinned Rune rev), `snapshots/` (5 PNGs), `tree/` (2 JSON element trees).
- Prior evaluation: [rune-evaluation.md](rune-evaluation.md).
