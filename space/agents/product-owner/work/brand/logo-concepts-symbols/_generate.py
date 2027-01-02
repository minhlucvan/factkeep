#!/usr/bin/env python3
"""Generate ten symbol-only Kepcove logo concepts (no letters, no letterforms)
and the contact sheet.

Run:
    python3 _generate.py
Render SVG to PNG with sips (or any SVG renderer).

Concept art only. No wordmark is part of these marks; typography is a separate
asset. No user testing, no trademark clearance, no production files.
"""

from pathlib import Path
from html import escape

HERE = Path(__file__).resolve().parent

PAPER = "#F6F1E7"
INK = "#1E2A2A"
COVE = "#2F5D62"
MOSS = "#7A8B6F"
CLAY = "#C97C5D"
MIST = "#D9E2DD"
SOFT = "#5B6663"

SANS = "Helvetica, Arial, sans-serif"
SERIF = "Georgia, 'Times New Roman', serif"


def text(x, y, value, size=16, fill=INK, weight=400, anchor="start", family=SANS, spacing=None):
    sp = f' letter-spacing="{spacing}"' if spacing is not None else ""
    return (
        f'<text x="{x}" y="{y}" font-family="{family}" font-size="{size}" '
        f'font-weight="{weight}" fill="{fill}" text-anchor="{anchor}"{sp}>{escape(value)}</text>'
    )


def tile(x, y, size, bg, mark, rx=44):
    return (
        f'<g transform="translate({x},{y}) scale({size / 200})">'
        f'<rect width="200" height="200" rx="{rx}" fill="{bg}"/>'
        f'<g>{mark}</g></g>'
    )


# ---------------------------------------------------------------------------
# Ten marks in a 200 x 200 tile space. No letters, no letterforms.
# ---------------------------------------------------------------------------


def margin_ledger():
    """A margin rule, three ledger rows and a source dot in the margin.

    The dot sits on the rule at the middle row, not above it, so the mark
    does not read as a lower-case i.
    """
    return (
        f'<line x1="56" y1="58" x2="56" y2="148" stroke="{PAPER}" stroke-width="7.5" stroke-linecap="round"/>'
        f'<circle cx="56" cy="100" r="8.5" fill="{CLAY}"/>'
        f'<line x1="82" y1="74" x2="136" y2="74" stroke="{MIST}" stroke-width="7" stroke-linecap="round"/>'
        f'<line x1="82" y1="100" x2="160" y2="100" stroke="{PAPER}" stroke-width="7.5" stroke-linecap="round"/>'
        f'<line x1="82" y1="126" x2="118" y2="126" stroke="{MIST}" stroke-width="7" stroke-linecap="round"/>'
    )


def cove_basin():
    """Two banks hold a ledger line and its source dot: a sheltered record."""
    return (
        f'<path d="M92 40 C60 60 48 92 56 122 C62 146 80 160 102 166" fill="none" stroke="{PAPER}" '
        f'stroke-width="8.5" stroke-linecap="round"/>'
        f'<path d="M150 52 C132 70 124 94 130 118 C134 136 144 150 160 160" fill="none" stroke="{MIST}" '
        f'stroke-width="7.5" stroke-linecap="round"/>'
        f'<line x1="78" y1="106" x2="132" y2="106" stroke="{PAPER}" stroke-width="5.5" stroke-linecap="round"/>'
        f'<circle cx="104" cy="106" r="8.5" fill="{CLAY}"/>'
    )


def kept_lines():
    """Four ledger rows; one row carries the source dot at its end."""
    return (
        f'<line x1="50" y1="62" x2="132" y2="62" stroke="{MIST}" stroke-width="7" stroke-linecap="round"/>'
        f'<line x1="50" y1="88" x2="154" y2="88" stroke="{PAPER}" stroke-width="7.5" stroke-linecap="round"/>'
        f'<circle cx="164" cy="88" r="7.5" fill="{CLAY}"/>'
        f'<line x1="50" y1="114" x2="120" y2="114" stroke="{MIST}" stroke-width="7" stroke-linecap="round"/>'
        f'<line x1="50" y1="140" x2="100" y2="140" stroke="{MIST}" stroke-width="7" stroke-linecap="round"/>'
    )


