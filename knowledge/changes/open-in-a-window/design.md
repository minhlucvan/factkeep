# Design

## What makes such an app slow

### What others say

| Finding | Source | How sure |
| --- | --- | --- |
| Notion's desktop app is an Electron app | [a post that quotes MacRumors](https://mjtsai.com/blog/2026/06/12/rewriting-notion-in-swiftui/) | Good, second-hand |
| In 2021 Notion moved its desktop cache to SQLite, split its scripts and cached more. Loading and moving between pages got 50% faster, all together | [Notion](https://www.notion.com/blog/faster-page-load-navigation) | First-hand, no milliseconds |
| In the browser, a cache on the disk made moving between pages 20% faster, and 28 to 33% in countries far away. The first load did not gain, because starting the scripts takes that time | [Notion](https://www.notion.com/blog/how-we-sped-up-notion-in-the-browser-with-wasm-sqlite) | First-hand |
| On slow disks the cache lost to the network, so Notion asks both and takes the first | The same | First-hand |
| Big tables, many properties and formulas are the usual complaint | [A guide](https://www.nuclino.com/articles/notion-slow), by a competitor | Weak |
| Notion moves its interface to SwiftUI, for speed | [Michael Tsai, quoting MacRumors on Apple](https://mjtsai.com/blog/2026/06/12/rewriting-notion-in-swiftui/) | Second-hand. No numbers, and not said which parts |

So Notion's own gains came from **data near the person and less to start**, while the shell stayed Electron. We found no measured share of the shell in its slowness, and no good count of how many people complain.

### What we measured

On 29 December 2026: Apple M4, 16 GB, macOS 27.0.1, a screen with 60 Hz, a release build of 0.2.0. "Mac" is a bare window with the web view of the system, as Tauri uses it. "Chrome" is Chrome without a window, in the place of Electron. Both ran the same script against the same server, in turns. Other programs were running.

| Milliseconds, the middle | Mac | Chrome |
| --- | --- | --- |
| From starting the program to a usable list, 5,000 pages (5 runs) | 377 | 490 |
| Open a page for the first time | 39 | 38 |
| Open it again | 9 | 7 |
| Open the table of 5,000 pages | 74 | 46 |
| Open a page with 1,000 paragraphs (2 runs) | 78 and 83 | 49 and 51 |
| One letter typed in that page, until the script is done (2 runs) | 9 and 10 | 5 |
| **Server 100 ms away: open a page for the first time** (2 runs) | **149 to 173** | **131 to 188** |
| Server 100 ms away: open it again | 8 to 14 | 6 to 21 |
| Server 100 ms away: the very first start, nothing kept (2 runs) | 1,874 and 1,904 | 1,992 and 2,154 |
| Memory, all processes, 10 seconds after the work (1 run) | 297 MB | 342 MB |
| Memory, right after opening 16 pages and the table (5 runs) | 465 MB | 376 MB |

The server itself used 32 MB and started in 23 ms.

- **Distance costs far more than the window:** about 120 ms for each new page, and about 1.5 s for the very first start.
- **The Mac's web view does not save memory for sure.** It was lower after a rest and higher during work. Others found both too: [109 MB against 128 MB](https://betterstack.com/community/guides/scaling-nodejs/tauri-vs-electron-vs-deno-vs-electrobun/) for one app, and [more than Electron](https://github.com/tauri-apps/tauri/issues/5889) for heavy pages in 2022.
- **It is slower with big pages,** by a half or more, and still below 100 ms.
- No rule of ours for scripts was broken in it, and saving, locks and channels are there. Before this, nobody had tried the app in Safari's engine.

The packed app and longer runs are in [verification](verification.md).

**Not measured:** Notion itself, real Electron, scrolling, long sessions, a real key press until the screen shows it, a screen with 120 Hz, Windows and Linux.

## The choice

| | Speed for us | To download | Work | Risk |
| --- | --- | --- | --- | --- |
| **Tauri 2** | As fast | Our program, about 21 MB packed, and a small shell | Small. It is Rust, as we are | Safari's engine differs from Chrome's |
| Electron | As fast, faster with big pages | The same and a whole Chromium. One test app: 323 MB against 57 MB installed | Small, and Node comes in | We must ship each security repair of Chromium |
| Pages drawn by the system | Perhaps the best | Smallest | All pages again, for each system, and the editor | Two apps that drift apart. Notion can pay for that, we cannot |
| Install from the browser | As fast | Nothing | Almost none | It cannot start the server, which is the point |

**Tauri 2.** Not because it is faster or lighter: our numbers do not show that. It wins because the download is small, macOS repairs the engine, and it adds no second language.

**What would reverse it:** the trial fails, or Windows or Linux need so many exceptions that one engine everywhere is cheaper. Then the same pages and the same server go into Electron. Only `desktop/` is thrown away.

## How it is built

```mermaid
flowchart LR
  window["Window: the web view of the system"] -->|"HTTP, as a browser"| server
  agents["Agents: Claude Code, Codex"] -->|"HTTP, with their keys"| server
  shell["Shell: Tauri"] -->|starts, watches, stops| server["factkeep server, inside the app"]
  shell --> window
  window -->|another address| team["Server of a team"]
```

- **Two processes.** The shell starts the `factkeep` that is packed into the app. If the window crashes, agents go on. Rejected: the server inside the shell. It saves one process and lets one fault stop both.
- **The window loads the pages from the server,** as a browser does. So the cookie, the origin check and the rules for scripts stay as they are. Rejected: packing the pages into the shell. Then an app and a server of two versions meet.
- **A page gets no right over the computer.** Tauri [gives its commands only to its own pages](https://v2.tauri.app/security/capabilities/) unless a setting says otherwise, and we set none for any address. Keys, notices and the choice of a folder are in the shell. The shell hears what is new from the server, over the line for news.
- **Other addresses open in the browser.** The window goes only to the own server and to servers that the person added.
- **Signing in:** the shell asks `factkeep server window FOLDER` for a code, sends it to `/sign-in` and gives the window the cookie. The code works once, for a minute, and never behind a proxy. The server forgets logins when it starts again, so the shell asks for a new code each time, also after a long rest. It needs no key, and none lies in a file. It signs in whoever made the first space there, to the spaces that they made. Whoever can write in that folder can make keys anyway, so the code gives them nothing new. Rejected: an address that the window opens, because the engine may hold back the cookie of a page that another scheme opened, and an address stands in more places.
- **The port stays the same** after the first start, because agents know it. If another program has it, the app says which port and what to do, and does not move silently.
- **One app at a time.** A second start brings the first window. If a server already runs on that folder, the app uses it and does not stop it later. It finds that server by the lock of the folder, in which the server writes its process and its address. One that the app itself left behind after a fault is stopped at the next quit.
- **Data:** in the usual folder of the system for apps. The person's notes stay where they are.

## Limits for speed

Measured in the app itself, on one named computer, with 5,000 pages and the server inside. Raising one needs the owner, as with the size of the first load.

| | Limit, the middle | Now |
| --- | --- | --- |
| From the start to a usable list | 1,000 ms | 377 |
| Open a page for the first time | 100 ms | 39 |
| Open it again | 32 ms | 9 |
| A page with 1,000 paragraphs | 150 ms | 78 and 83 |
| One letter in that page | 16 ms | 9 and 10 |
| Memory after a rest, with the server | 400 MB | about 330 |

It is a command and no limit in CI, because shared computers are too noisy: see `measure-every-step`.

## A server far away

The app helps the owner of a folder at once, since the server is on the same computer. **A team with a server far away gains little from a window.** For them, in this order:

1. **Ask before the click.** When the pointer rests on a link, ask for that page. Small, and it also helps in a browser. It must not count as having looked at the page.
2. **Fewer ways to the server at the first start.** Look at which requests wait for each other.
3. **A copy on the own disk.** The window reads from it, and changes go to the server. `factkeep edge` already copies a part of a server, with every version, and could be the base. **It needs a decision of the owner:** today no page may be left on a computer after access ends, and a copy would be. It gets a plan of its own.

## Risks

- [Safari's engine draws or behaves in another way] → the walks of the app run in it before anyone gets the app. Today they run only in Chrome
- [At most 60 pictures a second on a 120 Hz screen] → [an open report](https://github.com/wailsapp/wails/issues/6056) says so for macOS 26, and the way around uses a private part of the system. We accept 60
- [Safari's engine refuses more than 100 changes of the history in 10 seconds, and then our page goes blank] → found by the trial. People in Safari should have it today. It is mended before anything else of part 2
- [Tab skips buttons on a Mac with its first settings] → the app sets that for itself
- [Agents lose the server when a person quits] → the question before quitting. Starting with the computer is a choice, and off
- [An older macOS has an older engine] → the app names the oldest macOS that was tried, and refuses to install below it
- [The first build needs much disk] → builds stop at 3 GB free. The folder of the build is thrown away after the trial
