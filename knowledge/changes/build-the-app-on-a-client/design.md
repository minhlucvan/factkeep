# Design

The owner accepted the architecture on 27 December 2026. This page settles what it left open. **The look is the approved prototype, and only the owner calls a difference fine.**

## The trial, step 0

One menu, one search box with a list, and one page in the editor, built with the packages of [packages.md](packages.md). A Rust test serves it with the headers of `crates/review/src/api.rs` as they are, so nobody copies them. No person of a team ever gets it.

What was found by reading the source of the packages, before any trial:

| What | Where | What we do |
| --- | --- | --- |
| **ProseMirror makes a rule of its own, `ProseMirrorClipboard`, to turn pasted HTML into elements.** Our header has `trusted-types 'none'`, so pasting would throw an error. Its rule lets every text through | `prosemirror-view`, `clipboard.ts` | We take `paste` and `drop` before ProseMirror does. See "Pasting" |
| Tiptap writes a `<style>` element | `core`, `createStyleTag.ts` | Turn it off with `injectCSS: false`. Its few lines go into our style file |
| Tiptap reads a text as HTML if it is given one | `core`, `elementFromString.ts` | Give it the JSON of the server, never a text |
| Base UI writes `<style>` for some lists and scroll areas | its page on content policies | Its own switch, `disableStyleElements` |
| React uses `innerHTML` only for a script or if one asks for it | `react-dom`, two places | The check refuses both in `web/` |

Tried in Chrome under our own headers, without any package: the browser refuses the rule that ProseMirror makes, reading HTML with `DOMParser`, and a shared worker. It allows setting styles one by one, a lock and a `BroadcastChannel`. The tests are in `crates/cli/tests/server/walk/trial.rs`.

### What makes it fail

| Asked | It fails if | Then |
| --- | --- | --- |
| Safety | the browser reports one broken rule, in any step below, that no setting of the package ends | That part goes, and never the rule |
| Keys | one thing cannot be reached, chosen or left, or the keyboard is lost after closing | Menu or search box: what the browser has (`popover`, `dialog`), with our own keys. Then React Aria |
| Screen reader | a person who listens cannot say what is open, what is chosen, or that a text can be written in. **Not tried.** It is an open condition before the first release, see task 3.5 | The same |
| Bytes | one page of the set is sent with a part that nobody touched | First our own piece between server and editor. If ProseMirror itself changes the parts: ProseMirror without Tiptap does not help, so one part at a time is written in a plain box with its Markdown |
| Letters from several keys | "đường" by an input method in Chrome loses or doubles a letter | Look for the cause in our own code. If it is in the editor: as above |
| Tiptap | it needs a second setting that weakens something, or hides what a part was | ProseMirror alone. All its packages are in the list already |
| React | it breaks a safety rule with these parts | Preact 11 and parts of our own. `client` and `views` stay as they are |
| Size | the first load is more than 200 kB, or the editor more than 160 kB, packed | Find what is heavy. If it is a package, the owner hears the number and decides |
| Same result | two builds in two folders differ | Another builder, esbuild |

**The set for bytes** is every text that the tests of `crates/core/src/editing` open, the invented company in the repository, and pages with Windows line ends, no last line end, tabs, nested lists, HTML and broken front matter.

**What a trial here cannot say:** any screen reader, Safari, Firefox and a phone. **Nobody has tried one of them.** Someone who knows a screen reader does it before the first release, and Safari is tried then too. The pages do not wait for it, because the parts of Base UI can be exchanged one by one. Whether Linux builds the same bytes is known at the first run of CI.

## The folders

```text
web/
  client/   asks, hears, remembers. No package at all
  views/    questions, conditions, order, groups, the address of a view
  design/   tokens, themes and parts. React and Base UI
  app/      frame/ page/ folder/ today/ journal/ tasks/ people/ agents/ start/ review/
  sample/   each part beside its picture of the prototype. Never in the program
  packages.json   what may be used, its licence and why
crates/review/built/   the built files, in the repository
```

| Folder | May use of ours | May use of others |
| --- | --- | --- |
| `client` | nothing | nothing |
| `views` | `client/shapes` | nothing |
| `design` | nothing | react, react-dom, @base-ui/react |
| `app` | all three | react, react-dom. Only `app/page/editor` uses @tiptap |

