# The desktop app

Open Factkeep like any other program on your Mac. The app is free and needs no account, sign-in or key. It has the server inside, so you need no terminal, no address and no key.

A download for Apple silicon and Intel Macs comes with each release: the file for Apple silicon ends in `aarch64-apple-darwin.zip`, and the one for Intel in `x86_64-apple-darwin.zip`. Unzip it, move `Factkeep.app` to Applications, and open it. Only macOS is tried.

**The app is not signed by Apple.** macOS blocks it when a browser downloaded it, until you allow it in System Settings. The same is true of the program for the command line.

You can also build it from this repository, for your own computer:

```sh
cargo build --release --locked --package factkeep
```

```sh
desktop/pack.sh target/release/factkeep
```

The second command prints where the app is. The first build takes some minutes and about 3 GB of disk.

## The first start

Open Factkeep. It makes your first space, **My space**, and opens **Home**. No folder, name, key, terminal or agent stands in the way.

Press **Write a page** and type. It saves as you go, and its versions are kept. **Your pages** on Home lists what you wrote.

New here? **Get started** on Home offers **Take the 3-minute tour**: five short steps through writing, history and how helpers ask first. It adds no page to your space. Skip it whenever you like, or take it again from the quiet link below your pages on Home.

Everything else can wait until you want it: make another space or rename this one in the space menu, invite people from Settings, bring in notes as a copy (below), or keep a folder in step later ([A folder in step](folder.md)). Assistants are not part of the first day. The space lives in the data folder below; a folder that you connect stays where it is.

## Bring in notes from a folder

**Get started** on a new Home offers **Bring in notes**, an everyday Home keeps a quiet **Bring in notes from a folder** link below the pages, and **Settings → Space → Bring in notes** opens the same page. Choose a folder of Markdown notes. Factkeep shows the note names, how many notes it found and how many other files stay out. Names that may hold a private secret or other people's information start unticked; read one before you tick it. Nothing comes in until you press **Bring in N notes**.

The notes become ordinary pages under **Pages**, in a folder named after the source folder; subfolders, the Markdown text and the first heading (or file name) are kept. If the source name is taken, the new folder gets a number, such as “Tea notes 2”. No agent, key, folder rule or approval is involved.

**This brings in a copy.** The chosen folder stays where it is and is not changed, and later edits in the folder do not come across. Keeping a folder in step is a separate path ([A folder in step](folder.md)). Only `.md` and `.markdown` notes up to 2 MB each come in, up to 500 at a time; pictures, hidden files and folders, `node_modules` and larger files stay out.

## Create a space from folders and files

**Get started** on a new Home, **Settings → Space → Create a space**, the Bring in notes page and the space menu’s **New space** open `/create-space`. Give the space a name and add one or more folders and individual files. Every kind of file is accepted: notes, PDFs, pictures, spreadsheets and any other file. Hidden names and `node_modules` are skipped and counted.

**On your own.** **Create space** makes a new space and copies the files into it. Markdown notes (`.md`, `.markdown`) become pages with their words kept and a title from their first heading or file name; every other file becomes a file page. A folder source becomes a folder named after it with its subfolders kept; loose files stand at the top; a repeated name gets a number. The one-time key of the new space is never shown: this browser is signed in to it. The folders you chose are not changed, and later edits there do not come across.

**With an assistant.** Turn on **Start with AI**, choose an assistant of the space (admin is first), say what the space is for and what the assistant should do, and press **Start with AI**. Nothing new is made yet. Factkeep keeps the files in a hidden build area and gives the assistant a task with them as inputs; the task waits in its list under the name “Plan the new space …”. The assistant reads the files and writes a plan: what the space is for, which pages come from which files and where they go, any new pages it writes, and what stays out and why. The build page waits and then shows the plan. Press **Create the space** to make the space and write the pages, or **Ask for changes** with your words, which gives the assistant a follow-up task and waits for a new version of the plan. A plan the app cannot read says why and cannot be created. If the assistant ends the task without a plan, the page says so. Nothing is made before you approve a plan.

The new space’s home page says what it holds, and an ordinary “What this space is for” page holds your words and the assistant’s purpose. What stays out is not brought in. Only someone who may manage the space can create one; someone who may only read or write sees why, and a writer is offered Bring in notes.

**What uses AI.** Choosing an assistant and starting the task use the assistant that is already in the space: admin, a DeepAgent on this Mac, or a window agent such as Claude Code. This page adds no account, model or key. The assistant does the investigation and the plan; the app makes the space with your own rights after your yes, because only your browser can receive the new space without showing its key.

## Close it, or quit it

| You do | The window | Your agents |
| --- | --- | --- |
| Close the window, with `⌘W` | Goes. A click in the Dock brings it back as it was | Go on |
| Quit, with `⌘Q` | Goes | Cannot reach the server until you open the app again |
| Quit in the Dock | Goes | As with `⌘Q`. If one is at work, the app asks whether the server shall go on alone |

If an agent is at work, `⌘Q` names it and asks first.

While the window is closed, a notice of the Mac tells you when something waits for your yes. It names who asks, and never shows the page. The Mac asks you once whether you want such notices. A click on a notice does not open the page yet: open Factkeep and look at **Today**.

## If it does not start

- **Another program uses the port.** The app names the port. Your agents know Factkeep by it, so the app does not take another one. Quit the other program, then press **Try Again**.
- **A server runs on the folder already,** because you started it in a terminal. Then the app uses that one, and does not stop it.

## Where your data is

In `Library/Application Support/dev.factkeep.desktop` in your home folder. `server` in it is the folder of an ordinary server, so [a copy of it](backup.md) works in the same way. The log is `server.log`.

## What it cannot do yet

- Update itself. It is not signed by Apple, so when you download it macOS makes you allow it first.
- Open the server of a team that runs elsewhere. Use your browser for that.
- Come to the front with a key from any program.