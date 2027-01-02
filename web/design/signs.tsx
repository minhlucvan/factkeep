/** Signs of 24 by 24, each one line. A page can name one of these in its field `icon`. */
const PAGES = {
  doc: "M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6",
  sun: "M12 16a4 4 0 100-8 4 4 0 000 8zM12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6l1.5 1.5M16.9 16.9l1.5 1.5M5.6 18.4l1.5-1.5M16.9 7.1l1.5-1.5",
  pen: "M4 20l1-4L16 5l3 3L8 19zM14 7l3 3",
  agent: "M6 9h12v9H6zM12 9V5M12 4h.01M9.5 13h.01M14.5 13h.01M3 12v3M21 12v3",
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
  board: "M4 5h4v14H4zM10 5h4v9h-4zM16 5h4v6h-4z",
  gallery: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
  calendar: "M4 6h16v14H4zM4 11h16M8 3v4M16 3v4",
  clock: "M12 21a9 9 0 100-18 9 9 0 000 18zM12 7v5l3 2",
  keys: "M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M18 10h.01M8 14h8",
  ask: "M5 5h14v11h-8l-4 4v-4H5zM10 9a2 2 0 113 1.5l-1 1M12 13.5h.01",
  find: "M11 18a7 7 0 100-14 7 7 0 000 14zM16 16l4 4",
  start: "M7 5l11 7l-11 7z",
  work: "M4 8h16v11H4zM9 8V5h6v3M4 13h16",
  tick: "M4 4h16v16H4zM8 12l3 3 5-6",
} as const;

/** For what can be pressed, for the kinds of properties, and for the ways to draw a view. */
const TOOLS = {
  table: PAGES.sheet,
  graph: "M12 9a3 3 0 100-6 3 3 0 000 6zM5 21a2 2 0 100-4 2 2 0 000 4zM19 21a2 2 0 100-4 2 2 0 000 4zM10.5 8.5L6 17M13.5 8.5L18 17M7 19h10",
  check: "M5 12l5 5 9-10",
  open: "M9 6l6 6-6 6",
  down: "M6 9l6 6 6-6",
  plus: "M12 5v14M5 12h14",
  more: "M5 12h1M11.5 12h1M18 12h1",
  side: "M4 5h16v14H4zM9 5v14",
  trash: "M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13",
  close: "M6 6l12 12M18 6L6 18",
  lock: "M6 11h12v9H6zM8 11V8a4 4 0 018 0v3",
  text: "M5 6h14M12 6v13",
  select: "M6 4.2 17.4 10.4l-5 1.3-1.8 5.1Z",
  sticky: "M5 4.5h14v10.5L14 20H5zM14 20v-5.5h5",
  shape: "M5 7h14v10H5z",
  frame: "M4 5h16v14H4zM4 9h16M9 9v10",
  group: "M4 5h16v14H4zM8 9h8v6H8z",
  save: "M5 5h11l3 3v11H5zM8 5v5h7V5M8 19v-6h8v6",
  number: "M9 4L7 20M17 4l-2 16M4 9h16M3 15h16",
  choice: "M12 21a9 9 0 100-18 9 9 0 000 18zM9 11l3 3 3-3",
  link: "M7 17L17 7M9 7h8v8",
  h1: "M4 6v12M12 6v12M4 12h8M17 10l3-2v10",
  h2: "M4 6v12M11 6v12M4 12h7M15 10c1-3 5-2 5 0 0 3-5 4-5 8h5",
  h3: "M4 6v12M11 6v12M4 12h7M15 8h5l-3 4c4 0 4 6 0 6-1 0-2 0-2-1",
  bullet: PAGES.list,
  ordered: "M10 6h10M10 12h10M10 18h10M4 5l1-1v4M4 12h2l-2 4h2",
  toggle: "M5 7l5 5-5 5M13 12h7",
  call: "M4 5h16v14H4zM8 9v4M8 16h.01M12 10h4M12 14h4",
  quote: "M6 5v14M10 8h9M10 12h9M10 16h5",
  code: "M9 8l-4 4 4 4M15 8l4 4-4 4",
  line: "M4 12h16",
  stop: "M7 7h10v10H7z",
  cap: "M12 5L2 10l10 5 10-5zM6 12v5c3 3 9 3 12 0v-5M22 10v6",
  dots: "M5 12h.01M12 12h.01M19 12h.01",
  back: "M15 5l-7 7 7 7",
  forward: "M9 5l7 7-7 7",
  panel: "M4 5h16v14H4zM15 5v14",
  window: "M9 5H5v14h14v-4M13 5h6v6M19 5l-9 9",
  copy: "M9 9h10v10H9zM5 15V5h10",
  move: "M4 12h15M13 6l6 6-6 6",
  plug: "M9 3v5M15 3v5M6 8h12v3a6 6 0 01-12 0zM12 17v4",
  bolt: "M13 3L5 14h6l-1 7 8-11h-6z",
  mail: "M4 6h16v12H4zM4 7l8 6 8-6",
  data: "M5 6c0-3 14-3 14 0v12c0 3-14 3-14 0zM5 6c0 3 14 3 14 0M5 12c0 3 14 3 14 0",
  out: "M10 5H5v14h5M10 12h10M16 8l4 4-4 4",
  screen: "M4 5h16v11H4zM9 20h6",
  label: "M4 4h8l8 8-8 8-8-8z",
  shield: "M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6zM9 11.5l2.2 2.2L15 10",
  seal: "M12 14.5a5.5 5.5 0 100-11 5.5 5.5 0 000 11zM8.5 13.5L7 21l5-3 5 3-1.5-7.5",
  policy: "M6 3h9l4 4v14H6zM9 10h7M9 14h7M9 18h4",
  settings: "M4 8h8M18 8h2M15 10.5a2.5 2.5 0 100-5 2.5 2.5 0 000 5zM4 16h2M12 16h8M9 18.5a2.5 2.5 0 100-5 2.5 2.5 0 000 5z",
  home: "M4 11l8-7 8 7v9h-5v-6H9v6H4z",
  chip: "M7 7h10v10H7zM10 4v3M14 4v3M10 17v3M14 17v3M4 10h3M4 14h3M17 10h3M17 14h3",
  prompt: "M4 5h16v14H4zM8 10l3 2.5-3 2.5M13 15h3",
  brackets: "M9 6l-6 6 6 6M15 6l6 6-6 6",
  waves: "M3 8c3-4 6-4 9 0s6 4 9 0M3 16c3-4 6-4 9 0s6 4 9 0",
} as const;

const SIGNS = { ...PAGES, ...TOOLS };
export type SignName = keyof typeof SIGNS;
export const isSign = (name: unknown): name is SignName => typeof name === "string" && Object.hasOwn(SIGNS, name);
export type PageSign = keyof typeof PAGES;

export const isPageSign = (name: string): name is PageSign => Object.hasOwn(PAGES, name);

/** The line of a sign, for a drawing that is no page. */
export const lineOf = (name: SignName): string => SIGNS[name];

/** It is never the only word for something, so a screen reader passes over it. */
export function Sign({ name }: { name: SignName }) {
  return (
    <svg className="i" viewBox="0 0 24 24" aria-hidden="true">
      <path d={SIGNS[name]} />
    </svg>
  );
}
