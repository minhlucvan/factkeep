//! Factkeep x Rune pilot: a rich-text page editor and an interactive graph, built on Rune
//! to judge whether the complex parts of Factkeep's UI can work natively.
//!
//! Run: `cargo run -p fk-pilot -- --snap editor.png --scene editor`
//!      `cargo run -p fk-pilot -- --snap graph.png --scene graph`

#![forbid(unsafe_code)]

use std::f32::consts::TAU;

use rune::color::hex;
use rune::tok::{self, radius, space, type_};
use rune::{
    AppSpec, Block, Color, Cx, El, Mark, MarkRange, Phase, Shape, TextEdit, Tx, col, el, row, text,
    text_input,
};

const W: f32 = 1120.0;
const H: f32 = 820.0;
const BAR: f32 = 56.0;
const GW: f32 = 1120.0;
const GH: f32 = 720.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Editor,
    Graph,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Page,
    Person,
    Idea,
}

struct GNode {
    x: f32,
    y: f32,
    label: &'static str,
    kind: Kind,
}

struct State {
    screen: Screen,
    dark: bool,
    field: TextEdit,
    nodes: Vec<GNode>,
    edges: Vec<(usize, usize)>,
    selected: Option<usize>,
    zoom: f32,
    pan: [f32; 2],
    drag_node: Option<usize>,
    grab: [f32; 2],
    pan_start: [f32; 2],
    press: Option<[f32; 2]>,
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Page => "page",
        Kind::Person => "person",
        Kind::Idea => "idea",
    }
}

fn kind_fill(kind: Kind, dark: bool, fallback: Color) -> Color {
    match kind {
        Kind::Page => tok::accent(0, dark),
        Kind::Person => hex("#2f9e6b").unwrap_or(fallback),
        Kind::Idea => hex("#d1762a").unwrap_or(fallback),
    }
}

