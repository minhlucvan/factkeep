# Design

## Context

- **A script of a runner is a program with all rights of its user.** It needs two approvals, a computer that is on, and a new process each time.
- **The server runs no code,** because a fault in a script could read every space on it. The box must keep that promise in another way.
- **The code of this repository has no `unsafe`,** and licences outside the list in `deny.toml` are refused.
- **The most expensive part of a question is reading what nobody needs.** So the order of the work matters more than the speed of an engine.

## Which engine

Looked at on 27 December 2026. "Not said" means that the page we read does not say it.

| Engine | For it | Against it | Verdict |
| --- | --- | --- | --- |
| **QuickJS inside WebAssembly** | Agents and people know JavaScript. A flaw in the engine stays inside the box. [Exact, repeatable limits](https://docs.wasmtime.dev/examples-interrupting-wasm.html) for steps | Slower than QuickJS alone. One more large outside part | **Proposed** |
| QuickJS straight in the program, with `rquickjs` | Fast, small, has limits for memory and time | [RUSTSEC-2026-0709](https://rustsec.org/advisories/RUSTSEC-2026-0709.html), of 22 December 2026: a few hundred bytes of plain JavaScript can break the memory of the program around it. Fixed in 0.15.0, but the next such flaw would reach every space again | No |
| Lua as Luau, with `mlua` | Fast, and [made to be embedded with untrusted code](https://luau.org/sandbox) | Written in C++, and its own page says that the wall is not proven. One long built-in call can pass the time limit. Fewer people write it | Second choice, also inside WebAssembly |
| Any WebAssembly module of the author | Every language, fast | Nobody can read what they approve. An agent cannot write ten lines and ask | Later, if someone needs it |
| Rhai | Written in Rust, small, made for this | [2 to 3 times slower than Python](https://rhai.rs/book/about/benchmarks.html) by its own numbers, and a language of its own that models know less | No |
| Starlark | Repeatable by design, looks like Python | The page of the [Rust version](https://github.com/facebook/starlark-rust) promises nothing about untrusted code or limits | No |
| CEL | [Always ends, very fast](https://cel.dev/), good for conditions | One expression only: no cleaning, no steps | Not as the engine. Look at it again if our own conditions become too small |
| Boa | JavaScript, written in Rust | [Calls itself experimental](https://github.com/boa-dev/boa) | Look again later |

[api.md](api.md) describes the engine as we propose it, what is inside the box, and what a script can use.

**What runs the WebAssembly is Wasmi, if it passes a trial,** part 1 of the tasks:

| | Wasmi | Wasmtime |
| --- | --- | --- |
| How | An interpreter in Rust | Makes machine code, or uses its own interpreter, which is [about 10 times slower](https://docs.wasmtime.dev/examples-pulley.html) |
| Steps are counted | [Yes](https://github.com/wasmi-labs/wasmi) | Yes, exactly |
| Looked at by others | Older versions, twice | By its own project and its users. The page we read names no audit |
| Licence | MIT or Apache-2.0, both allowed here | Apache-2.0. Its exact text must be read before it is allowed |

**We propose Wasmi, unless it is too slow.** It is smaller, makes no machine code, and has the licence we use. It fails if cleaning 10,000 short texts takes more than 2 seconds on a common laptop. Then Wasmtime is taken.

## Four walls

1. **The language** has no files, network, clock, chance or `eval`. They are taken out before the script starts.
2. **WebAssembly** gives the engine its own memory. A flaw in QuickJS breaks only that.
3. **A process of its own,** which opened no store and got no key. The server gives it bytes and takes bytes. One process serves one space at a time.
4. **A new box for each call.** A prepared copy makes this quick. Nothing is kept from the call before.

The limits lie outside the script, in the part that runs the WebAssembly. So also a long built-in call and a caught error end there.

## A script

An invented one, as an agent would write it:

```js
export default function ({ rows, args }) {
  const months = {};
  for (const order of rows) {
    const month = order.value.day.slice(0, 7);
    months[month] = (months[month] ?? 0) + order.value.cups * args.price;
  }
  return Object.entries(months).map(([month, sum]) => ({ month, sum }));
}
```

| Place | It gets | It gives | Needs a yes |
| --- | --- | --- | --- |
| A query | Facts that are left, and `args` | Rows | No |
| A check of a mandate | The change, the version before, what it is compared with | `yes`, `no` or `unsure`, with a reason | With the mandate |
| Cleaning of items | One item | The clean item. The original stays | With the source, and later versions as [upkeep.md](upkeep.md) says |
| Extraction from items with a fixed form | One item | Facts with quotes, which are checked as those of a reader | The same |
| A tool of a bundle | The request that a script of a runner gets | The same answer | With the bundle |
| The start of a playbook or a trigger | The event and the facts it names | `yes` or `no`, and the inputs | With the playbook or bundle |

In a bundle it stands as `box = "months.js"` where a tool has `run` today. **A tool with `box` needs no runner and no entry in `runner.toml`,** because that second word protects a computer, and here nothing can reach one.

## The order of the work

```mermaid
flowchart TD
  ask["A question"] --> kept{"Is an answer kept?"}
  kept -- yes --> done["Answer"]
  kept -- no --> narrow["View, scope and rights"]
  narrow --> conditions["Built-in conditions"]
  conditions --> fields["Only the fields it needs"]
  fields --> sums["Built-in count, sum, smallest, largest"]
  sums --> box["Script in the box, in parts"]
  box --> runner["Script of a runner, only if it needs the outside"]
  runner --> agent["Agent, only if it needs judgement"]
  agent --> done
```

A step is left out if the question does not need it. An invented query:

```toml
from = "shop/orders"
only = { property = "month", test = "is", value = "2026-05" }
fields = ["day", "cups"]
script = "months.js"
each = false
args = { price = 4 }
limit = 12
```

- **A condition moves before a script only if that changes nothing:** the script looks at each fact alone, and the condition is about fields that it says it leaves as they are. If in doubt, the written order holds.
- **`each = true` says that the script looks at each fact alone.** Then parts can be kept one by one, a limit can stop early, and only what changed runs again.
- **Conditions are those of a view of pages,** `Condition` in `crates/contract`. There is no second language for them.
- **The index is that of the plan `save-the-index`.** Until it exists, a query reads its scope, as `find` does today.

**What saves most, in this order:** an answer that is kept, a small scope, a condition, few fields, `each`, and only then a faster engine.

| Limit | To begin with |
| --- | --- |
| Memory of one script | 64 MB |
| Time of one script | 1 second in a question, 10 seconds in what runs by itself |
| Input and output | 10 MB and 1 MB |
| Scripts at once | Half of the processor cores, and at most 2 for each space |
| Share of a space for a day | 10 minutes of work, counted in steps |

All of these are guesses, and the trial measures them.

## Decisions

- **JavaScript, and one language only.** Rejected: letting each author choose. Every language would need its own box, its own limits and its own guide. The owner chose JavaScript on 28 December 2026, without a comparison. Reversed if agents often fail to write right scripts in real use.
- **The box may be on the server.** The owner allowed it on 27 December 2026. Rejected: only at a runner. Then a mandate could check nothing while a laptop is closed. Reversed at the first flaw that passes both WebAssembly and the process: then the box moves to the runner, and scripts stay as they are.
- **A question with a script needs no yes.** It reads what its asker may read, and changes nothing. Rejected: a yes for every script, because the owner wants people asked only when it matters.
- **Scripts live in the bundles of a space, and Git is a copy.** The owner accepted this on 28 December 2026. Rejected: Git as the home, because rights and approval would then stand in two places. Reversed if people review most scripts in Git anyway.
- **Cleaning and extracting scripts may update without a person,** inside limits that a person gave. The owner accepted this on 28 December 2026. Rejected: a yes for each version, because sources change their form often and the script reaches nothing. Reversed if more than 1 in 20 such updates is taken back.
- **We choose the order, and can always show it.** Rejected: leaving it to the author, because agents write the first thing that works. Rejected: a planner that learns from numbers, because a fixed order that everyone can read is enough to begin with.
- **This is no pipeline language.** A query is one question with one answer. What must be made again still comes from the links: [[D-links-are-the-pipeline]].
- **SQL is not offered.** Not every store has it, and it would tie the words of people to our tables. See [[D-one-store-contract]].
- **Kept answers are thrown away freely.** They lie beside the store and are no facts. Without them everything is slower, and nothing is different.

## Risks

- [A flaw in the part that runs WebAssembly] → the process behind it has no store and no key. Known flaws stop the build through `cargo deny`.
- [Whoever measures time learns something of others] → each space has its own process while it runs, and its own kept answers. The box has no clock. This lowers the risk and does not remove it.
- [Scripts are slow in a box inside a box] → the order keeps their input small. The trial says how slow.
- [Agents write a script where a condition would do] → the answer says so and shows the condition.
- [A script claims `each` and is wrong] → it gets one fact at a time, so it cannot look at others. What it `keeps` is a claim too. A claim about unchanged fields is compared with its answer, and a wrong one is refused.
- [The program becomes larger] → measured in the trial, for each system that we release for.
- [A new version of the box answers differently] → the version is a part of each kept answer and of the recipe that a stored result carries.

## For the owner

1. **May the server run scripts in such a box?** Answered on 27 December 2026: yes. The four walls are a condition of it.
2. **Is JavaScript right?** Answered on 28 December 2026: yes. So the paid comparison with Lua is not made.
3. **When should this be built?** The plan says after 0.1 and after `accept-by-mandate` with its built-in rules. Those rules and built-in sums may already cover much. Building begins when three real scripts are waiting that they cannot replace.
