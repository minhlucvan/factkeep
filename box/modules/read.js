const { mustBeText, mustBeList, readNumber, given, show, exact } = globalThis.inside;

const MONEY = ["EUR", "USD", "GBP", "CHF", "JPY", "VND", "PLN", "SEK", "NOK", "DKK", "CZK", "CAD", "AUD", "CNY", "INR", "€", "$", "£", "¥", "₫"];
const OTHERS = ["kg", "mg", "g", "ml", "cl", "l", "%"];
const plainly = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const oneOf = (all) => [...all].sort((one, other) => other.length - one.length).map(plainly).join("|");
const NUMBER = "[-+]?\\d+(?:[.,']\\d+|[ \\u00a0\\u202f]\\d{3}(?!\\d))*";

export function amounts(text, how) {
  mustBeText(text, "amounts");
  const units = how?.units === undefined ? [] : mustBeList(how.units, "amounts").map((unit) => mustBeText(unit, "amounts"));
  const before = `(?:(${oneOf(MONEY)})[ \\u00a0]?)`;
  const behind = `(?:[ \\u00a0]?(${oneOf([...MONEY, ...OTHERS, ...units].filter(Boolean))})(?![\\p{L}\\p{N}]))`;
  const found = [];
  for (const match of text.matchAll(new RegExp(`(?<![\\p{L}\\p{N}])(?:${before}(${NUMBER})|(${NUMBER})${behind})`, "gu"))) {
    const [quote, first, one, other, last] = match;
    const range = /\d\s?[-–]$/.exec(text.slice(0, match.index)) ?? (/^[-+]/.test(quote) && /\d$/.exec(text.slice(0, match.index)));
    if (range) {
      const start = /[\d.,']*\s?[-–]?$/.exec(text.slice(0, match.index)).index;
      throw new Error(`amounts: ${show(text.slice(start, match.index + quote.length))} looks like a range, which is two numbers. Read its two parts on their own`);
    }
    found.push({ value: given(readNumber(one ?? other, how?.decimal, "amounts")), unit: first ?? last, quote, at: match.index });
  }
  return found;
}

const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const NAMED = MONTHS.map((month) => (month.length > 3 ? `${month.slice(0, 3)}(?:${month.slice(3)})?\\.?` : month)).join("|");
const DATES = new RegExp(
  "(?<![\\p{L}\\p{N}./-])(?:(\\d{4})-(\\d{2})-(\\d{2})" +
    `|(\\d{1,2})\\.? (${NAMED}) (\\d{4})|(${NAMED}) (\\d{1,2}), (\\d{4})` +
    "|(\\d{1,2})([./])(\\d{1,2})\\11(\\d{4}))(?![\\p{L}\\p{N}])", "giu");

const day = (year, month, date) => {
  const long = [31, year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0) ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
  if (month < 1 || month > 12 || date < 1 || date > long[month - 1]) return null;
  return `${String(year).padStart(4, "0")}-${String(month).padStart(2, "0")}-${String(date).padStart(2, "0")}`;
};
const monthOf = (name) => MONTHS.findIndex((month) => month.slice(0, 3).toLowerCase() === name.slice(0, 3).toLowerCase()) + 1;

export function dates(text, how) {
  const order = how?.order;
  if (order !== undefined && order !== "day-month" && order !== "month-day") throw new Error(`dates: order is "day-month" or "month-day", and not ${show(order)}`);
  const found = [];
  for (const match of mustBeText(text, "dates").matchAll(DATES)) {
    const [quote, y1, m1, d1, d2, n2, y2, n3, d3, y3, one, , two, y4] = match;
    let value;
    if (y1) value = day(+y1, +m1, +d1);
    else if (n2) value = day(+y2, monthOf(n2), +d2);
    else if (n3) value = day(+y3, monthOf(n3), +d3);
    else {
      const ways = [["day-month", day(+y4, +two, +one)], ["month-day", day(+y4, +one, +two)]].filter(([name, way]) => way && (order === undefined || order === name));
      if (ways.length === 2 && ways[0][1] !== ways[1][1]) {
        const say = (way) => `${+way.slice(8)} ${MONTHS[+way.slice(5, 7) - 1]}`;
        throw new Error(`dates: ${show(quote)} can be ${say(ways[0][1])} or ${say(ways[1][1])}. Say which: { order: "day-month" } or { order: "month-day" }`);
      }
      value = ways[0]?.[1];
    }
    if (value) found.push({ value, quote, at: match.index });
  }
  return found;
}

export function links(text) {
  return [...mustBeText(text, "links").matchAll(/https?:\/\/[^\s<>"'`()[\]{}]+/g)].map((match) => {
    const address = match[0].replace(/[.,;:!?]+$/, "");
    return { value: address, quote: address, at: match.index };
  });
}

const byNames = (rows, who, lineOf) => {
  const [names, ...others] = rows;
  if (!names) return [];
  const twice = names.find((name, at) => names.findIndex((one) => one.value === name.value) < at);
  if (twice) throw new Error(`${who}: the column ${show(twice.value)} stands there twice. Give the columns different names first`);
  return others.map((row, at) => {
    if (row.length !== names.length) throw new Error(`${who}: line ${lineOf(at + 1)} has ${row.length} cells, and the first line has ${names.length}`);
    return Object.fromEntries(names.map((name, column) => [name.value, row[column]]));
  });
};

const separatorOf = (text) => {
  // Only what stands outside quotes in the first line can be one.
  const first = text.replace(/"[^"]*"/g, "").split(/\r?\n/, 1)[0];
  const there = [",", ";", "\t"].filter((sign) => first.includes(sign));
  if (there.length > 1) throw new Error(`csv: the first line has ${there.map((sign) => JSON.stringify(sign)).join(" and ")}. Say which is the separator, such as { separator: ${JSON.stringify(there[0])} }`);
  return there[0] ?? ",";
};

export function csv(text, how) {
  mustBeText(text, "csv");
  const separator = how?.separator ?? separatorOf(text);
  if (![",", ";", "\t"].includes(separator)) throw new Error(`csv: the separator is ",", ";" or "\\t", and not ${show(separator)}`);
  const rows = [];
  const starts = [];
  let [at, line, row] = [0, 1, []];
  while (at < text.length) {
    if (!row.length) starts.push(line);
    const from = at;
    if (text[at] === '"') {
      const opened = line;
      for (at += 1; ; at += 1) {
        if (at >= text.length) throw new Error(`csv: a quote that begins in line ${opened} never ends`);
        if (text[at] === "\n") line += 1;
        if (text[at] !== '"') continue;
        if (text[at + 1] !== '"') break;
        at += 1;
      }
      at += 1;
      if (at < text.length && text[at] !== separator && text[at] !== "\n" && text[at] !== "\r") throw new Error(`csv: line ${line} goes on behind a quote that ended`);
      const quote = text.slice(from, at);
      row.push({ value: quote.slice(1, -1).replaceAll('""', '"'), quote, at: from });
    } else {
      while (at < text.length && text[at] !== separator && text[at] !== "\n" && text[at] !== "\r") at += 1;
      const quote = text.slice(from, at);
      row.push({ value: quote, quote, at: from });
    }
    if (text[at] === separator) {
      at += 1;
      if (at === text.length) row.push({ value: "", quote: "", at });
      continue;
    }
    if (text[at] === "\r") at += 1;
    if (text[at] === "\n") at += 1;
    line += 1;
    // An empty line is no row.
    if (row.length > 1 || row[0].quote !== "") rows.push(row);
    else starts.pop();
    row = [];
  }
  if (row.length) rows.push(row);
  return byNames(rows, "csv", (place) => starts[place]);
}

const cellsOf = (line, from) => {
  const cells = [];
  let start = 0;
  for (let at = 0; at <= line.length; at += 1) {
    if (line[at] === "\\") { at += 1; continue; }
    if (at < line.length && line[at] !== "|") continue;
    const raw = line.slice(start, at);
    const quote = raw.trim();
    cells.push({ value: quote.replaceAll("\\|", "|"), quote, at: from + start + (quote ? raw.indexOf(quote) : 0) });
    start = at + 1;
  }
  const whole = line.trim();
  if (whole.startsWith("|")) cells.shift();
  if (/(?:^|[^\\])\|$/.test(whole) && cells.length > 1) cells.pop();
  return cells;
};

export function table(text) {
  const lines = [...mustBeText(text, "table").matchAll(/([^\r\n]*)(?:\r\n|\n|\r|$)/g)].map((match) => [match[1], match.index]);
  const divides = (line) => /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/.test(line) && line.includes("|");
  const head = lines.findIndex(([line], at) => at + 1 < lines.length && line.includes("|") && divides(lines[at + 1][0]) && cellsOf(line, 0).length === cellsOf(lines[at + 1][0], 0).length);
  if (head < 0) return [];
  const rows = [cellsOf(...lines[head])];
  for (const [line, at] of lines.slice(head + 2)) {
    if (!line.trim() || !line.includes("|")) break;
    rows.push(cellsOf(line, at));
  }
  return byNames(rows, "table", (place) => head + 2 + place);
}

export function json(text) {
  mustBeText(text, "json");
  // A number stands outside a text, so texts are matched first and left alone.
  const safe = text.replace(/"(?:[^"\\]|\\.)*"|-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?/g, (part) => {
    if (part.startsWith('"')) return part;
    const number = Number(part);
    if (/[eE]/.test(part)) return Number.isFinite(number) ? part : JSON.stringify(part);
    const digits = part.includes(".") ? part.replace(/\.?0+$/, "") : part;
    return (digits === "-0" ? "0" : digits) === (Number.isFinite(number) ? exact(number, "json") : "") ? part : JSON.stringify(part);
  });
  try {
    JSON.parse(text);
    return JSON.parse(safe);
  } catch (error) {
    throw new Error(`json: this is no JSON: ${error.message}`);
  }
}
