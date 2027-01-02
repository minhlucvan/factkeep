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

Running it inside a Rune checkout (copy `examples/fk-pilot` there, add `"examples/fk-pilot"` to the workspace members and use `rune = { workspace = true, default-features = true }`) is what was tested; the `Cargo.toml` here pins the git rev for a standalone run.
