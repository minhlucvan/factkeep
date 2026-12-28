const inside = globalThis.inside;
const { mustBeList, mustBeText, show } = inside;

export function fact(name, found, more) {
  if (typeof name !== "string" || !/^[a-z0-9][a-z0-9-]*$/.test(name)) throw new Error(`fact: ${show(name)} is no name. Use a-z, 0-9 and "-", or \`key\` of box:facts to make one from words`);
  if (typeof found?.quote !== "string" || !Number.isInteger(found.at)) throw new Error("fact: what was found has no quote. Take it from a function of box:read, or from `find` of box:text");
  const { value, unit, quote, at } = found;
  const made = { name, value: unit === undefined ? value : { number: value, unit }, quote, at };
  if (more?.text !== undefined) made.text = mustBeText(more.text, "fact");
  return made;
}

const isPlain = (value) => typeof value === "object" && value !== null;
const lacks = (value) => (value === undefined ? null : value);

export function differences(before, after) {
  const found = [];
  const look = (one, other, path) => {
    if (isPlain(one) && isPlain(other) && Array.isArray(one) === Array.isArray(other)) {
      const names = [...new Set([...Object.keys(one), ...Object.keys(other)])].sort();
      for (const name of Array.isArray(one) ? names.sort((a, b) => a - b) : names) look(one[name], other[name], [...path, name]);
    } else if (!Object.is(one, other)) {
      found.push({ path: path.join("."), before: lacks(one), after: lacks(other) });
    }
  };
  look(before, after, []);
  return found;
}

// Reading a written moment needs no clock.
const moment = (one) => (typeof one?.public === "string" ? Date.parse(one.public) : Number.NaN);
const nameOf = (one) => show(one?.key ?? one);

export function newest(facts) {
  const all = mustBeList(facts, "newest");
  const without = all.find((one) => Number.isNaN(moment(one)));
  if (without !== undefined) throw new Error(`newest: ${nameOf(without)} has no public date. Leave such facts out first, or name \`public\` in \`needs.fields\``);
  const latest = all.reduce((last, one) => (last === null || moment(one) > moment(last) ? one : last), null);
  const same = all.filter((one) => moment(one) === moment(latest));
  if (same.length > 1) throw new Error(`newest: ${same.slice(0, 3).map(nameOf).join(" and ")} have the same public date, so none is the newest`);
  return latest;
}

export const sound = (facts) =>
  mustBeList(facts, "sound").filter((one) => {
    for (const field of ["status", "stale"]) {
      if (one?.[field] === undefined) throw new Error(`sound: ${nameOf(one)} does not say \`${field}\`. Name it in \`needs.fields\``);
    }
    return one.status === "supported" && !one.stale;
  });

export function key(...parts) {
  if (!parts.length) throw new Error("key: it needs at least one part");
  const segments = parts.flatMap((part) => mustBeText(part, "key").split("/"));
  return segments.map((part) => {
    const made = inside.fold(part).replaceAll("ß", "ss").replaceAll("æ", "ae").replaceAll("œ", "oe").trim().replace(/[^\p{L}\p{N}._-]+/gu, "-").replace(/^[-._]+|-+$/g, "");
    if (!/^[a-z0-9][a-z0-9._-]*$/.test(made)) throw new Error(`key: ${show(part)} has no name in a-z and 0-9. Give one yourself`);
    return made;
  }).join("/");
}