impl Default for State {
    fn default() -> Self {
        // A Factkeep-like page: heading, paragraphs, bullets, quote, code, bold, italic, link.
        let rows: [(&str, Block); 16] = [
            ("The kettle that remembers", Block::Heading(2)),
            ("", Block::Paragraph),
            ("The note says the kettle boiled at 08:12, not 08:00. The timer drifted by twelve minutes.", Block::Paragraph),
            ("", Block::Paragraph),
            ("What the note teaches", Block::Heading(3)),
            ("A quiet timer can be wrong without anyone noticing.", Block::Bullet(0)),
            ("The next brew should record started, boiled and poured.", Block::Bullet(0)),
            ("If the drift repeats, the timer is the thing to fix, not the kettle.", Block::Bullet(0)),
            ("", Block::Paragraph),
            ("A fact is a sentence someone wrote down, with a date.", Block::Quote),
            ("", Block::Paragraph),
            ("let started = now();", Block::Code),
            ("let boiled = now() + 8.minutes();", Block::Code),
            ("", Block::Paragraph),
            ("Next: check the timer against the wall clock.", Block::Paragraph),
            ("Read the full story in the kettle note.", Block::Paragraph),
        ];
        let text = rows.iter().map(|(line, _)| *line).collect::<Vec<_>>().join("\n");
        let blocks: Vec<Block> = rows.iter().map(|(_, block)| *block).collect();
        let mut marks = Vec::new();
        if let Some(base) = text.find("record started, boiled and poured") {
            for word in ["started", "boiled", "poured"] {
                if let Some(at) = text[base..].find(word) {
                    marks.push(MarkRange::new(base + at..base + at + word.len(), Mark::Bold));
                }
            }
        }
        if let Some(at) = text.find("with a date") {
            marks.push(MarkRange::new(at..at + "with a date".len(), Mark::Italic));
        }
        if let Some(at) = text.find("kettle note") {
            marks.push(MarkRange::new(at..at + "kettle note".len(), Mark::Link("https://example.org/kettle".into())));
        }
        let field = TextEdit::from_parts(text, marks, blocks);

        // A small Factkeep-ish graph: pages, people and ideas, laid out by a force simulation.
        let labels: [(&'static str, Kind); 30] = [
            ("Today", Kind::Page), ("Review", Kind::Page), ("Inbox", Kind::Page), ("Kettle", Kind::Page),
            ("Timer", Kind::Page), ("Trust", Kind::Page), ("Graph", Kind::Page), ("Tasks", Kind::Page),
            ("Agents", Kind::Page), ("Kinds", Kind::Page), ("Space", Kind::Page), ("Search", Kind::Page),
            ("History", Kind::Page), ("Comments", Kind::Page), ("Brief", Kind::Page), ("Runbook", Kind::Page),
            ("Evidence", Kind::Page), ("Guide", Kind::Page), ("Policy", Kind::Page), ("Vault", Kind::Page),
            ("Ana", Kind::Person), ("Mai", Kind::Person), ("Bao", Kind::Person), ("Minh", Kind::Person),
            ("Lan", Kind::Person), ("Drift", Kind::Idea), ("Brew", Kind::Idea), ("Ledger", Kind::Idea),
            ("Signal", Kind::Idea), ("Garden", Kind::Idea),
        ];
        let n = labels.len();
        let mut nodes: Vec<GNode> = labels
            .iter()
            .enumerate()
            .map(|(i, (label, kind))| {
                let a = i as f32 / n as f32 * TAU;
                GNode { x: a.cos() * 160.0, y: a.sin() * 100.0, label, kind: *kind }
            })
            .collect();
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for i in 1..n {
            edges.push((i / 2, i));
        }
        for i in 0..n {
            if i % 3 == 0 {
                let j = (i * 7 + 5) % n;
                if j != i && !edges.contains(&(i, j)) && !edges.contains(&(j, i)) {
                    edges.push((i, j));
                }
            }
        }
        // Fruchterman-Reingold, deterministic.
        let k = 62.0_f32;
        let mut disp = vec![[0.0_f32; 2]; n];
        let mut temp = 42.0_f32;
        for _ in 0..160 {
            for d in disp.iter_mut() {
                *d = [0.0, 0.0];
            }
            for i in 0..n {
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    let mut dx = nodes[i].x - nodes[j].x;
                    let mut dy = nodes[i].y - nodes[j].y;
                    let mut dist = (dx * dx + dy * dy).sqrt();
                    if dist < 0.01 {
                        dx = 0.1;
                        dy = 0.1;
                        dist = 0.141;
                    }
                    let f = (k * k) / dist;
                    disp[i][0] += dx / dist * f;
                    disp[i][1] += dy / dist * f;
                }
            }
            for &(a, b) in &edges {
                let dx = nodes[a].x - nodes[b].x;
                let dy = nodes[a].y - nodes[b].y;
                let dist = (dx * dx + dy * dy).sqrt().max(0.01);
                let f = (dist * dist) / k;
                disp[a][0] -= dx / dist * f;
                disp[a][1] -= dy / dist * f;
                disp[b][0] += dx / dist * f;
                disp[b][1] += dy / dist * f;
            }
            for i in 0..n {
                let d = disp[i];
                let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.001);
                nodes[i].x = (nodes[i].x + d[0] / len * len.min(temp)).clamp(-250.0, 250.0);
                nodes[i].y = (nodes[i].y + d[1] / len * len.min(temp)).clamp(-175.0, 175.0);
            }
            temp *= 0.97;
        }

        Self {
            screen: Screen::Editor,
            dark: false,
            field,
            nodes,
            edges,
            selected: None,
            zoom: 1.0,
            pan: [0.0, 0.0],
            drag_node: None,
            grab: [0.0, 0.0],
            pan_start: [0.0, 0.0],
            press: None,
        }
    }
}

