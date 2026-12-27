# The engine, and what a script can use

This belongs to [design.md](design.md), which says why there is a box and in which order work is done.

## The engine

| Part | Choice | Why |
| --- | --- | --- |
| Language | JavaScript with modules. Types come as a file for editors | Agents and people know it |
| Engine | QuickJS, through `rquickjs` 0.15 or later | It [builds for WebAssembly without a system below it](https://github.com/DelSkayn/rquickjs). The one thing it then asks from outside is a clock, and we give it one that stands still |
| Wall | WebAssembly, run by [Wasmi 2](https://docs.rs/wasmi/latest/wasmi/) | It counts steps and limits memory from outside the engine. If it fails the time in the trial, Wasmtime takes its place, and no script changes |
| Second wall | A process without a store and without a key | A flaw in the first wall finds nothing |

**Looked at instead: [Javy](https://github.com/bytecodealliance/javy).** It joins QuickJS and WebAssembly already, and takes additions in Rust. Its guide shows additions as global names, and does not say whether modules work. Look at it again in the trial: if it can do what this page needs, we look after less.

### What is inside the box

```mermaid
flowchart TD
  subgraph server["Server or command line"]
    host["crates/script: limits, places, kept answers"]
  end
  subgraph process["Process without a store"]
    subgraph wasm["WebAssembly"]
      quickjs["QuickJS"] --> modules["Modules box:…"]
      modules --> rules["crates/core and other Rust, built for WebAssembly"]
      script["The script"] --> quickjs
    end
  end
  host -- "input as bytes" --> wasm
  wasm -- "answer as bytes" --> host
```

**A helper is inside the box, never outside.** The usual way is to let a script call functions of the program around it. Then each function is a hole in the wall, and its work is not counted. Here the Rust code of a helper is built for WebAssembly and lies beside QuickJS. So it is quick, it is counted like the rest, and it can reach nothing either.

**The rules of Factkeep are the same code.** `crates/core` does no input or output, so it can go in as it is. A script that asks whether two words are alike gets the answer that a search would give.

### One call

1. Take a prepared copy of the box, with QuickJS and the modules loaded.
2. Load the script. Read what it `needs`, without giving it data.
3. Give it one part of the input, and count its steps.
4. Take the answer, check its shape, and throw the copy away.

## A script

A script is one module. It may say what it needs, and it gives one function.

```js
import { check, yes, no, unsure } from "box:check";
import { change } from "box:number";

export const needs = {
  also: { supplier: { from: "shop/supplier", fields: ["value"] } },
};

export default check(({ after, before, also }) => {
  if (!before) return unsure("this tea has no earlier price");
  const moved = change(before.value.number, after.value.number);
  if (Math.abs(moved) <= 20) return yes();
  const other = also.supplier[after.name];
  if (other?.value.number === after.value.number) return yes("the supplier says the same");
  return no(`the price moved by ${moved} percent`);
});
```

For a question, a plain function is enough: `export default ({ rows }) => rows.length`.

### What it needs

| Field of `needs` | Meaning |
| --- | --- |
| `fields` | The only fields that it gets of each fact |
| `each` | It looks at each fact alone, so parts can be kept and work can stop early |
| `keeps` | The fields that it gives back unchanged. A later condition about them can move before it |
| `also` | Facts of other scopes that it wants beside its input, by name. They are read before it starts, with the rights of whoever asks |
| `now`, `seed` | It wants the time of the question, or a start value for chance |

**`also` is how a script reaches more knowledge.** It says what it wants, and Factkeep reads it in one go, narrowed and by the index. The script cannot ask in the middle. So the cost is known before, and the answer can be kept.

### What it gets

| Kind | From `box:…` | Its input, beside `args`, `also`, `now`, `seed` | It gives |
| --- | --- | --- | --- |
| Query | `query` | `rows` | rows |
| Check | `check` | `after`, `before`, `by` | `yes()`, `no(why)`, `unsure(why)` |
| Clean | `clean` | `item` | the clean text or value |
| Extract | `extract` | `item`, `known` | facts with quotes |
| Tool | `tool` | `question`, `event`, `facts`, `inputs` | `report`, `facts` |
| Start | `start` | `event`, `facts` | `yes()` or `no(why)`, and inputs |

A fact in the input has `key`, `name`, `version`, `value`, `text`, `status`, `accepted`, `stale`, `public` and `evidence`, as far as `fields` names them. So a script can see that a value is stale and leave it out.

There is one more thing: `console.log`. Its first 100 lines go to whoever tries the script. They are never stored, and never part of an answer.

## The modules

The names begin with `box:`, so the name of the product is not in anybody's script.

| Module | What it does | Behind it |
| --- | --- | --- |
| `box:number` | `sum`, `minus`, `times`, `divide`, `round`, `average`, `median`, `change` (percent), `within`, `read` ("4,00") | Exact decimal numbers, in Rust |
| `box:date` | `read`, `day`, `week`, `month`, `quarter`, `add`, `between`, `range` | Days and moments in UTC |
| `box:text` | `fold`, `tidy`, `words`, `lines`, `like`, `nearest`, `find`, `hash` | `fold` and `nearest` are those of `crates/core` |
| `box:rows` | `group`, `index`, `join`, `sort`, `unique`, `pivot`, `running` | JavaScript |
| `box:read` | `csv`, `json`, `table` and `fields` of Markdown, `amounts`, `dates`, `links` | `crates/core` where it exists |
| `box:facts` | `fact`, `differences`, `newest`, `sound`, `key` | `crates/contract` for the shapes |
| `box:agree` | `within`, `ranked`, `most`, `outliers` | JavaScript over `box:number` |
| `box:query`, `box:check`, `box:clean`, `box:extract`, `box:tool`, `box:start` | The kinds above. Each checks the answer and gives the types | The same checks that Factkeep makes afterwards |

### Rules for every helper

- **It never guesses.** `read("1,234")` ends with an error that asks which sign stands for the decimals. `read("1,234", { decimal: "," })` is 1.234.
- **It is exact.** `sum([0.1, 0.2])` is `0.3`. `divide` asks for the number of places. A number that JavaScript cannot hold comes back as text.
- **It changes nothing that it was given.**
- **It keeps the origin.** What `box:read` and `find` give has `value`, `quote` and `at`: the exact words, and where they stand. `fact` takes the quote from there, so a script cannot forget it or write it differently.
- **An error says what to do,** with the line of the script.

Extraction becomes short, and its quotes are right by themselves:

```js
import { extract } from "box:extract";
import { amounts } from "box:read";
import { fact } from "box:facts";

export default extract(({ item }) =>
  amounts(item.text, { decimal: "," })
    .filter((found) => found.unit === "EUR")
    .map((found, place) => fact(`price-${place + 1}`, found)),
);
```

### What is not there, and stays out

| Missing | Instead |
| --- | --- |
| Files, network, other programs, waiting | A connector or a script of a runner |
| Reading the store in the middle | `needs.also` |
| Writing a fact | Give it back. Mandates and people decide |
| Asking a model | A judge or a reader, which are agents |
| The time, chance | `needs.now`, `needs.seed` |
| Time zones, sorting by the rules of a language | They change with each release of their tables, so an answer would not repeat. Sorting uses `fold`. Add them when someone needs them, with the version of the table in the answer |
| Packages from npm | A file of one's own beside the script, up to 256 KB together, in plain text that a person can read |

## The package

| Part | Where | What |
| --- | --- | --- |
| The outside | `crates/script` | Limits, the process, kept answers. Rust, in the program |
| The inside | `crates/script-inside` | QuickJS with the modules in Rust, built for WebAssembly as `box.wasm` |
| The library | `box/` | Modules in JavaScript, the types, the texts of the guide, the examples and the tests |

- **`box.wasm` lies in the repository,** so that nobody needs a second compiler to build Factkeep. CI builds it again and compares every byte. A difference stops the change.
- **One source for the guide.** Each function has its description, its types and at least one example in one place. The guide, the hints of an editor, and what `factkeep script help number` prints are made from it. An agent asks for one module and need not read them all.
- **The types can be a package of their own** for editors. To publish it needs the owner's word.

### How it is tested

| Test | What it proves |
| --- | --- |
| Each example of the guide runs, and gives what the guide says | The guide is true |
| Cases from a table for each function, also empty, huge and wrong input | It does what it says, and its errors help |
| Invented input: `minus(sum([a, b]), b)` is `a`; a quote always stands at `at` in the text; the order of rows does not change a sum | Rules that hold for all input |
| The same questions to the core and to the box | One rule, one answer |
| A second program for decimal numbers and dates, in Python, on 10,000 cases | We do not only agree with ourselves |
| 500 kept scripts with their answers, compared byte for byte on macOS, Linux and Windows | A new version changes nothing in silence |
| Hostile input for everything that reads text, for an hour each night | No crash, no endless circle, no way out |
| Steps, time and memory of 20 usual jobs, for each change | It does not become slow unseen |

**A function without a row in each of the first three does not come in.** A check in `xtask` counts them.

### How it changes

- **A function comes in only when two real scripts need it.** Until then they write it themselves. This keeps the package small enough to know by heart.
- **A name that was released stays,** with the same answer. A better way gets a new name, and the old one points to it.
- **An answer that was wrong is mended,** and the notes of the release say so. `factkeep script made-by` lists the facts that a version of a script or of the box has made, so a person can have them made again. Nothing changes by itself.
- **The version of the box stands in the recipe** of each stored result, and in each kept answer. A script says nothing about versions, unless a large change comes: then `needs.box` names the old one, and it goes on for a year.

## Working with scripts

| Command | What it does |
| --- | --- |
| `factkeep script new check unit-is-right` | Writes a small script of this kind, with its cases |
| `factkeep script try FILE --from shop/orders` | Runs it on real facts, writes nothing, and says steps, time and what the order of work was |
| `factkeep script test FOLDER` | Runs its cases |
| `factkeep script help MODULE` | The guide for one module |

Cases lie beside a script, as data that a person can read:

```json
[
  { "says": "a small move is fine",
    "input": { "before": { "value": { "number": 4 } }, "after": { "name": "green", "value": { "number": 4.4 } }, "also": { "supplier": {} } },
    "gives": { "answer": "yes" } },
  { "says": "a jump needs a person",
    "input": { "before": { "value": { "number": 4 } }, "after": { "name": "green", "value": { "number": 9 } }, "also": { "supplier": {} } },
    "gives": { "answer": "no" } }
]
```

[upkeep.md](upkeep.md) says where they are stored, how a case names a fact, and who may change one.

**A script that decides something needs cases:** for a check, at least one yes and one that is not. The page where a person approves it shows the cases first, and then the code. So someone who reads no JavaScript can still see what they agree to.

## For the owner

1. **Is this the right first set of modules?** The plan begins with `number`, `text`, `read`, `facts` and the kinds. `date`, `rows` and `agree` follow when two real scripts need each.
2. **May `box.wasm` lie in the repository?** The plan says yes, if CI can build the same bytes. If it cannot, each release must bring it, and building from source needs a compiler for C.
3. **May `crates/script-inside` have code marked `unsafe`,** if the binding to QuickJS makes some? The rest of the repository forbids it. It would be only inside the walls. The plan says yes, for this one crate, and only if the trial shows that it cannot be avoided.
