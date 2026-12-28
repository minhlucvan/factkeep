// Runs the examples and cases of the guide in Node, with a stand-in for what is Rust in the box:
//   node box/try/try.mjs
import { readFileSync, readdirSync } from "node:fs";
import { registerHooks } from "node:module";
import { isDeepStrictEqual } from "node:util";
import { inside } from "./stand-in.mjs";

const at = (path) => new URL(`../${path}`, import.meta.url);
registerHooks({
  resolve: (name, context, next) =>
    name.startsWith("box:") ? { url: at(`modules/${name.slice(4)}.js`).href, format: "module", shortCircuit: true } : next(name, context),
});
globalThis.inside = inside;
await import("../inner.js");

let [good, bad] = [0, 0];
for (const file of readdirSync(at("guide")).filter((name) => name.endsWith(".json")).sort()) {
  const guide = JSON.parse(readFileSync(at(`guide/${file}`), "utf8"));
  const module = await import(guide.module).catch((error) => ({ failed: error }));
  const names = guide.functions.map((one) => one.name);
  const tell = (what, words) => { bad += 1; console.log(`FAILED ${guide.module} ${what}: ${words}`); };
  if (module.failed) { tell("does not load", module.failed.message); continue; }
  const more = Object.keys(module).filter((name) => !names.includes(name));
  if (more.length) tell("has functions without a guide", more.join(", "));
  for (const { name, example, gives, cases } of guide.functions) {
    if (typeof module[name] !== "function") { tell(name, "is not there"); continue; }
    for (const one of [{ says: "the example", run: example, gives }, ...cases]) {
      let got;
      try {
        got = { gives: new Function(...names, `return (${one.run});`)(...names.map((n) => module[n])) };
      } catch (error) {
        got = { error: error.message };
      }
      const fits = one.error
        ? got.error !== undefined && one.error.every((part) => got.error.includes(part))
        : got.error === undefined && isDeepStrictEqual(JSON.parse(JSON.stringify(got.gives)), one.gives);
      if (fits) good += 1;
      else tell(`${name}, ${one.says}`, `${one.run}\n  wanted ${JSON.stringify(one.error ?? one.gives)}\n  got    ${JSON.stringify(got.error ?? got.gives)}`);
    }
  }
}
console.log(`${good} passed, ${bad} failed`);
process.exitCode = bad ? 1 : 0;
