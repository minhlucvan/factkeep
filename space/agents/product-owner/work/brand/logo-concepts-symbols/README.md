# Kepcove symbol concepts · files

**Status:** concept art for owner review, 02/01/2027. **Symbol-only: no letters, no letterforms, no wordmark inside the marks.** Not a final identity. No user testing, no trademark clearance, no font chosen. The wordmark and typography are a separate asset, not part of these marks.

- Read the rationale, meanings and scores: [../logo-concepts-symbols.md](../logo-concepts-symbols.md)
- Read the symbol-only research addendum: [../logo-research-symbols.md](../logo-research-symbols.md)
- Contact sheet: [kepcove-symbol-concepts.png](kepcove-symbol-concepts.png) · [kepcove-symbol-concepts.svg](kepcove-symbol-concepts.svg)
- Older letterform set (historical reference, not the active direction): [../logo-concepts.md](../logo-concepts.md) · [../logo-concepts/](../logo-concepts/)

## Files

- `kepcove-symbol-concepts.svg` / `.png` — all 10 symbols, the shortlist line and the labels
- `01-margin-ledger` — Margin Ledger
- `02-cove-basin` — Cove Basin
- `03-kept-lines` — Kept Lines
- `04-cove-notch` — Cove Notch
- `05-folded-page` — Folded Page
- `06-kept-place` — Kept Place
- `07-filed-seal` — Filed Seal
- `08-the-binding` — The Binding
- `09-the-nib` — The Nib
- `10-receipt-stub` — Receipt Stub

Each concept has an SVG (editable) and a PNG (1200 × 760 presentation page). The generator is `_generate.py`; it writes the ten SVG files and the contact sheet. PNGs were rendered with macOS `sips`:

```sh
python3 _generate.py
for f in 0*.svg 10-*.svg kepcove-symbol-concepts.svg; do
  sips -s format png "$f" --out "${f%.svg}.png"
done
```

Any SVG renderer works; another renderer may substitute fonts. The PNGs show the current reference rendering.

## Read the files correctly

- The marks themselves contain **no text and no letters**. The title, concept names and Vietnamese meaning lines on each page/contact sheet are **documentation labels**, not logo artwork.
- The wordmark "Kepcove" appears only as a typographic heading in the presentation; it is not part of any symbol and is not a lockup proposal.
- Each concept SVG is a presentation page with the mark, labels and palette. A production file would isolate the mark tile and remove all page text.

## Limits

- Not production artwork: no chosen typeface, no outlined wordmark, no lockup, no mono/dark/light production set, no clear-space/size spec, no legal clearance.
- Do not publish, ship or use as an app icon/favicon until the owner approves the direction and legal/creative review is done.
- The palette follows the brand book: Paper `#F6F1E7`, Ink `#1E2A2A`, Cove `#2F5D62`, Moss `#7A8B6F`, Clay `#C97C5D`, Mist `#D9E2DD`.
- Concept labels are in English and meaning lines in Vietnamese for review. Those labels are not part of the mark and are not final naming.
