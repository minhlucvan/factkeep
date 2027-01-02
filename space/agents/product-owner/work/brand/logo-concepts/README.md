# Kepcove logo concepts · files

> **Historical reference (updated 02/01/2027):** the owner asked for concepts **without letters/letterforms**. This letterform set (chữ K/monogram) is kept for reference only and is no longer the active direction. The current set is [../logo-concepts-symbols.md](../logo-concepts-symbols.md) · [contact sheet](../logo-concepts-symbols/kepcove-symbol-concepts.png) · [files](../logo-concepts-symbols/). Do not mix the K/monogram marks into the new symbol set.

**Status:** concept art for owner review, 02/01/2027. Not a final identity. No user testing, no trademark clearance, no font license chosen. Wordmark/serif K use Georgia as a placeholder.

- Read the rationale, meanings and scores: [../logo-concepts.md](../logo-concepts.md)
- Read the research: [../logo-research.md](../logo-research.md)
- Contact sheet: [kepcove-logo-concepts.png](kepcove-logo-concepts.png) · [kepcove-logo-concepts.svg](kepcove-logo-concepts.svg)

## Files

- `kepcove-logo-concepts.svg` / `.png` — all 10 concepts and the shortlist line
- `01-the-margin` — The Margin
- `02-cove-monogram` — Cove Monogram
- `03-kept-line` — Kept Line
- `04-quoted-k` — Quoted K
- `05-cove-mouth` — Cove Mouth
- `06-two-banks` — Two Banks
- `07-bookmark-cove` — Bookmark Cove
- `08-ledger-seal` — Ledger Seal
- `09-the-kept-word` — The Kept Word
- `10-keep-key` — Keep Key

Each concept has an SVG (editable) and a PNG (1200 × 760 preview). The generator is `_generate.py`; it writes the ten SVG files and the contact sheet. PNGs were rendered with macOS `sips`:

```sh
python3 _generate.py
for f in 0*.svg 10-*.svg kepcove-logo-concepts.svg; do
  sips -s format png "$f" --out "${f%.svg}.png"
done
```

Any SVG renderer works; another renderer may substitute fonts. The PNGs show the current reference rendering.

## Limits

- Not production artwork: no outlined wordmark, no chosen typeface, no mono/dark/light production set, no clear-space/size spec, no legal clearance.
- Do not publish, ship, or use as an app icon/favicon until the owner approves the direction and legal/creative review is done.
- The palette follows the brand book: Paper `#F6F1E7`, Ink `#1E2A2A`, Cove `#2F5D62`, Moss `#7A8B6F`, Clay `#C97C5D`, Mist `#D9E2DD`.
