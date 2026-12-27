# Verification

The owner said on 28 December 2026 to build parts 2 and 3 of the [tasks](tasks.md), after the measurements of 1.2. **There is no box yet.** Nothing in Rust is written or built for it. The JavaScript half of the library is written and was tried in Node, with a stand-in for the parts that will be Rust.

## The ten jobs, from 1.1

All data is invented. An agent made up the jobs from the examples in the plans of mandates, sources and playbooks. **They are no jobs that a real person was waiting for.** So this list can stop the plan, but it cannot prove a need. "Building begins when three real scripts are waiting" in [design.md](design.md) stays a second test.

| | For | The job | What does it without a script | Left |
| --- | --- | --- | --- | --- |
| 1 | Mandate | A new price of a tea may differ from the old one by at most 20 percent | The rule `moves-at-most`, planned in `accept-by-mandate` | No |
| 2 | Mandate | A price in the market may differ from that of the supplier by at most 2 percent | The rule `agrees-with`, planned there too | No |
| 3 | Mandate | The total of an order is the sum of its lines, less the discount, plus delivery, to the cent. The answer names the difference | No rule compares fields of one fact | **Yes** |
| 4 | Query | Cups sold in May, for each tea | The conditions `over` and `under` on the day, and the built-in sum by group, planned in this change | No |
| 5 | Query | From deliveries and sales: the day on which each tea had its lowest stock, and how much was there | No sum by group knows the order of the days | **Yes** |
| 6 | Query | Open orders from before 1 May, the oldest first | The conditions and the order of a view, which exist | No |
| 7 | Cleaning | `GREEN  tea,100g`, `green tea (0.1 kg)` and `Green Tea 100 G` become one name and 100 grams | No rule reads an amount out of a name | **Yes** |
| 8 | Cleaning | From a line of a price list, such as `Sencha 100 g .... 4,20 EUR`: the tea, the amount, the price, and the exact quote | Nothing. The other ways are a script of a runner or an agent | **Yes** |
| 9 | Playbook | Start "check the price" when a price gets a new version | The trigger `changed` with a scope, which exists | No |
| 10 | Playbook | Start "order tea" if at least 3 teas are below their own minimum and none of these is on order | A condition compares a property with a fixed value, never with another property | **Yes** |

**Five are left. Three were needed, so the trial goes on.**

It is closer than it looks. Formulas over facts are decided in [D-sources-in-surfaces-out](../../decisions/D-sources-in-surfaces-out.md) and not built. With formulas, a sum of lines and "stock less minimum" need no script, so 3 and 10 would leave the list. Then exactly three are left: 5, 7 and 8. Two of these three are cleaning of text.

## What the trial downloaded, from 1.2

Looked up on 28 December 2026 in the index and the interface of crates.io, in the list of the Rust release, and at GitHub. **The owner allowed the list under "Needed" on 28 December 2026, without Javy.** It was downloaded the same day, on a yes that another session passed on, and the owner confirmed it afterwards in the session of the trial. The packages that arrived were compared with the list: the same 64, and no other. They lie in the caches of `cargo` and `rustup`. The workspace and its `Cargo.toml` stay as they are.

### Needed

| What | Version | Licence | From | Size |
| --- | --- | --- | --- | --- |
| `rquickjs`, with `rquickjs-core` and `rquickjs-sys` | 0.15.0 | MIT | crates.io | 2.4 MB |
| `wasmi`, with 3 parts of its own | 2.0.6 | MIT or Apache-2.0 | crates.io | 0.4 MB |
| `wasmtime`, with 26 parts of its own: `wasmtime-*`, `cranelift-*`, `pulley-*`, `regalloc2`, `target-lexicon` | 52.0.1 | Apache-2.0 WITH LLVM-exception | crates.io | 3.9 MB |
| 30 small packages that these ask for, such as `object`, `gimli`, `wasmparser` | in the lock file of the trial | each allows MIT, Apache-2.0 or both | crates.io | 2.7 MB |
| The Rust library for `wasm32-unknown-unknown` | 1.99.0 | MIT or Apache-2.0 | static.rust-lang.org, by `rustup target add` | 23 MB |