fn button(key: &'static str, label: &'static str, active: bool, dark: bool, f: impl Fn(&mut State) + 'static) -> El {
    let t = tok::theme(dark);
    let accent = tok::accent(0, dark);
    row()
        .key(key)
        .role("button")
        .label(label)
        .h(30.0)
        .px(10.0)
        .center()
        .radius(radius::MD)
        .fill(if active { accent } else { t.card })
        .border(1.0, if active { accent } else { t.card_border })
        .child(text(label).font(type_::LABEL).color(if active { t.bg } else { t.text }))
        .on_press(move |s: &mut State, _: &mut Tx| f(s))
}

fn toggle_block(s: &mut State, target: Block, currently_active: bool) {
    let n = s.field.blocks().len();
    let block = if currently_active { Block::Paragraph } else { target };
    s.field.set_blocks(vec![block; n]);
}

fn topbar(s: &State) -> El {
    let t = tok::theme(s.dark);
    row()
        .key("topbar")
        .w_full()
        .h(BAR)
        .px(space::S6)
        .gap(8.0)
        .center()
        .fill(t.bg)
        .child(text("Factkeep · Rune pilot").font(type_::TITLE).color(t.text))
        .child(el().size(16.0, 1.0))
        .child(button("tab-editor", "Editor", s.screen == Screen::Editor, s.dark, |s| s.screen = Screen::Editor))
        .child(button("tab-graph", "Graph", s.screen == Screen::Graph, s.dark, |s| s.screen = Screen::Graph))
        .child(el().size(16.0, 1.0))
        .child(button("theme", if s.dark { "Light" } else { "Dark" }, false, s.dark, |s| s.dark = !s.dark))
}

