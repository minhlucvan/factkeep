# Design

## Context

An Office file is a ZIP package of parts, most of them XML. See `proposal.md` for the reason. The crate gets bytes and gives bytes or a refusal, so that the server, the folder and the command line can all use it.

## The parts of the crate

| Module | Holds |
| --- | --- |
| `package` | The ZIP: the list of parts, the limits, and a new package in which untouched parts are copied as they lie |
| `xml` | A strict reader that says for each tag and text at which bytes it stands |
| `relations` | Which part belongs to which, and what kind of file it is |
| `excel`, `word`, `powerpoint` | Reading and changing one kind |
| `words` | Finding words that are split over runs, for Word and PowerPoint |
| `compare` | Two versions |

**A change is a list of splices.** The reader finds the bytes of one cell or one run, and only these are replaced in the part. All other bytes of the part, and the packed bytes of all other parts, with their dates and extra fields, are copied and never written again.

**Every change is read back.** Before the new file is returned, it is read like any other and must hold exactly the old text with the named changes. If not, the change is refused. This guards against our own mistakes. It does not prove that Office opens the file.

## Which library

Sizes and dependencies are from crates.io and the cargo cache on 27 December 2026.

| Choice | On this computer | Brings | For | Against |
| --- | --- | --- | --- | --- |
| `zip` 9.10.1 with `flate2` | No | Always: `crc32fast`, `indexmap`, `memchr`, `typed-path`, `constant_time_eq`, `getrandom`, `libc`, `nix`, `zeroize`, and `windows-sys` on Windows | Widely used, reads every odd ZIP | Random numbers and system calls in a library that must be pure. We must still check names, overlaps and limits ourselves |
| **Our own package reader with `miniz_oxide` 0.9.1 (chosen)** | Yes, 71 KB, and `adler2` 2.0.1, 13 KB | Nothing more | Pure Rust. Refuses all that Office does not write. Copies parts as they lie | We own about 330 lines that read hostile bytes |
| Our own DEFLATE too | Nothing needed | Nothing | No question to the owner | A mistake there damages files. A tested library is safer |
| `quick-xml` 0.43.0 | No, 250 KB | `memchr`, which we already use | Fast, widely used | We must add the checks for document types, entities, depth and control characters |
| `roxmltree` 0.20.0 | Yes, 55 KB | Nothing | Gives the bytes of each element | Builds a tree of the whole sheet in memory. An old version |
| **Our own XML reader (chosen)** | Nothing needed | Nothing | Knows only what Office writes, and refuses the rest | We own about 400 lines |

**Which is safer?** For DEFLATE clearly the library. For the ZIP list, ours: the danger there is two programs that read one file in two ways, and the cure is to refuse everything unusual, which a general library does not do. For XML it is close. Ours is small, checks everything we rely on, and stands in one file, so `quick-xml` can replace it later without a change to the rest.

Rejected for now: `zip` and `quick-xml`. If real files from Office show ZIP or XML forms that our readers refuse and should not, take the library.

The owner chose the smaller way on 27 December 2026. What came in, both from the cargo cache of this computer, with nothing downloaded:

| Library | Version | Size, packed | Licence | Brings |
| --- | --- | --- | --- | --- |
| `miniz_oxide`, without default features, with `with-alloc` | 0.9.1 | 71 KB | MIT or Zlib or Apache-2.0 | `adler2` |
| `adler2` | 2.0.1 | 13 KB | 0BSD or MIT or Apache-2.0 | Nothing |

Both are pure Rust, with no C. `miniz_oxide` forbids `unsafe` code.

**A part is unpacked into a room of a fixed size.** The room is as large as the part says, and that size is checked against the limits first. The library cannot write past its end. If the bytes end too early, want more room, or something is left behind them, the file is refused. So a file that lies about its sizes costs no more than what it claims, and the claim is limited.

## The answers to hard cases

| Case | What happens | Why |
| --- | --- | --- |
| Words in a cell | They are written into the cell (`inlineStr`), not into the shared words | One part less differs. Excel moves them when it saves |
| Kept results | Taken out for every formula, not only those that count from the cell | To know which depend on it, we would have to understand every formula |
| A cell with a formula | Refused | The list of calculations (`calcChain`) would no longer fit, and a lost formula is easily missed |
| Heading of a table, pivot table, merged area | Refused | Excel repairs or ignores such a file |
| A protected sheet or document | Refused | A person locked it |
| A document that tracks changes | A change without an author is refused | It would pass by the person who reviews |
| Words in a text box | Read, not changed | Word holds them twice, once for old programs |
| Edits of one call | All look at the file as it was | The order then does not matter |
| Chart copies of numbers, pivot tables | Left as they are, and the answer says so | Office renews them |
| Formula that is shared | Only the first cell holds it. Others read as `the formula of C2, moved` | Moving it ourselves would be a guess |

## Limits

64 MB as a file, 128 MB of counted text in memory with one large file at a time (above 16 MB counted), four small files at one time, four that wait for the large one, ten seconds of waiting, 200 edits in one change, 256 MB unpacked in all, 10,000 parts, 200 times smaller by packing for a part above 1 MB, 256 levels of XML, 128 attributes on one tag, 256 prefixes at one time. They are constants. They become a setting when a second real use needs it.

ZIP64, parts with a password, other packings than DEFLATE, several disks, bytes before the first part or between parts, and overlapping parts are refused. So are document types and any encoding but UTF-8.

## What should move to `crates/contract` in piece 3

`Place` as a new kind of the contract's `Place`, and `Edit` with its `Value` and `Suggestion`, because commands, the server and a store of facts will name them. `Card`, `Piece` and `Refusal` stay here. They have no `serde` yet, because nothing stores or sends them.

## Risks

- **Nobody saw real Office open a changed file.** It is not on this computer. The files in the tests are invented, or made by other programs. Piece 3 must not offer changes before that was tried.
- **Our readers refuse a real file that is fine.** It then stays a download, as today. The reason is on the card.
- **Memory.** The text of a large workbook is held whole. The limits keep it bounded.