def cove_notch():
    """A page with a bay cut into its edge; the source dot sits in the bay."""
    return (
        f'<rect x="52" y="42" width="100" height="116" rx="18" fill="{PAPER}"/>'
        f'<circle cx="154" cy="100" r="30" fill="{INK}"/>'
        f'<circle cx="134" cy="100" r="8.5" fill="{CLAY}"/>'
    )


def folded_page():
    """A kept page with a folded corner; the source dot marks the fold's side."""
    return (
        f'<path d="M54 42 H124 L146 64 V158 H54 Z" fill="{PAPER}"/>'
        f'<path d="M124 42 V64 H146 Z" fill="{MIST}"/>'
        f'<circle cx="100" cy="96" r="8.5" fill="{CLAY}"/>'
    )


def kept_place():
    """A bookmark whose notch is a small cove; one source dot above it."""
    return (
        f'<path d="M72 38 H128 V158 C118 158 112 144 100 144 C88 144 82 158 72 158 Z" fill="{PAPER}"/>'
        f'<circle cx="100" cy="68" r="8.5" fill="{CLAY}"/>'
    )


def filed_seal():
    """A seal with a source dot and two ledger rules beneath; no checkmark."""
    return (
        f'<circle cx="100" cy="82" r="56" fill="none" stroke="{PAPER}" stroke-width="6"/>'
        f'<circle cx="100" cy="82" r="40" fill="none" stroke="{MIST}" stroke-width="2.5"/>'
        f'<circle cx="100" cy="82" r="11" fill="{CLAY}"/>'
        f'<line x1="64" y1="156" x2="136" y2="156" stroke="{MIST}" stroke-width="3" stroke-linecap="round"/>'
        f'<line x1="82" y1="166" x2="142" y2="166" stroke="{MIST}" stroke-width="3" stroke-linecap="round"/>'
    )


def the_binding():
    """Two bound loops hold one source dot: a record bound, a word kept."""
    return (
        f'<rect x="40" y="58" width="100" height="58" rx="29" fill="none" stroke="{PAPER}" stroke-width="7"/>'
        f'<rect x="78" y="78" width="82" height="78" rx="39" fill="none" stroke="{MIST}" stroke-width="7"/>'
        f'<circle cx="100" cy="100" r="8.5" fill="{CLAY}"/>'
    )


def the_nib():
    """A pen nib with a Clay breather hole and slit: the word, kept."""
    return (
        f'<path d="M74 50 H126 C130 78 126 104 118 124 C112 140 106 152 100 164 '
        f'C94 152 88 140 82 124 C74 104 70 78 74 50 Z" fill="{PAPER}"/>'
        f'<circle cx="100" cy="94" r="8.5" fill="{CLAY}"/>'
        f'<line x1="100" y1="103" x2="100" y2="152" stroke="{INK}" stroke-width="4" stroke-linecap="round"/>'
    )


def receipt_stub():
    """A receipt stub with serrated edge and one source dot: a fact's receipt."""
    return (
        f'<path d="M62 36 H138 V148 L124 158 L110 148 L96 158 L82 148 L68 158 L62 148 Z" fill="{PAPER}"/>'
        f'<circle cx="100" cy="70" r="8.5" fill="{CLAY}"/>'
    )