fn editor(s: &State) -> El {
    let t = tok::theme(s.dark);
    let blocks: Vec<Block> = s.field.blocks().to_vec();
    let has_heading = blocks.iter().any(|b| matches!(b, Block::Heading(_)));
    let has_bullet = blocks.iter().any(|b| matches!(b, Block::Bullet(_)));
    let has_numbered = blocks.iter().any(|b| matches!(b, Block::Numbered(_)));
    let has_quote = blocks.iter().any(|b| matches!(b, Block::Quote));
    let has_code = blocks.iter().any(|b| matches!(b, Block::Code));
    let tools: Vec<El> = vec![
        button("bold", "B", s.field.has_mark(&Mark::Bold), s.dark, |s| s.field.toggle_mark(Mark::Bold)),
        button("italic", "I", s.field.has_mark(&Mark::Italic), s.dark, |s| s.field.toggle_mark(Mark::Italic)),
        button("underline", "U", s.field.has_mark(&Mark::Underline), s.dark, |s| s.field.toggle_mark(Mark::Underline)),
        button("strike", "S", s.field.has_mark(&Mark::Strike), s.dark, |s| s.field.toggle_mark(Mark::Strike)),
        button("inline-code", "<> Code", s.field.has_mark(&Mark::Code), s.dark, |s| s.field.toggle_mark(Mark::Code)),
        button("heading", "H2", has_heading, s.dark, |s| { let on = s.field.blocks().iter().any(|b| matches!(b, Block::Heading(_))); toggle_block(s, Block::Heading(2), on); }),
        button("bullet", "• List", has_bullet, s.dark, |s| { let on = s.field.blocks().iter().any(|b| matches!(b, Block::Bullet(_))); toggle_block(s, Block::Bullet(0), on); }),
        button("numbered", "1. List", has_numbered, s.dark, |s| { let on = s.field.blocks().iter().any(|b| matches!(b, Block::Numbered(_))); toggle_block(s, Block::Numbered(0), on); }),
        button("quote", "Quote", has_quote, s.dark, |s| { let on = s.field.blocks().iter().any(|b| matches!(b, Block::Quote)); toggle_block(s, Block::Quote, on); }),
        button("code-block", "{ } Code block", has_code, s.dark, |s| { let on = s.field.blocks().iter().any(|b| matches!(b, Block::Code)); toggle_block(s, Block::Code, on); }),
        button("undo", "Undo", false, s.dark, |s| s.field.undo()),
        button("redo", "Redo", false, s.dark, |s| s.field.redo()),
    ];

    let marks = s.field.active_marks();
    let marks_txt = if marks.is_empty() {
        "none".to_string()
    } else {
        marks
            .iter()
            .map(|m| match m {
                Mark::Bold => "Bold",
                Mark::Italic => "Italic",
                Mark::Underline => "Underline",
                Mark::Strike => "Strike",
                Mark::Code => "Code",
                Mark::Link(_) => "Link",
                Mark::Pill(_) => "Pill",
                Mark::Color(_) => "Color",
                _ => "Mark",
            })
            .collect::<Vec<_>>()
            .join(" + ")
    };
    let sel_lo = s.field.anchor.min(s.field.focus);
    let sel_hi = s.field.anchor.max(s.field.focus);
    let chars = s.field.text.chars().count();
    let html = s.field.to_html();
    let html_flat = html.replace('\n', " ");
    let html_preview: String = html_flat.chars().take(150).collect();
    let readout = row()
        .w_full()
        .gap(14.0)
        .center()
        .child(text(format!("marks: {marks_txt}")).font(type_::LABEL).color(t.text_secondary))
        .child(text(format!("selection: {sel_lo}..{sel_hi}")).font(type_::LABEL).color(t.text_secondary))
        .child(text(format!("chars: {chars} · lines: {}", s.field.blocks().len())).font(type_::LABEL).color(t.text_secondary))
        .child(text(format!("html: {} chars", html.chars().count())).font(type_::LABEL).color(t.text_secondary))
        .child(button("clear-sel", "Collapse selection", false, s.dark, |s| {
            s.field.anchor = s.field.focus;
        }));

    col()
        .key("editor-screen")
        .size(W, H - BAR)
        .fill(t.bg)
        .padding(space::S6)
        .gap(12.0)
        .child(row().key("toolbar").w_full().gap(6.0).center().children(tools))
        .child(
            text_input(&s.field, type_::BODY)
                .key("editor")
                .label("Page body")
                .w_full()
                .min_h(470.0)
                .padding(space::S3)
                .fill(t.card)
                .border(1.0, t.card_border)
                .radius(radius::MD)
                .color(t.text)
                .on_edit(|s: &mut State| &mut s.field),
        )
        .child(readout)
        .child(text(format!("to_html() → {html_preview}")).font(type_::LABEL).color(t.text_secondary))
}

