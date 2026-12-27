# Verification

Only part 1 of the [tasks](tasks.md), the trial, has begun. Nothing of the engine is built.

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

## Rules for JavaScript or Lua, from 1.3

Written on 28 December 2026, before any run. **Nothing was run, and nothing runs before the owner says yes to the rules and to the limit.**

- **The question:** do agents make clearly fewer mistakes in Lua than in JavaScript? If not, JavaScript stays.
- **The jobs:** 3, 5, 7, 8 and 10 of the list above.
- **The runs:** 8 for each job and language, so 80, in mixed order, at most 3 at a time.
- **The agent:** `claude-sonnet-5-6`, with no tools, no network and an empty folder. It gets the job, the shape of the input and of the answer, and two examples. Only the name of the language and the frame of the function differ between the two texts.
- **The tries:** at most 3. After a wrong one it gets the error, or the first example that failed, and nothing else.
- **Right** means that ten hidden cases for each job give exactly the expected JSON. A program compares them. No model judges.
- **The languages** run as QuickJS 0.15 and as Luau, both without files and network, with 1 second for each case. The hidden cases and one right answer in each language are written before the first run, and both answers must pass.
- **What is counted:** right at the first try, right within three, tries, tokens and dollars. All runs are reported, also the bad ones. A run that breaks for a reason outside the agent is repeated once and named.
- **The decision:** Lua is proposed only if at least 6 more of its 40 runs are right at the first try, and it is not behind in the runs that are right within three. Everything else means JavaScript. With 40 runs a smaller difference can be chance.
- **The limit: 10 US dollars for everything,** and 0.25 for one run. At the limit it stops, and what is missing is named. We expect 2 to 6 dollars, from at most 3,000 written tokens for each try at 10 dollars for a million. That is a guess.
- **More to download, only after a yes:** `mlua` 0.12.3, `mlua-sys` 0.14.0 and `luau0-src` 0.24.1, all MIT, from crates.io, 1.1 MB, and a few small packages that they ask for.

## Not done

- **1.2:** no box is built and nothing is measured. The programs of the trial are written and not compiled yet. They wait for a turn to build on this computer, which other work shares.
- **Javy:** not compared, for the reason above.
- **1.3:** no run. It waits for a yes to the rules and the limit.
- **1.4:** no recommendation yet, because there are no numbers.
