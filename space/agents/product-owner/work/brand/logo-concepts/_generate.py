#!/usr/bin/env python3
"""Generate the ten Kepcove logo concepts and the contact sheet.

Run from this directory:
    python3 _generate.py
Then render SVG to PNG with sips (or any SVG renderer).

These are concept drawings, not production artwork. The wordmark, serif K and
type use Georgia as a placeholder; the study is about the ideas and their
shapes, not final lettering or a final typeface.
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
NIGHT = "#111A1A"

SERIF = "Georgia, 'Times New Roman', serif"
SANS = "Helvetica, Arial, sans-serif"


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
# The ten marks, drawn in a 200 x 200 tile space.
# ---------------------------------------------------------------------------


def mark_the_margin():
    """One margin rule + one source dot; the rule and two arms form a K."""
    return (
        f'<line x1="72" y1="62" x2="72" y2="146" stroke="{PAPER}" stroke-width="8" stroke-linecap="round"/>'
        f'<circle cx="72" cy="45" r="8.5" fill="{CLAY}"/>'
        f'<line x1="72" y1="102" x2="126" y2="64" stroke="{MIST}" stroke-width="7.5" stroke-linecap="round"/>'
        f'<line x1="72" y1="102" x2="126" y2="140" stroke="{MIST}" stroke-width="7.5" stroke-linecap="round"/>'
    )


def mark_cove_monogram():
    """Two curved shorelines make the arms of a K; the source sits in the cove."""
    return (
        f'<line x1="64" y1="54" x2="64" y2="148" stroke="{PAPER}" stroke-width="8.5" stroke-linecap="round"/>'
        f'<path d="M64 100 C86 94 108 76 128 58" fill="none" stroke="{MIST}" stroke-width="8.5" stroke-linecap="round"/>'
        f'<path d="M64 100 C86 106 108 124 128 142" fill="none" stroke="{MIST}" stroke-width="8.5" stroke-linecap="round"/>'
        f'<circle cx="104" cy="100" r="7.5" fill="{CLAY}"/>'
    )


def mark_kept_line():
    """The K keeps writing into a ledger rule; the rule ends in a source dot."""
    return (
        f'<line x1="64" y1="52" x2="64" y2="132" stroke="{PAPER}" stroke-width="8.5" stroke-linecap="round"/>'
        f'<line x1="64" y1="94" x2="114" y2="62" stroke="{MIST}" stroke-width="7.5" stroke-linecap="round"/>'
        f'<line x1="64" y1="100" x2="114" y2="132" stroke="{MIST}" stroke-width="7.5" stroke-linecap="round"/>'
        f'<path d="M64 132 C64 148 78 156 96 156 H142" fill="none" stroke="{MIST}" stroke-width="7.5" stroke-linecap="round"/>'
        f'<circle cx="152" cy="156" r="7.5" fill="{CLAY}"/>'
    )


def mark_quoted_k():
    """A serif K and a quiet Clay quotation mark: the word, kept."""
    return (
        f'<text x="44" y="158" font-family="{SERIF}" font-size="138" font-weight="700" fill="{PAPER}">K</text>'
        f'<text x="124" y="78" font-family="{SERIF}" font-size="94" font-weight="700" fill="{CLAY}">&#8220;</text>'
    )


def mark_cove_mouth():
    """An open cove; the source dot arrives through the open mouth."""
    return (
        f'<path d="M132 54 H82 Q56 54 56 80 V120 Q56 146 82 146 H132" fill="none" stroke="{PAPER}" '
        f'stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>'
        f'<circle cx="124" cy="100" r="9" fill="{CLAY}"/>'
    )


def mark_two_banks():
    """Two banks hold one record: the solid bank is the person, the lighter is the agent."""
    return (
        f'<path d="M92 40 C62 58 48 86 54 118 C58 142 76 158 100 164" fill="none" stroke="{PAPER}" '
        f'stroke-width="9" stroke-linecap="round"/>'
        f'<path d="M148 52 C132 70 124 94 130 118 C134 134 144 148 160 158" fill="none" stroke="{MIST}" '
        f'stroke-width="7.5" stroke-linecap="round"/>'
        f'<circle cx="102" cy="102" r="8.5" fill="{CLAY}"/>'
    )


def mark_bookmark_cove():
    """A bookmark whose notch is a cove; the source is the one Clay dot."""
    return (
        f'<path d="M72 40 H128 V156 C118 156 112 142 100 142 C88 142 82 156 72 156 Z" fill="{PAPER}"/>'
        f'<circle cx="100" cy="72" r="8.5" fill="{CLAY}"/>'
    )


def mark_ledger_seal():
    """A filed record: a framed K with ledger rules and one source dot."""
    return (
        f'<rect x="34" y="34" width="132" height="132" rx="24" fill="none" stroke="{MIST}" stroke-width="2.5"/>'
        f'<text x="58" y="134" font-family="{SERIF}" font-size="96" font-weight="700" fill="{PAPER}">K</text>'
        f'<circle cx="136" cy="70" r="7.5" fill="{CLAY}"/>'
        f'<line x1="68" y1="148" x2="132" y2="148" stroke="{MIST}" stroke-width="2.5" stroke-linecap="round"/>'
        f'<line x1="68" y1="156" x2="110" y2="156" stroke="{MIST}" stroke-width="2.5" stroke-linecap="round"/>'
    )


def mark_kept_word():
    """The serif K with a cove curl underneath, ending in the source dot."""
    return (
        f'<text x="52" y="140" font-family="{SERIF}" font-size="126" font-weight="700" fill="{PAPER}">K</text>'
        f'<path d="M46 158 C88 158 128 158 148 150 C156 146 160 138 160 128" fill="none" stroke="{MIST}" '
        f'stroke-width="7" stroke-linecap="round"/>'
        f'<circle cx="160" cy="120" r="7.5" fill="{CLAY}"/>'
    )


def mark_keep_key():
    """A K whose junction is a keyhole: scoped access, kept."""
    return (
        f'<line x1="86" y1="90" x2="136" y2="60" stroke="{PAPER}" stroke-width="7" stroke-linecap="round"/>'
        f'<line x1="86" y1="90" x2="136" y2="124" stroke="{PAPER}" stroke-width="7" stroke-linecap="round"/>'
        f'<circle cx="86" cy="88" r="17" fill="{CLAY}"/>'
        f'<path d="M79 102 H93 L99 154 H73 Z" fill="{CLAY}"/>'
    )


CONCEPTS = [
    {
        "id": 1,
        "slug": "01-the-margin",
        "name": "The Margin",
        "bg": INK,
        "mark": mark_the_margin,
        "lines": ["Lề vở và chấm nguồn:", "ghi chép có dẫn."],
    },
    {
        "id": 2,
        "slug": "02-cove-monogram",
        "name": "Cove Monogram",
        "bg": INK,
        "mark": mark_cove_monogram,
        "lines": ["Hai bờ cong tạo chữ K,", "giữ nguồn trong vịnh."],
    },
    {
        "id": 3,
        "slug": "03-kept-line",
        "name": "Kept Line",
        "bg": INK,
        "mark": mark_kept_line,
        "lines": ["Chữ K viết tiếp thành dòng sổ,", "kết bằng chấm nguồn."],
    },
    {
        "id": 4,
        "slug": "04-quoted-k",
        "name": "Quoted K",
        "bg": INK,
        "mark": mark_quoted_k,
        "lines": ["Chữ K serif và dấu trích dẫn:", "giữ đúng lời."],
    },
    {
        "id": 5,
        "slug": "05-cove-mouth",
        "name": "Cove Mouth",
        "bg": INK,
        "mark": mark_cove_mouth,
        "lines": ["Vịnh mở và chấm nguồn:", "mở cho agent, giữ điều đáng giữ."],
    },
    {
        "id": 6,
        "slug": "06-two-banks",
        "name": "Two Banks",
        "bg": INK,
        "mark": mark_two_banks,
        "lines": ["Hai bờ: người và agent", "cùng giữ một bản ghi."],
    },
    {
        "id": 7,
        "slug": "07-bookmark-cove",
        "name": "Bookmark Cove",
        "bg": INK,
        "mark": mark_bookmark_cove,
        "lines": ["Dải đánh dấu trang có khuyết vịnh", "và chấm nguồn."],
    },
    {
        "id": 8,
        "slug": "08-ledger-seal",
        "name": "Ledger Seal",
        "bg": INK,
        "mark": mark_ledger_seal,
        "lines": ["Dấu lưu hồ sơ: K trong khung tem,", "có dòng sổ."],
    },
    {
        "id": 9,
        "slug": "09-the-kept-word",
        "name": "The Kept Word",
        "bg": INK,
        "mark": mark_kept_word,
        "lines": ["Chữ Kepcove và nét gạch uốn thành vịnh,", "kết bằng chấm."],
    },
    {
        "id": 10,
        "slug": "10-keep-key",
        "name": "Keep Key",
        "bg": INK,
        "mark": mark_keep_key,
        "lines": ["Chữ K và lỗ khóa:", "quyền truy cập có phạm vi."],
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


def small_sizes(concept, x=70, y=480):
    out = [text(x, y - 12, "SMALL SIZES", 10.5, MOSS, spacing=1.3)]
    for size, dx in [(48, 0), (32, 60), (24, 104), (16, 140)]:
        out.append(tile(x + dx, y, size, concept["bg"], concept["mark"]()))
    return "".join(out)


def concept_svg(concept, path):
    c = concept
    n = c["id"]
    mark = c["mark"]()
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="760" viewBox="0 0 1200 760" role="img" aria-label="Kepcove logo concept {n}: {escape(c["name"])}">',
        f'<rect width="1200" height="760" fill="{PAPER}"/>',
        f'<rect width="1200" height="10" fill="{COVE}"/>',
        text(70, 62, "KEPCOVE / LOGO CONCEPTS", 13, MOSS, spacing=2.4),
        text(70, 112, f"{n:02d} · {c['name']}", 32, INK, weight=700),
        tile(70, 160, 260, c["bg"], mark),
        text(390, 300, "Kepcove", 94, INK, weight=700, family=SERIF, spacing=-2),
    ]
    if n == 9:
        parts.append(
            f'<path d="M392 332 C560 332 700 332 786 322 C804 320 816 310 820 294" fill="none" '
            f'stroke="{COVE}" stroke-width="5.5" stroke-linecap="round"/>'
        )
        parts.append(f'<circle cx="820" cy="285" r="7" fill="{CLAY}"/>')
        parts.append(text(395, 380, "Facts your team and its agents can act on.", 22, COVE))
        parts.append(text(395, 412, "OPEN-SOURCE AGENT WORKSPACE FOR HUMAN + AGENT TEAMS", 11.5, MOSS, spacing=1.4))
        parts.append(text(395, 456, c["lines"][0], 16, INK))
        parts.append(text(395, 478, c["lines"][1], 16, INK))
        parts.append(small_sizes(c, y=525))
        parts.append(palette(cy=590))
    else:
        parts.append(text(395, 348, "Facts your team and its agents can act on.", 22, COVE))
        parts.append(text(395, 384, "OPEN-SOURCE AGENT WORKSPACE FOR HUMAN + AGENT TEAMS", 11.5, MOSS, spacing=1.4))
        parts.append(text(395, 430, c["lines"][0], 16, INK))
        parts.append(text(395, 452, c["lines"][1], 16, INK))
        parts.append(small_sizes(c, y=500))
        parts.append(palette(cy=555))
    parts.extend(
        [
            f'<line x1="70" y1="680" x2="1130" y2="680" stroke="{MIST}" stroke-width="1.5"/>',
            text(70, 708, "DRAFT FOR OWNER REVIEW · 02 JAN 2027 · CONCEPT ART, NOT FINAL IDENTITY · TYPE IS A PLACEHOLDER", 10.5, SOFT, spacing=0.8),
            text(1130, 708, f"KEPCOVE / {n:02d}", 10.5, SOFT, anchor="end", spacing=1.2),
            "</svg>",
        ]
    )
    path.write_text("\n".join(parts), encoding="utf-8")


def contact_svg(path):
    W, H = 1600, 920
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-label="Kepcove: ten logo concepts">',
        f'<rect width="{W}" height="{H}" fill="{PAPER}"/>',
        f'<rect width="{W}" height="10" fill="{COVE}"/>',
        text(55, 84, "Kepcove · 10 logo concepts", 52, INK, weight=700, family=SERIF, spacing=-1),
        text(58, 124, "Warm archival + ledger, without the AI clichés.", 20, COVE),
        text(58, 154, "RESEARCH-LED EXPLORATION · 02 JAN 2027 · DRAFT FOR OWNER REVIEW", 11.5, MOSS, spacing=1.5),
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
            text(55, 812, "SHORTLIST TO TEST: 01 THE MARGIN · 02 COVE MONOGRAM · 09 THE KEPT WORD · ICON ALTERNATIVES: 03, 07", 12.5, COVE, weight=700, spacing=1.1),
            f'<line x1="55" y1="850" x2="1545" y2="850" stroke="{MIST}" stroke-width="1.5"/>',
            text(55, 878, "ICON TILES SHOWN AT 150 PX · FULL LOCKUPS IN INDIVIDUAL SVGs · TYPE PLACEHOLDER (GEORGIA / HELVETICA) · LEGAL CLEARANCE PENDING", 10.5, SOFT, spacing=0.7),
            text(1545, 878, "KEPCOVE / 01–10", 10.5, SOFT, anchor="end", spacing=1.2),
            "</svg>",
        ]
    )
    path.write_text("\n".join(parts), encoding="utf-8")


def main():
    for c in CONCEPTS:
        concept_svg(c, HERE / f"{c['slug']}.svg")
    contact_svg(HERE / "kepcove-logo-concepts.svg")
    print(f"Wrote {len(CONCEPTS)} concept SVGs and the contact sheet to {HERE}")


if __name__ == "__main__":
    main()