fn graph(s: &State) -> El {
    let t = tok::theme(s.dark);
    let to_screen = |x: f32, y: f32| -> [f32; 2] {
        [GW * 0.5 + (x + s.pan[0]) * s.zoom, GH * 0.5 + (y + s.pan[1]) * s.zoom]
    };
    let edge_color = hex("#8f959e").unwrap_or(t.text_secondary);
    let mut shape = Shape::new();
    for &(a, b) in &s.edges {
        let pa = to_screen(s.nodes[a].x, s.nodes[a].y);
        let pb = to_screen(s.nodes[b].x, s.nodes[b].y);
        shape = shape.stroke(vec![pa, pb], (1.15 * s.zoom).max(0.7), edge_color);
    }
    let mut labels: Vec<El> = Vec::new();
    for (i, n) in s.nodes.iter().enumerate() {
        let c = to_screen(n.x, n.y);
        let base = match n.kind {
            Kind::Page => 9.5,
            Kind::Person => 11.0,
            Kind::Idea => 12.5,
        };
        let r = base * s.zoom;
        let pts: Vec<[f32; 2]> = (0..18)
            .map(|k| {
                let a = k as f32 / 18.0 * TAU;
                [c[0] + a.cos() * r, c[1] + a.sin() * r]
            })
            .collect();
        shape = shape.fill(pts.clone(), kind_fill(n.kind, s.dark, t.text));
        if s.selected == Some(i) {
            shape = shape.stroke(pts, 2.5, t.text);
        }
        if s.zoom >= 0.62 || s.selected == Some(i) {
            let color = if s.selected == Some(i) { t.text } else { t.text_secondary };
            labels.push(
                el()
                    .absolute(c[0] - 48.0, c[1] + r + 3.0)
                    .w(96.0)
                    .center()
                    .child(text(n.label).font(type_::LABEL).color(color)),
            );
        }
    }
    let selected_txt = match s.selected {
        Some(i) => format!("selected: {} ({})", s.nodes[i].label, kind_name(s.nodes[i].kind)),
        None => "selected: none — click a node, drag a node, drag the background to pan".to_string(),
    };
    let controls = row()
        .key("graph-controls")
        .w(GW)
        .h(44.0)
        .px(space::S6)
        .gap(8.0)
        .center()
        .fill(t.bg)
        .child(text(selected_txt).font(type_::LABEL).color(t.text_secondary))
        .child(button("zoom-out", "−", false, s.dark, |s| s.zoom = (s.zoom / 1.25).max(0.45)))
        .child(button("zoom-in", "+", false, s.dark, |s| s.zoom = (s.zoom * 1.25).min(2.6)))
        .child(button("reset", "Reset", false, s.dark, |s| {
            s.zoom = 1.0;
            s.pan = [0.0, 0.0];
            s.selected = None;
        }));

    let canvas = el()
        .key("graph")
        .size(GW, GH)
        .fill(t.bg)
        .shape(shape)
        .children(labels)
        .on_drag(|s: &mut State, d, _tx| {
            let lx = d.x;
            let ly = d.y;
            let to_world = |s: &State, x: f32, y: f32| -> [f32; 2] {
                [((x - GW * 0.5) / s.zoom) - s.pan[0], ((y - GH * 0.5) / s.zoom) - s.pan[1]]
            };
            match d.phase {
                Phase::Down => {
                    let w = to_world(s, lx, ly);
                    let hit = s
                        .nodes
                        .iter()
                        .enumerate()
                        .map(|(i, n)| (i, ((n.x - w[0]).powi(2) + (n.y - w[1]).powi(2)).sqrt()))
                        .filter(|(_, dist)| *dist <= 14.0 + 8.0 / s.zoom)
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(i, _)| i);
                    if let Some(i) = hit {
                        s.selected = Some(i);
                        s.drag_node = Some(i);
                        s.grab = [w[0] - s.nodes[i].x, w[1] - s.nodes[i].y];
                        s.press = None;
                    } else {
                        s.selected = None;
                        s.drag_node = None;
                        s.press = Some([lx, ly]);
                        s.pan_start = s.pan;
                    }
                }
                Phase::Move => {
                    if let Some(i) = s.drag_node {
                        let w = to_world(s, lx, ly);
                        s.nodes[i].x = (w[0] - s.grab[0]).clamp(-260.0, 260.0);
                        s.nodes[i].y = (w[1] - s.grab[1]).clamp(-190.0, 190.0);
                    } else if let Some(p) = s.press {
                        let w = to_world(s, lx, ly);
                        let w0 = to_world(s, p[0], p[1]);
                        s.pan = [s.pan_start[0] + (w[0] - w0[0]), s.pan_start[1] + (w[1] - w0[1])];
                    }
                }
                _ => {
                    s.drag_node = None;
                    s.press = None;
                }
            }
        });

    col()
        .key("graph-screen")
        .size(W, H - BAR)
        .fill(t.bg)
        .child(controls)
        .child(canvas)
}

