// How the app looks: its signs, its colours and its covers. They come from the design of the app, and nothing is loaded
// for one. It runs after `app.js` and before all others.
"use strict";

const { TONES, icon, steady, lookOf, PLACE_LOOKS, glyph, face, cover } = (() => {

/** Signs of 24 by 24, each one line. A page can name one of these in its field `icon`. */
const ICONS = {
  doc: "M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6",
  sun: "M12 16a4 4 0 100-8 4 4 0 000 8zM12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600l1.500 1.500M16.900 16.900l1.500 1.500M5.600 18.400l1.500-1.500M16.900 7.100l1.500-1.500",
  pen: "M4 20l1-4L16 5l3 3L8 19zM14 7l3 3",
  agent: "M6 9h12v9H6zM12 9V5M12 4h.01M9.500 13h.01M14.500 13h.01M3 12v3M21 12v3",
  book: "M4 5a2 2 0 012-2h13v15H6a2 2 0 00-2 2zM4 20a2 2 0 002 1h13v-3M8 7h7",
  folder: "M3 6h6l2 2h10v11H3z",
  bulb: "M9 17a6 6 0 116 0v2H9zM10 22h4",
  star: "M12 4l2.5 5 5.5.8-4 3.9 1 5.5-5-2.7-5 2.7 1-5.5-4-3.9 5.5-.8z",
  flag: "M5 21V4h13l-3 4 3 4H5",
  people: "M9 11a3 3 0 100-6 3 3 0 000 6zM3 20c0-4 3-6 6-6s6 2 6 6M16 5a3 3 0 010 6M18 14c2 1 3 3 3 6",
  person: "M12 12a4 4 0 100-8 4 4 0 000 8zM4 21c0-5 4-7 8-7s8 2 8 7",
  key: "M14 10a4 4 0 10-3 4l2 2h2v2h2v2h3v-3l-6-6zM8 9h.01",
  box: "M4 8l8-4 8 4v9l-8 4-8-4zM4 8l8 4 8-4M12 12v9",
  cart: "M4 4h2l2 11h10l2-8H7M9 20h.01M17 20h.01",
  truck: "M3 6h11v10H3zM14 10h4l3 3v3h-7M7 19a2 2 0 100-4 2 2 0 000 4zM17 19a2 2 0 100-4 2 2 0 000 4z",
  cup: "M6 8h10v7a4 4 0 01-4 4h-2a4 4 0 01-4-4zM16 10h2a2 2 0 010 5h-2M9 3v2M13 3v2",
  leaf: "M5 19C4 9 10 4 20 4c0 10-5 16-13 14M5 19c2-5 5-8 9-10",
  drop: "M12 3c4 5 6 8 6 11a6 6 0 01-12 0c0-3 2-6 6-11z",
  loaf: "M4 11a4 4 0 014-4h8a4 4 0 014 4c0 1-1 2-2 2v5H6v-5c-1 0-2-1-2-2zM10 7l-1 3M15 7l-1 3",
  bean: "M12 3c5 0 7 4 7 9s-3 9-7 9-7-4-7-9 2-9 7-9zM13 3c-4 5 3 11-2 18",
  pic: "M4 5h16v14H4zM4 16l5-5 4 4 3-2 4 4M15 9h.01",
  sheet: "M4 5h16v14H4zM4 10h16M10 5v14",
  list: "M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01",
  table: "M4 5h16v14H4zM4 10h16M10 5v14",
  board: "M4 5h4v14H4zM10 5h4v9h-4zM16 5h4v6h-4z",
  gallery: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
  calendar: "M4 6h16v14H4zM4 11h16M8 3v4M16 3v4",
  clock: "M12 21a9 9 0 100-18 9 9 0 000 18zM12 7v5l3 2",
  ask: "M5 5h14v11h-8l-4 4v-4H5zM10 9a2 2 0 113 1.5l-1 1M12 13.500h.01",
  start: "M7 5l11 7l-11 7z",
  work: "M4 8h16v11H4zM9 8V5h6v3M4 13h16",
};
// Pages were told to use these names before.
Object.assign(ICONS, { page: ICONS.doc, day: ICONS.sun, journal: ICONS.book });
/** The ones for what can be pressed, and for the kinds of properties. */
const TOOLS = {
  check: "M4 4h16v16H4zM8 12l3 3 5-6",
  chev: "M9 6l6 6-6 6",
  find: "M11 18a7 7 0 100-14 7 7 0 000 14zM16 16l4 4",
  dots: "M5 12h1M11.500 12h1M18 12h1",
  side: "M4 5h16v14H4zM9 5v14",
  trash: "M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13",
  x: "M6 6l12 12M18 6L6 18",
  plus: "M12 5v14M5 12h14",
  tick: "M5 12l5 5 9-10",
  text: "M5 6h14M12 6v13",
  number: "M9 4L7 20M17 4l-2 16M4 9h16M3 15h16",
  select: "M12 21a9 9 0 100-18 9 9 0 000 18zM9 11l3 3 3-3",
  date: "M4 6h16v14H4zM4 11h16M8 3v4M16 3v4",
  link: "M7 17L17 7M9 7h8v8",
  graph: "M12 9a3 3 0 100-6 3 3 0 000 6zM5 21a2 2 0 100-4 2 2 0 000 4zM19 21a2 2 0 100-4 2 2 0 000 4zM10.5 8.5L6 17M13.5 8.5L18 17M7 19h10",
};
/** Quiet colours. None of them is red: that one would look like a warning. */
const TONES = ["grey", "orange", "yellow", "green", "teal", "blue", "pink"];

const icon = (name) => svg("svg", { viewBox: "0 0 24 24", class: "icon", "aria-hidden": "true" }, svg("path", { d: ICONS[name] ?? TOOLS[name] }));

/** One of so many, and always the same one for the same words. */
function steady(words, many) {
  const sum = [...words.normalize("NFKC").trim().toLowerCase()].reduce((sum, letter) => (sum * 31 + letter.codePointAt(0)) >>> 0, 7);
  return ((sum ^ (sum >>> 7)) >>> 0) % many;
}

/** One sign that a font has, such as an emoji. Letters are words, and words are no sign. */
const isSign = (text) => typeof text === "string" && text.length <= 16 && [...new Intl.Segmenter().segment(text)].length === 1 && /[\p{Extended_Pictographic}\p{Regional_Indicator}\p{S}]/u.test(text);

/** The places that the app itself knows. All others have the sign that someone chose, or that of a folder. */
const KNOWN = { handbook: ["book", "blue"], agents: ["agent", "teal"], people: ["people", "blue"], skills: ["star", "green"], playbooks: ["list", "grey"], plugins: ["box", "orange"], tips: ["bulb", "yellow"] };

/** What a page looks like: the sign that its field `icon` names, or else one for what it is. Its colour goes by what it
    is or by its name, so it never changes. A place without a page is a folder. */
function lookOf(name, { icon: own, table, folder } = {}) {
  const known = Object.hasOwn(KNOWN, name) ? KNOWN[name] : null;
  const kind = known ?? (name.startsWith("agents/") ? ["agent", "teal"] : name.startsWith("people/") ? ["person", "blue"] : [folder ? "folder" : table ? "sheet" : "doc", TONES[steady(name, TONES.length)]]);
  return { sign: isSign(own) ? own : null, icon: Object.hasOwn(ICONS, own ?? "") ? own : kind[0], tone: kind[1] };
}

/** The places that are no page. */
const PLACE_LOOKS = {
  space: { icon: "people", tone: "teal" }, today: { icon: "sun", tone: "yellow" }, journal: { icon: "pen", tone: "grey" }, people: { icon: "people", tone: "blue" },
  task: { icon: "list", tone: "grey" }, board: { icon: "board", tone: "blue" }, start: { icon: "flag", tone: "green" }, artifacts: { icon: "doc", tone: "grey" },
  agents: { icon: "agent", tone: "teal" }, tips: { icon: "bulb", tone: "yellow" }, plugins: { icon: "box", tone: "orange" }, activity: { icon: "clock", tone: "grey" },
  graph: { icon: "graph", tone: "teal" }, trash: { icon: "trash", tone: "grey" }, trust: { icon: "tick", tone: "green" }, mandates: { icon: "tick", tone: "yellow" }, found: { icon: "find", tone: "grey" }, folder: { icon: "folder", tone: "orange" },
};

const tile = (looks, { sign, icon: drawn_, tone }) => h("span", { class: `${looks} tone-${tone}`, "aria-hidden": "true" }, sign ? h("span", { class: "sign" }, sign) : icon(drawn_));
/** The sign before a name. The name says all, so no reader hears it. */
const glyph = (look) => tile("glyph", look);
/** The same sign, large, above a title. */
const face = (look) => tile("face", look);

// ---- Covers ----

const shape = (d, fill, more) => svg("path", { d, fill, ...more });
const round = (cx, cy, r, fill) => svg("circle", { cx, cy, r, fill });
const jar = (x, fill, high) => [shape(`M${x} ${150 - high}h44v${high}h-44z`, fill), shape(`M${x - 3} ${142 - high}h50v11h-50z`, "#23211e"), shape(`M${x} ${174 - high}h44v20h-44z`, "#fff", { opacity: ".85" })];
const bottle = (x) => [shape(`M${x + 9} 48h16v22l9 17v63H${x}V87l9-17z`, "#fffdf5", { stroke: "#23211e", "stroke-width": "2.5" }), shape(`M${x + 7} 40h20v11H${x + 7}z`, "#1f5fbf")];
const ALL = "M0 0h1000v190H0z";
const COVERS = {
  field: () => [shape(ALL, "#bfe3ee"), round(790, 62, 36, "#f6c945"), shape("M0 120q250-70 520-10t480-20v100H0z", "#8fc27a"), shape("M0 155q300-50 600 0t400-15v50H0z", "#4d9a57")],
  shelf: () => [shape(ALL, "#f6c945"), round(850, 60, 92, "#fbe08a"), Array.from({ length: 11 }, (_, at) => at % 3 ? jar(30 + at * 90, ["#d9482b", "#e58a1f", "#1c7a74", "#c4577f"][at % 4], 58 + at % 4 * 9) : bottle(34 + at * 90)), shape("M0 150h1000v15H0z", "#8a4b2a"), shape("M0 165h1000v25H0z", "#6e3a20")],
  stripes: () => [shape(ALL, "#d9482b"), Array.from({ length: 10 }, (_, at) => shape(`M${at * 100} 0h50v190h-50z`, "#fff4e2"))],
  sea: () => [shape(ALL, "#1f5fbf"), shape("M0 90q125-40 250 0t250 0 250 0 250 0v100H0z", "#5d9be8"), shape("M0 140q125-30 250 0t250 0 250 0 250 0v50H0z", "#dbe8f8")],
  dots: () => [shape(ALL, "#f8c9d8"), Array.from({ length: 60 }, (_, at) => round(at % 20 * 52 + Math.floor(at / 20) % 2 * 26, Math.floor(at / 20) * 62 + 32, 13, "#c4577f"))],
};
/** The picture above a page, only where someone chose one by its name. */
const cover = (name) => typeof name === "string" && Object.hasOwn(COVERS, name) ? h("div", { class: "cover", "aria-hidden": "true" }, svg("svg", { viewBox: "0 0 1000 190", preserveAspectRatio: "xMidYMid slice" }, COVERS[name]())) : null;

return { TONES, icon, steady, lookOf, PLACE_LOOKS, glyph, face, cover };
})();