- **The check stands in `xtask/src/web.rs`** and reads the files as text, comments too: a check that knows what a comment is can be fooled about where one ends. It runs without Node, so also in the tests on Windows.
- **Two files have a right that no other has:** `client/wire.ts` asks the server, and `client/kept.ts` keeps choices in the browser. TypeScript helps: `views` is compiled without the words of a browser, so a page or an element does not exist there.
- **The server picks, sorts and counts the rows of a view, and `views` does not do it again.** A long list is never whole in the browser, and two answers to one question could differ. `views` builds the question, holds its limits, writes it into the address and reads it from there, and says what is gone. If a person changes the property that makes the groups, the page goes into its new group at once, at the top. The rest comes with the answer.
- **What stands twice is held by one file.** `views/cases.json` is read by the tests of `views` and by those of `crates/core`.
- **One package and not four.** Nobody else uses `client` yet. When a second program does, the folder becomes a package as it is.
- **Shapes** in `client/shapes` are made from the Rust types by `describe-one-interface`. Until then they are written by hand for the few answers in use, and a Rust test compares each with a real answer.
- **All asking is in `client/wire.ts`.** It speaks to `/api` and `/v1` as they are now. When the described `/v1` is there, only this file changes.

## What the browser remembers

```ts
page.read(id)                        // { value, version, at, state: "fresh" | "asking" | "gone" }
page.watch(id, () => { … })          // called when it changes. React uses it through one hook
acts.send({ kind: "set", id, saw, field, value })   // gives a number. Shown at once
acts.waiting                         // sent, waits, lost, clash, refused
words.at(id, "question")             // what someone typed and did not send
```

| Kind | How it behaves |
| --- | --- |
| **Records** | One entry for each page and version. A version never changes. "Which is newest" is a separate pointer and moves only to a later commit |
| **Answers to questions** (lists, Today, search) | Kept with the question and the commit. News makes them old. Those in sight are asked again, at most one at a time for each question. The others are forgotten |
| **Acts on their way** | One at a time for each page, others wait behind it. What is shown is the record with the acts on top. An act leaves when the record has reached its commit |
| **No answer** | The same number is sent again, after 1, 2, 4 and then every 15 seconds |
| **Conflict** | The act stays with both texts. Choosing makes a new act that names the newer version |
| **Never shown early** | yes, no, "Still right", rights, letting in, keys, trash and back |
| **Typed words** | By page and box. They leave when sent, thrown away, or when access ends |

- **No ready library.** TanStack DB is the nearest, its version 1 is not out yet, and it brings a database that we do not need without offline work. Reversed when work without a connection is wanted.
- **Kept for how long:** what is in sight, and the last 200 pages.
- **The five places that remember today** (`drafts`, `known`, `now`, `begin`, `ownIsOpen`) go into words or into the part that shows them. `DATA-AND-DRAWING-WORKSPACE.md` and `look-pages/DATA.md` in the shared notes say for each function which side it belongs to.

### News

- **Our server speaks HTTP/1.1, and a browser opens at most six connections to one address.** With one open line for each tab, the seventh tab would stand still. So one line for each browser is a must.
- With TLS or on `localhost`, one tab holds a lock of the browser and the line, and tells the others over a `BroadcastChannel`. If it closes, another takes over. The line tells of all spaces of the browser, so tabs of different spaces share it.
- Without TLS there is no such lock. Then only the tab in sight has a line, and a tab that comes into sight asks for what it missed.
- A shared worker is not possible: our header refuses the address of its script.
- **We read the line with `fetch` and not with `EventSource`.** That one cannot go on from the mark of another tab, and does not say why the server refused.
- The first word must come within 5 seconds. Otherwise, or if too many lines are open, the tab asks `/v1/ask/news` and waits 8 seconds each time. After about a minute without news it tries the line again.
- The line says something at least every 8 seconds, and may be 5 seconds late. After 13 seconds of silence it is closed. So a line that is held back is noticed within 20 seconds.
- **A mark counts only when the next message or a beat comes.** All events of one message have the same mark, and the line can break between two of them.
- After a new start of the server, the answers in sight are asked again and stay until the new ones are here. They are forgotten only if the server stands at an earlier commit than before. Whoever types keeps the words.
- **The server forgets the logins when it starts again.** So the app goes on by itself after the person signed in again, and not before.
- However much is written, a tab asks again at most once a second.
- Each tab knows by itself up to where it heard. If a word between two tabs is lost, or the tab that asks is stopped, the others ask for what they missed.
- **Today's answers do not say at which commit they stand.** `wire` gives each the newest commit that was known before it was asked, so it stands there or later. After a save it asks where the space stands, which is one more question for each save until `describe-one-interface` brings the commit.
- **Within one page, the number of the version decides what is newer,** and the commit only for a page that is gone.