CONCEPTS = [
    {
        "id": 1,
        "slug": "01-margin-ledger",
        "name": "Margin Ledger",
        "bg": INK,
        "mark": margin_ledger,
        "lines": ["Lề và dòng sổ;", "nguồn ở chấm lề."],
    },
    {
        "id": 2,
        "slug": "02-cove-basin",
        "name": "Cove Basin",
        "bg": INK,
        "mark": cove_basin,
        "lines": ["Hai bờ giữ dòng sổ;", "chấm nguồn ở giữa vịnh."],
    },
    {
        "id": 3,
        "slug": "03-kept-lines",
        "name": "Kept Lines",
        "bg": INK,
        "mark": kept_lines,
        "lines": ["Những dòng được giữ;", "một dòng có nguồn."],
    },
    {
        "id": 4,
        "slug": "04-cove-notch",
        "name": "Cove Notch",
        "bg": INK,
        "mark": cove_notch,
        "lines": ["Trang có khuyết vịnh;", "nguồn nằm trong vịnh."],
    },
    {
        "id": 5,
        "slug": "05-folded-page",
        "name": "Folded Page",
        "bg": INK,
        "mark": folded_page,
        "lines": ["Trang được gấp giữ;", "dấu nguồn ở nếp gấp."],
    },
    {
        "id": 6,
        "slug": "06-kept-place",
        "name": "Kept Place",
        "bg": INK,
        "mark": kept_place,
        "lines": ["Dải giữ chỗ đọc;", "khuyết vịnh và chấm nguồn."],
    },
    {
        "id": 7,
        "slug": "07-filed-seal",
        "name": "Filed Seal",
        "bg": INK,
        "mark": filed_seal,
        "lines": ["Dấu lưu hồ sơ;", "nguồn ở giữa con dấu."],
    },
    {
        "id": 8,
        "slug": "08-the-binding",
        "name": "The Binding",
        "bg": INK,
        "mark": the_binding,
        "lines": ["Hai vòng buộc một bản ghi;", "giữ lời, giữ nguồn."],
    },
    {
        "id": 9,
        "slug": "09-the-nib",
        "name": "The Nib",
        "bg": INK,
        "mark": the_nib,
        "lines": ["Ngòi bút giữ lời;", "chấm nguồn là lỗ thở."],
    },
    {
        "id": 10,
        "slug": "10-receipt-stub",
        "name": "Receipt Stub",
        "bg": INK,
        "mark": receipt_stub,
        "lines": ["Biên lai của một sự thật;", "chấm nguồn ở đầu biên lai."],
    },
]


def palette(cx=395, cy=548):
    colors = [("Paper", PAPER), ("Ink", INK), ("Cove", COVE), ("Moss", MOSS), ("Clay", CLAY), ("Mist", MIST)]
    out = []
    for i, (name, value) in enumerate(colors):
        x = cx + i * 52
        stroke = f' stroke="{MIST}" stroke-width="1.5"' if name in ("Paper", "Mist") else ""
        out.append(f'<circle cx="{x}" cy="{cy}" r="11" fill="{value}"{stroke}/>')
        out.append(text(x, cy + 24, name, 9, SOFT, anchor="middle"))
    return "".join(out)


def small_sizes(concept, x=70, y=470):
    out = [text(x, y - 12, "SMALL SIZES", 10.5, MOSS, spacing=1.3)]
    for size, dx in [(48, 0), (32, 60), (24, 104), (16, 140)]:
        out.append(tile(x + dx, y, size, concept["bg"], concept["mark"]()))
    return "".join(out)


