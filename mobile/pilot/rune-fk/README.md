# Factkeep × Rune pilot — editor + graph

A small pilot to judge whether the complex parts of Factkeep's UI — the rich-text page editor and the interactive graph — can work well natively in [Rune](https://github.com/anomalyco/rune) (a pre-release Rust GPU UI framework). See [the pilot report](../../../docs/research/mobile/rune-pilot.md) for findings and the recommendation.

One Rune app, five scenes (`editor`, `editor-dark`, `graph`, `graph-dark`, `graph-selected`), 566 lines including tests.

## What it shows

- **Editor:** a `TextEdit` rich-text field (`text_input`) with heading, paragraph, bullet list, quote and code blocks; bold, italic and link marks; a toolbar (B/I/U/S, inline code, H2, bullet, numbered, quote, code block, undo/redo); live marks/selection/char count and the exported `to_html()`.
- **Graph:** 30 nodes (pages, people, ideas) and 39 edges with a deterministic force-directed layout, edges drawn with `Shape::stroke`, 18-gon nodes with `Shape::fill`, labels as absolutely positioned `text`; click to select, drag a node, drag the background to pan, and zoom buttons.
- **Headless:** `--snap` renders PNGs, `--tree` dumps the element tree as JSON, `--list-scenes` lists scenes. `snapshots/` and `tree/` in this folder are the outputs from the tested rev.

## Tested

Rune `dev` rev `4be74ac979be55dcb3867abfc9e7f08f7c3e635f` (2 Jan 2027), macOS arm64, headless (Metal). Built with Rust 1.99.0; Rune's `rust-toolchain.toml` asks for 1.99.1, so either install that or use `RUSTUP_TOOLCHAIN=1.99.0`.

```bash
cargo test -p fk-pilot            # 3 passed: bold on a selection, heading block toggle, graph select/drag/pan/zoom
cargo run -p fk-pilot -- --snap editor.png --scene editor
cargo run -p fk-pilot -- --snap graph.png --scene graph
cargo run -p fk-pilot -- --tree graph-tree.json --scene graph
cargo run -p fk-pilot -- --list-scenes
```

## Try it

From this folder (the `Cargo.toml` pins Rune's git rev and opts out of the repo workspace):

```bash
./target/debug/fk-pilot          # prebuilt debug binary from the validation run: opens the window
# or
cargo run                         # builds if needed (~9 min first time: cargo clones the full Rune repo, 704 MB; target/ ~3.6 GB)
cargo test                        # 3 interaction tests
cargo run -- --snap editor.png --scene editor     # headless renders
cargo run -- --tree graph-tree.json --scene graph  # element tree JSON
```

In the window: **Editor** / **Graph** tabs and **Dark** / **Light** in the top bar. Editor: click in the text; select a word and press B / I / U / S / code / H2 / list / quote / code block; Undo/Redo. Graph: click a node to select it, drag a node, drag the background to pan, − / + / Reset. The default window opens on the editor at 1120×820.

Standalone build was verified on 2 Jan 2027 (Rust 1.99.0, macOS arm64): `cargo build` 8m57s first time, `target/` 3.6 GB, headless scenes reproduced. Running inside a Rune checkout (copy `examples/fk-pilot` there, add `"examples/fk-pilot"` to the workspace members and use `rune = { workspace = true, default-features = true }`) also works and was how the first pilot was built.