### When access ends

| What happened | The browser |
| --- | --- |
| Signs out | Asks if something is not saved. Then all tabs forget everything |
| No longer in the space | All tabs forget that space and say how many changes were not saved |
| The login ended | Covers the page and keeps the typed words. The same person goes on, another one finds nothing |

## The editor

- **One drawing for reading and writing.** The same editor shows the page to someone who may only read, with writing off. So nobody says yes to something that was drawn in another way than it is edited. Rejected: a second drawing for reading. It loads faster and would differ one day.
- If the file of the editor does not come, a plain drawing shows the parts, with a line that says so. It is the way back and not the usual way.
- **The server owns the bytes**, as `from_editor` does today: each part is `{"same": 3}` or what stands there now. The editor carries the number with each part through every change, and compares with what it was given. It never writes Markdown.
- **Saving:** one second after the last key, and at once when the person leaves the page. Never while a letter is being put together.
- **Pasting:** our own form for what was copied in the app, checked against the parts that we know. Otherwise the plain words of the clipboard, in their paragraphs. Tabs and lines from a spreadsheet become a table.

### Where one may comment

Today `offer` in `yes.js` looks for the classes `look-again`, `changed-fields`, `yes-line` and `hidden-notes`, and offers a comment everywhere else. With another class it would offer one in the wrong place, in silence. Now it is the other way round:

```ts
type Part = { number: number; kind: PartKind; words: string; comment: boolean };
type Place = { page: Id; version: number; part: number; words: string; before: string };
```

`comment` is true only for parts of the stored text. The selection is read from the document of the editor, and not from the elements on the screen. What the app says itself is not in that document. The same for names: that a press shows the name for programs is a value, and no longer the class `exact`.

`#main`, `#text` and `#yes` stay, because links and the keyboard go there.

## Themes

`{ "v": 1, "name": "Harbor", "accent": "oklch(0.55 0.12 230)", "neutral": "cool", "contrast": "normal" }`

- `design/theme.ts` works out 9 colours, each for light and for dark, and moves the lightness until the contrast is right. Without a theme nothing is worked out: the approved colours stand in `design/base.css`. They are set one by one on the page, which our rules allow.
- Without a theme the values are those of `app.css` in the prototype.
- **The team's theme** belongs to the space, and who manages the space sets it. An agent can propose one. **A person's own choice** stays in that browser in this version, so nothing new is stored on the server for it.
- The colors of signs and choices are not part of a theme. No theme can use red for something that is no warning.

## Replacing the pages

`crates/server/src/web.rs` gets one list of addresses that the new app answers. Taking a page back is one line. A press on a link to the other app loads the page anew, and the client waits for what is on its way first.

| Group | Pages | Why there |
| --- | --- | --- |
| 1 | The frame (side, bar, search), the page of the space, and People and agents | The space is what a person sees first, and its look is what the owner missed. People and agents has everything once: a list, a right that is changed, news. **app-design judges the pictures, then the owner looks, before more is built** |
| 2 | Today, the journal | They read much and write little |
| 3 | Tasks, a task, New task, an agent, Start | Forms, codes and long waits |
| 4 | A page with its yes, questions, history and the editor. Folders with their views, the trash | One address `/pages/…` is a page or a folder, so they change together |
| 5 | `/w/…`, tips, plugins, activity, keys | What is left of the server's old app |
| 6 | The local app of `factkeep review` | Then the old files go |