def concept_svg(concept, path):
    c = concept
    n = c["id"]
    mark = c["mark"]()
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="760" viewBox="0 0 1200 760" role="img" aria-label="Kepcove symbol concept {n}: {escape(c["name"])}">',
        f'<rect width="1200" height="760" fill="{PAPER}"/>',
        f'<rect width="1200" height="10" fill="{COVE}"/>',
        text(70, 62, "KEPCOVE / SYMBOL CONCEPTS", 13, MOSS, spacing=2.4),
        text(1130, 62, f"{n:02d} / 10", 13, MOSS, anchor="end", spacing=1.2),
        tile(70, 140, 270, c["bg"], mark),
        text(395, 200, c["name"], 42, INK, weight=700),
        text(395, 236, "SYMBOL-ONLY · NO LETTERS · NO LETTERFORMS", 11.5, MOSS, spacing=1.4),
        text(395, 290, c["lines"][0], 18, INK),
        text(395, 316, c["lines"][1], 18, INK),
        text(395, 366, "CLAY DOT = SOURCE / HUMAN MARK", 11, COVE, weight=700, spacing=1.1),
        text(395, 388, "PAPER + MIST = RECORD / LEDGER / PAGE", 11, COVE, spacing=1.1),
        text(395, 410, "The wordmark is a separate typographic asset.", 12, SOFT),
        small_sizes(c, y=470),
        palette(cy=548),
        f'<line x1="70" y1="680" x2="1130" y2="680" stroke="{MIST}" stroke-width="1.5"/>',
        text(70, 708, "DRAFT FOR OWNER REVIEW · 02 JAN 2027 · CONCEPT ART, NOT FINAL IDENTITY · NO WORDMARK IN THESE MARKS", 10.5, SOFT, spacing=0.8),
        text(1130, 708, f"KEPCOVE / SYMBOL {n:02d}", 10.5, SOFT, anchor="end", spacing=1.2),
        "</svg>",
    ]
    path.write_text("\n".join(parts), encoding="utf-8")


def contact_svg(path):
    W, H = 1600, 920
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="Kepcove: ten symbol-only logo concepts, no letters">',
        f'<rect width="{W}" height="{H}" fill="{PAPER}"/>',
        f'<rect width="{W}" height="10" fill="{COVE}"/>',
        text(55, 84, "Kepcove · 10 symbol concepts", 52, INK, weight=700, family=SERIF, spacing=-1),
        text(58, 124, "No letters. No letterforms. Only the mark.", 20, COVE),
        text(58, 154, "SYMBOL-ONLY EXPLORATION · 02 JAN 2027 · DRAFT FOR OWNER REVIEW", 11.5, MOSS, spacing=1.5),
        f'<line x1="55" y1="174" x2="1545" y2="174" stroke="{MIST}" stroke-width="1.5"/>',
    ]
    left, cell, gap = 45, 286, 20
    for i, c in enumerate(CONCEPTS):
        col, row = i % 5, i // 5
        cx = left + col * (cell + gap) + cell / 2
        top = 195 if row == 0 else 530
        parts.append(tile(cx - 75, top, 150, c["bg"], c["mark"]()))
        parts.append(text(cx, top + 190, f"{c['id']:02d} · {c['name']}", 15.5, INK, weight=700, anchor="middle"))
        parts.append(text(cx, top + 214, c["lines"][0], 11.4, SOFT, anchor="middle"))
        parts.append(text(cx, top + 230, c["lines"][1], 11.4, SOFT, anchor="middle"))
    parts.extend(
        [
            text(55, 812, "SHORTLIST TO TEST: 01 MARGIN LEDGER · 04 COVE NOTCH · 02 COVE BASIN · ICON ALTERNATIVES: 03, 06", 12.5, COVE, weight=700, spacing=1.1),
            f'<line x1="55" y1="850" x2="1545" y2="850" stroke="{MIST}" stroke-width="1.5"/>',
            text(55, 878, "ICON TILES AT 150 PX · NO WORDMARK IN THE MARKS · TYPE IS A SEPARATE ASSET · LEGAL CLEARANCE PENDING", 10.5, SOFT, spacing=0.7),
            text(1545, 878, "KEPCOVE / SYMBOLS 01–10", 10.5, SOFT, anchor="end", spacing=1.2),
            "</svg>",
        ]
    )
    path.write_text("\n".join(parts), encoding="utf-8")


def main():
    for c in CONCEPTS:
        concept_svg(c, HERE / f"{c['slug']}.svg")
    contact_svg(HERE / "kepcove-symbol-concepts.svg")
    print(f"Wrote {len(CONCEPTS)} symbol SVGs and the contact sheet to {HERE}")


if __name__ == "__main__":
    main()