fn view(s: &State, _cx: &mut Cx<State>) -> El {
    let body = match s.screen {
        Screen::Editor => editor(s),
        Screen::Graph => graph(s),
    };
    col().key("root").size(W, H).fill(tok::theme(s.dark).bg).child(topbar(s)).child(body)
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("editor", |s: &mut State| {
                s.screen = Screen::Editor;
            }),
            ("editor-dark", |s: &mut State| {
                s.screen = Screen::Editor;
                s.dark = true;
            }),
            ("graph", |s: &mut State| {
                s.screen = Screen::Graph;
            }),
            ("graph-dark", |s: &mut State| {
                s.screen = Screen::Graph;
                s.dark = true;
            }),
            ("graph-selected", |s: &mut State| {
                s.screen = Screen::Graph;
                s.selected = Some(3);
            }),
        ],
        ..AppSpec::new("Factkeep Rune Pilot", (W, H), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime(state: State) -> Runtime<State> {
        let env = Env { system_dark: false, scale: 2.0 };
        let mut rt = Runtime::new(state, view, (W, H), env);
        rt.frame(0.0);
        rt
    }

    fn click(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element {key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }

    #[test]
    fn bold_button_marks_the_selection() {
        let mut s = State::default();
        let at = s.field.text.find("The note says").expect("sample text") + 4;
        s.field.anchor = at;
        s.field.focus = at + 4; // the word "note" in a paragraph (not a heading: headings are already bold)
        let mut rt = runtime(s);
        rt.frame(1.0 / 60.0);
        assert!(!rt.state.field.has_mark(&Mark::Bold), "starts unmarked");
        click(&mut rt, "bold");
        assert!(rt.state.field.has_mark(&Mark::Bold), "bold is on after the toolbar press");
    }

    #[test]
    fn heading_button_switches_blocks_on_and_off() {
        let mut rt = runtime(State::default());
        assert!(rt.state.field.blocks().iter().any(|b| matches!(b, Block::Heading(_))), "sample has headings");
        click(&mut rt, "heading");
        assert!(!rt.state.field.blocks().iter().any(|b| matches!(b, Block::Heading(_))), "first press clears headings");
        click(&mut rt, "heading");
        assert!(rt.state.field.blocks().iter().all(|b| matches!(b, Block::Heading(_))), "second press makes every line a heading");
    }

    #[test]
    fn graph_click_selects_node_drag_moves_it_pan_and_zoom_work() {
        let mut s = State::default();
        s.screen = Screen::Graph;
        let mut rt = runtime(s);
        let (cx, cy) = rt.find("graph").unwrap();
        let i = rt.state.nodes.iter().position(|n| n.x.abs() < 180.0 && n.y.abs() < 120.0).expect("a node with room");
        let (nx, ny) = (rt.state.nodes[i].x, rt.state.nodes[i].y);
        let (px, py) = (cx + nx * rt.state.zoom, cy + ny * rt.state.zoom);
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.selected, Some(i), "clicking a node selects it");
        rt.pointer_down(px, py);
        rt.pointer_move(px + 30.0, py + 20.0);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(px + 30.0, py + 20.0);
        rt.frame(1.0 / 60.0);
        let moved = &rt.state.nodes[i];
        assert!((moved.x - (nx + 30.0)).abs() < 2.5, "node x moved: {nx} -> {}", moved.x);
        assert!((moved.y - (ny + 20.0)).abs() < 2.5, "node y moved: {ny} -> {}", moved.y);
        let (bx, by) = (cx - 520.0, cy - 320.0);
        rt.pointer_down(bx, by);
        rt.pointer_move(bx + 40.0, by + 10.0);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(bx + 40.0, by + 10.0);
        rt.frame(1.0 / 60.0);
        assert!((rt.state.pan[0] - 40.0).abs() < 2.5, "pan x: {}", rt.state.pan[0]);
        assert!((rt.state.pan[1] - 10.0).abs() < 2.5, "pan y: {}", rt.state.pan[1]);
        click(&mut rt, "zoom-in");
        assert!((rt.state.zoom - 1.25).abs() < 0.01, "zoom {}", rt.state.zoom);
    }
}