- **Each group is one merge,** and works by itself. `add-past-views` never has a page that is half done.
- **The parts and the frame that are being made now with `h`** give their measures, colors, signs and words. Their code is written again.
- **From the old app come data and words, and no code that draws:** the signs, tones and place looks of `signs.js`, the colors and measures of `:root` in `app.css` and of `pages.css`, the words for places, people and fields, and those for times.
- **A link between the two apps loads the page anew.** The sign-in stays, because `client/kept.ts` reads the entry that the old app wrote. The space comes only from the address, `/s/<space>`. Typed words that were not sent are asked about before leaving, and never kept in the browser. Open folders and the place in the page are lost on that way.
- **A page to read does not come earlier than its editor,** although most links lead to one. The old page can already be written in, so a new one that only reads would take something away.
- Lessons of the old app: one store by key instead of the same list asked for three times, titles together with the answer and not after the drawing, what is open and where one is as state, and a style of its own for each part, with none for bare `a`, `dl` or `th`.
- The page to sign in is drawn by the server and needs no script. It stays, with the new colors.

## The walks

All 30 stay and ask for the same. They run against whichever app has the address.

- **`type` in `walk.js` has to change once.** It sets `box.value`, and React does not notice that. It must set the value in the way of the browser itself. What is asked stays the same.
- **Some still look for a class,** mostly `collection`, `pages`, `faces`, `agent`, `calm`, and `together` for `/w/`. Whoever builds the group first lets its walks look for names, labels and words, on the old page, with faults put in on purpose as before. Only then the page is replaced.
- **`look`** asks for one width, title and size on each page. It stays, and pictures beside the prototype come with it.
- Walks for what is new: two tabs, a line that is cut, the editor with keys, pasting.

## Building

- **`cargo xtask app`** runs the type check, the tests and Vite, and writes `crates/review/built/`: the files with a mark of their content in the name, a list for Rust, and the licences. `crates/review` includes them, so the server and the local app send the same.
- **The gate builds into a folder below `target/`** and compares. It needs `pnpm install`, as the specs do today. The tests on Windows and a release need no Node.
- **Conflicts:** whoever merges builds again. A built file is never mended by hand, and `.gitattributes` says that it is no text to compare.
- **For work:** Vite on its own port passes data on to a running server. It has weaker rules for styles, so a walk never runs against it.
- **Headers:** files with a mark in their name may be kept for a year. The page and all data stay `no-store` until `save-the-index` brings "is this still right?".
- Rejected: building at `cargo build`, because then everyone needs Node. Rejected: the built files only in a release, because then a copy of the repository has no app.

## The budget

| | Today | Budget, packed with gzip |
| --- | --- | --- |
| First page without the editor | 118 kB if it were packed. Sent as 375 kB in 15 files, each time | 200 kB, once for each version |
| The editor | none | 160 kB, only for a page |
| Before a page can be read | 15 files, then its data | The page has the address of its files and asks for its data at the same time |

The numbers for today are measured. The trial measured 125 kB for React, a menu and a search box, and 93 kB for the editor. That leaves 75 kB for `client`, `views` and the first pages, and the budget stays. The server sends packed files if the browser takes them. `measure-every-step` measures the time.

## Risks

- [The app loads more than today] → it is kept by the browser, and the editor comes apart
- [Two apps at the same time cost work twice] → the old one only gets repairs, and group 1 to 6 follow without a pause
- [Many packages for builders] → a fixed list, seven days, no scripts. Nothing of them reaches the program unseen, because built files are compared
- [A package for builders is needed on Linux and Windows, and nobody has allowed its files yet] → they are in the lock and marked. The first build in CI waits for the owner
- [Our own store has faults] → it is tested without a browser, with answers in every order that chance gives, and with lost answers
- [Built files make the repository grow] → about 1 MB before packing for each build that is committed. If that hurts, the branches leave them out and only the merge has them

## For the owner

1. The 72 packages of the trial: allowed on 27 December 2026.
2. **Is it right that pasting from other programs keeps the words and drops the form?** The trial does so. The owner was told and can still change it. Keeping bold, links and lists would mean one exception to a safety rule that we promised to leave strict.
3. **Is it right that unsaved words are lost if the browser crashes?** The same. No page may be on the disk of a shared computer. A page saves one second after the last key, so it is mostly half-written questions.
4. **Who listens before the first release?** Someone who knows a screen reader. The owner does not do it, and nobody has done it so far.
