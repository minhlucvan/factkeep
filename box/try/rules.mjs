// Rules that hold for all input, tried with invented input from a fixed start: node box/try/rules.mjs
import { registerHooks } from "node:module";
import { inside } from "./stand-in.mjs";

registerHooks({
  resolve: (name, context, next) =>
    name.startsWith("box:") ? { url: new URL(`../modules/${name.slice(4)}.js`, import.meta.url).href, format: "module", shortCircuit: true } : next(name, context),
});
globalThis.inside = inside;
await import("../inner.js");
const [number, text, read] = await Promise.all(["number", "text", "read"].map((name) => import(`box:${name}`)));

let state = 20261228;
const next = (below) => { state = (Math.imul(state, 1103515245) + 12345) >>> 0; return (state >>> 8) % below; };
const one = (all) => all[next(all.length)];
const decimal = () => `${next(4) ? "" : "-"}${1 + next(10 ** (1 + next(6)))}${next(3) ? `.${String(next(10000)).padStart(4, "0")}` : ""}`;
const PIECES = ["tea", " ", "4,00 EUR", "€3.50", "100 g", ",", "\n", "|", "\"", "🍵", "3 April 2026", "2026-04-03", "12 000 VND", ".", "-", "ß", "https://tea.example/a", ";", "- 7 %", "(", "1.234,50 $", "---"];
const words = () => Array.from({ length: next(14) }, () => one(PIECES)).join("");
const same = (a, b) => String(a) === String(b);

const rules = {
  "taking away what was added gives the first again": () => { const [a, b] = [decimal(), decimal()]; return same(number.minus(number.sum([a, b]), b), number.sum([a])) || [a, b]; },
  "the order does not change a sum": () => { const all = Array.from({ length: 6 }, decimal); return same(number.sum(all), number.sum([...all].reverse())) || all; },
  "a number is within a move of itself": () => { const [a, b] = [decimal(), decimal()]; return number.within(b, a, { percent: 1e9 }) === true && number.within(a, a, { by: 0 }) || [a, b]; },
  "a small rest never looks like the limit": () => { const [a, b] = [decimal(), decimal()]; const moved = String(number.change(a, b)).replace("-", ""); return !(+moved <= 20 && !number.within(b, a, { percent: 20 })) || [a, b]; },
  "a quote stands at its place": () => {
    const from = words();
    for (const name of ["amounts", "dates", "links", "csv", "table"]) {
      let found;
      try { found = read[name](from); } catch (error) { if (error.message.startsWith(`${name}:`)) continue; return [name, from, error.message]; }
      const all = name === "csv" || name === "table" ? found.flatMap((row) => Object.values(row)) : found;
      if (!all.every(({ quote, at }) => from.slice(at, at + quote.length) === quote)) return [name, from, all];
    }
    return true;
  },
  "a tidy text stays as it is": () => { const from = words(); return text.tidy(text.tidy(from)) === text.tidy(from) || from; },
};
let bad = 0;
for (const [says, rule] of Object.entries(rules)) {
  for (let turn = 0; turn < 5000; turn += 1) {
    let got;
    try { got = rule(); } catch (error) { got = error.message; }
    if (got !== true) { bad += 1; console.log(`FAILED ${says}: ${JSON.stringify(got)}`); break; }
  }
}
console.log(`${Object.keys(rules).length - bad} rules hold for 5000 inputs each, ${bad} do not`);
process.exitCode = bad ? 1 : 0;
