// What the modules share. It runs once, before them, and is taken away before a script starts, so no script can reach it.
// `inside` has the functions in Rust already.
const inside = globalThis.inside;

/** A value as it can stand in a message: short, and never as an order. */
const show = (value) => {
  const text = typeof value === "object" && value !== null ? JSON.stringify(value) : typeof value === "string" ? JSON.stringify(value) : String(value);
  return text.length > 60 ? `${text.slice(0, 57)}...` : text;
};

const mustBeText = (value, who) => {
  if (typeof value !== "string") throw new TypeError(`${who}: it needs a text, and got ${show(value)}`);
  return value;
};
const mustBeList = (value, who) => {
  if (!Array.isArray(value)) throw new TypeError(`${who}: it needs a list, and got ${show(value)}`);
  return value;
};
const mustBePlaces = (how, who) => {
  const places = how?.places;
  if (places === undefined) throw new Error(`${who}: say how many places the answer has, such as { places: 2 }`);
  if (!Number.isInteger(places) || places < 0 || places > 100) throw new Error(`${who}: places is a whole number from 0 to 100, and not ${show(places)}`);
  return places;
};

/** `1e-7` as `0.0000001`. */
const withoutPower = (text) => {
  const [, sign, whole, part = "", power] = /^(-?)(\d+)(?:\.(\d+))?e([-+]\d+)$/.exec(text) ?? [];
  if (power === undefined) return text;
  const point = whole.length + Number(power);
  const digits = whole + part;
  if (point <= 0) return `${sign}0.${"0".repeat(-point)}${digits}`;
  return `${sign}${digits.slice(0, point).padEnd(point, "0")}${digits.length > point ? `.${digits.slice(point)}` : ""}`;
};

/** The number as its digits, such as `4.2`. */
const exact = (value, who) => {
  if (typeof value === "number" && Number.isFinite(value)) return withoutPower(String(value));
  if (typeof value === "bigint") return String(value);
  if (typeof value === "string") {
    if (/^-?\d+(\.\d+)?$/.test(value)) return value;
    throw new Error(`${who}: ${show(value)} is no plain number such as "4.20". Words that a person wrote go through read(…) of box:number first`);
  }
  throw new TypeError(`${who}: ${show(value)} is no number`);
};

/** A number if JavaScript holds these digits exactly, and else the text. */
const given = (digits) => {
  const number = Number(digits);
  return Number.isFinite(number) && withoutPower(String(number)) === digits ? number : digits;
};

const readNumber = (words, decimal, who) => {
  if (decimal !== undefined && decimal !== "," && decimal !== ".") throw new Error(`${who}: decimal is "," or ".", and not ${show(decimal)}`);
  const ways = inside.readings(words);
  if (!ways.length) throw new Error(`${who}: ${show(words)} is no number`);
  const fitting = ways.filter(([point]) => decimal === undefined || point === "" || point === decimal);
  if (!fitting.length) throw new Error(`${who}: ${show(words)} cannot be read with { decimal: "${decimal}" }`);
  const numbers = [...new Set(fitting.map(([, number]) => number))];
  if (numbers.length > 1) throw new Error(`${who}: ${show(words)} can be ${numbers.join(" or ")}. Say which sign begins the decimals: { decimal: "," } or { decimal: "." }`);
  return numbers[0];
};

Object.assign(inside, { show, mustBeText, mustBeList, mustBePlaces, exact, given, readNumber });

/** Every part of an answer must be a value that JSON can hold. */
const mustBeValue = (value, who, path = []) => {
  const kind = typeof value;
  if (value === null || kind === "string" || kind === "boolean" || (kind === "number" && Number.isFinite(value))) return value;
  const inside = Array.isArray(value) || (kind === "object" && [Object.prototype, null].includes(Object.getPrototypeOf(value)));
  if (!inside || path.length > 100) throw new Error(`${who}: ${path.length ? `\`${path.join(".")}\` of the answer` : "the answer"} is ${inside ? "too deep" : show(value)}, which cannot be given back`);
  for (const [name, part] of Object.entries(value)) {
    // Nothing is left out in silence, as JSON would do.
    mustBeValue(part, who, [...path, name]);
  }
  return value;
};

/** A script of one kind: it runs the function and looks at the answer. */
const kindOf = (kind, look, answer) => {
  if (typeof look !== "function") throw new TypeError(`${kind}: it needs a function, and got ${show(look)}`);
  const script = (input) => {
    const got = look(input);
    if (typeof got?.then === "function") throw new Error(`${kind}: the function gives a promise, and nothing can wait in the box. Leave out \`async\``);
    return mustBeValue(answer(got, input), kind);
  };
  return Object.defineProperty(script, "kind", { value: kind });
};

/** Why something is not a yes, for the person who decides then. */
const reason = (why, who) => {
  if (typeof why !== "string" || !why.trim()) throw new Error(`${who}: give the reason, such as ${who}("the unit changed")`);
  return why;
};

/** What `yes` and the others gave is known by itself, so `true` or an object from the input never counts as one. */
const answers = () => {
  const made = new WeakSet();
  return {
    make: (answer) => { made.add(answer); return Object.freeze(answer); },
    must: (kind, choice) => (got) => {
      if (typeof got !== "object" || got === null || !made.has(got)) throw new Error(`${kind}: the answer must come from ${choice}, and it is ${show(got)}`);
      return got;
    },
  };
};

Object.assign(inside, { mustBeValue, kindOf, reason, answers });