Together 64 packages with 9.4 MB, and 23 MB for the target.

- **No other compiler is needed, we expect.** The `clang` on this computer can write WebAssembly, and the linker comes with Rust. This is not tried yet.
- **`rquickjs-sys` brings a compiled file:** `libc.a` from wasi-libc, 2.7 MB unpacked. Its build script fetches the WASI SDK by itself, but only for the targets `wasm32-wasi…`, which we do not use.
- **The licence of Wasmtime is not in `deny.toml`.** This matters only if Wasmtime is chosen. The exception only gives more rights than Apache-2.0 alone.

### Javy

**Javy was left out, so the comparison with it that task 1.2 asks for is not made.** No released Javy may be used. The newest, 9.1.0 of 30 July 2026, has `rquickjs-sys` 0.12.0, and every version before 0.15.0 has the flaw [RUSTSEC-2026-0709](https://rustsec.org/advisories/RUSTSEC-2026-0709.html). Its main branch has 0.15.0 since December, without a release.

| To build it from there | Size |
| --- | --- |
| The repository at commit `cb51172`, Apache-2.0 WITH LLVM-exception | about 100 MB with its history |
| Up to 371 more packages for the whole of it. How many the parts we need would take was not worked out | not worked out |
| The Rust library for `wasm32-wasip1` | 24 MB |
| The WASI SDK 24, which the build script fetches | 108 MB |

What it could save us is work, not time: it has the same QuickJS inside. An unreleased commit is nothing to build on, and the question can be asked again at its next release.

## JavaScript or Lua, from 1.3

**Dropped.** The owner chose JavaScript on 28 December 2026, without the paid comparison. Nothing was run or paid, and nothing for Lua was downloaded. So it was not measured whether agents make fewer mistakes in one of the two. The rules that were written for it are in the history of this file, at commit `440eb4f`.

## Red

### The modules in JavaScript, for 3.2 and 3.3

The descriptions, examples and cases were written first, in `box/guide`. They ran in Node before the modules were there.

```text
$ node box/try/try.mjs
FAILED box:facts does not load
FAILED box:number does not load
FAILED box:read does not load
FAILED box:text does not load
0 passed, 4 failed
```

Later the same for the six kinds: `153 passed, 6 failed`, because their modules were not there. In between, a mistake was found by reading: `newest` compared dates as texts. Two cases were added and failed before it was mended:

```text
FAILED box:facts newest, a part of a second counts: wanted "b", got "a"
FAILED box:facts newest, a date that is none
151 passed, 2 failed
```

## Green

### The modules in JavaScript, for 3.2 and 3.3

```text
$ node box/try/try.mjs
195 passed, 0 failed
$ node box/try/rules.mjs
6 rules hold for 5000 inputs each, 0 do not
```

**This is no proof of the box.** It ran in Node 24, and `box/try/stand-in.mjs` took the place of the Rust functions for decimal numbers, `fold`, `nearest`, the ways to read a number, and SHA-256. It shows no limit, no wall, no order of steps, and not that a script and Factkeep agree. All of it has to run again in QuickJS, and nothing in the tasks is ticked for it.

## Not done

- **1.2:** no box is built and nothing is measured. The programs of the trial are written and not compiled yet. They wait for a turn to build on this computer, which other work shares, and for a low load.
- **Javy:** not compared, for the reason above.
- **1.3:** dropped, see above.
- **1.4:** no recommendation yet, because there are no numbers.
- **Parts 2 and 3:** the contract, both crates, the process of its own, the attacks, the box itself, the comparison with Python and with `crates/core`, the guide and the commands.
- **A question that 1.2 decides:** the workspace forbids `unsafe`, and Rust counts already the usual way to give a WebAssembly program its entrances, `#[unsafe(no_mangle)]`, as such. A way without it starts QuickJS anew for each call, as an ordinary program with input and output, and cannot use a prepared copy. The time of a cold start says whether that is good enough.
- **Written and never run:** `box/attacks.json` with 62 hostile scripts for 2.6, and the five jobs of the trial as scripts with cases in `box/jobs`. The load of this computer was above the limit for tests, so not even Node ran them. The answers they name are what we want, and may hold mistakes.
