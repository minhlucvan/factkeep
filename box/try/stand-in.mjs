// What `crates/script-inside` gives the modules in Rust, written a second time for Node. It is for trying the modules
// without a build, and proves nothing about the box itself.
import { createHash } from "node:crypto";

const scaled = (text) => {
  const [whole, part = ""] = text.replace(/^[-+]/, "").split(".");
  const size = BigInt(whole + part);
  return { size: text.startsWith("-") ? -size : size, places: part.length };
};
const written = (size, places) => {
  const digits = (size < 0n ? -size : size).toString().padStart(places + 1, "0");
  const whole = digits.slice(0, digits.length - places);
  const part = digits.slice(digits.length - places).replace(/0+$/, "");
  return `${size < 0n ? "-" : ""}${whole}${part ? `.${part}` : ""}`;
};
const level = (one, two) => {
  const [a, b] = [scaled(one), scaled(two)];
  const places = Math.max(a.places, b.places);
  return [a.size * 10n ** BigInt(places - a.places), b.size * 10n ** BigInt(places - b.places), places];
};
// The letters that `plain` of `crates/core` knows.
const folded = (text) =>
  [...text.toLowerCase()].map((letter) => {
    if (/[\u0300-\u036f]/.test(letter)) return "";
    if (letter === "đ" || letter === "ø" || letter === "ł") return { đ: "d", ø: "o", ł: "l" }[letter];
    return letter <= "\u1eff" ? letter.normalize("NFD").replace(/[\u0300-\u036f]/g, "") : letter;
  }).join("");
const away = (one, two) => {
  const rows = [[...Array(two.length + 1).keys()]];
  for (let i = 1; i <= one.length; i += 1) {
    rows.push([i]);
    for (let j = 1; j <= two.length; j += 1) {
      let least = Math.min(rows[i - 1][j - 1] + (one[i - 1] === two[j - 1] ? 0 : 1), rows[i - 1][j] + 1, rows[i][j - 1] + 1);
      if (i > 1 && j > 1 && one[i - 1] === two[j - 2] && one[i - 2] === two[j - 1]) least = Math.min(least, rows[i - 2][j - 2] + 1);
      rows[i].push(least);
    }
  }
  return rows[one.length][two.length];
};
export const inside = {
  add: (one, two) => { const [a, b, places] = level(one, two); return written(a + b, places); },
  subtract: (one, two) => { const [a, b, places] = level(one, two); return written(a - b, places); },
  multiply: (one, two) => { const [a, b] = [scaled(one), scaled(two)]; return written(a.size * b.size, a.places + b.places); },
  compare: (one, two) => { const [a, b] = level(one, two); return a < b ? -1 : a > b ? 1 : 0; },
  // `out`: every rest goes away from zero. Else a half does.
  divide: (one, two, places, out) => {
    const [a, b] = level(one, two);
    const [top, below] = [(a < 0n ? -a : a) * 10n ** BigInt(places), b < 0n ? -b : b];
    const rest = top % below;
    const up = out ? rest > 0n : rest * 2n >= below;
    const size = top / below + (up ? 1n : 0n);
    return written(a < 0n !== b < 0n ? -size : size, places);
  },
  // Every way to read the words, as `[the sign before the decimals or "", the number]`.
  readings: (words) => {
    const found = [];
    const sign = words.startsWith("-") ? "-" : "";
    const digits = words.replace(/^[-+]/, "");
    for (const [point, groups] of [[".", ["", ",", "'", " ", "\u00a0", "\u202f"]], [",", ["", ".", " ", "\u00a0", "\u202f"]]]) {
      for (const group of groups) {
        const cut = digits.split(point);
        if (cut.length > 2 || (cut.length === 2 && !/^\d+$/.test(cut[1]))) continue;
        const fits = group === "" ? /^\d+$/.test(cut[0]) : cut[0].includes(group) && cut[0].split(group).every((part, at) => (at ? /^\d{3}$/ : /^[1-9]\d{0,2}$/).test(part));
        if (fits) found.push([cut.length === 2 ? point : group === "." ? "," : group === "," ? "." : "", written(scaled(sign + cut[0].replaceAll(group || "\0", "") + (cut[1] ? `.${cut[1]}` : "")).size, (cut[1] ?? "").length)]);
      }
    }
    return found;
  },
  fold: folded,
  nearest: (word, known) => {
    const most = Math.min(2, Math.floor([...folded(word)].length / 3));
    let best = null;
    for (const one of known) {
      const far = away([...folded(word)], [...folded(one)]);
      if (one !== "" && far <= most && (best === null || far < best[0])) best = [far, one];
    }
    return best && best[1];
  },
  hash: (text) => createHash("sha256").update(text, "utf8").digest("hex"),
};
