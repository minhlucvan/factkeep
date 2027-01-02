# The desktop app

Open Factkeep like any other program on your Mac. The app is free and needs no account, sign-in or key. It has the server inside, so you need no terminal, no address and no key. There is no login screen yet; when accounts and cloud arrive, signing in will be optional — the local desktop stays free and account-free, and those who choose to log in will use a normal account (an email one-time link or passcode, or a passkey), never a key.

Agents in the app are one click: **Start** on an agent's page prepares a built-in agent's runner for you and asks only for a DeepSeek key if none is saved; a Claude agent's **Open Claude Code** opens the program with the prompt. No terminal, Mac chooser or code stands in the way.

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

A new space also comes with a **Company** section at the side and a **Handbook** of starter pages: **About the company**, **Products and services** and **How we work here**. They ask what to fill in, and invent nothing. It also starts with one page of your own, **Start here**, which asks what you want to write down first. Until you write another page, Home lists Start here under **Your pages** and the handbook under **Company**; change or remove any of them like any other page.

A space that has no page of its own but was made before this version, or was made with `factkeep server workspace add`, gets the same starter pages once, the first time you open it in the app. A space that already has a page of its own is left as it is, and a starter page you remove does not come back.

New here? **Get started** on Home offers **Take the 3-minute tour**: six steps — write a page, find anything, look back, bring in notes, ask a helper, make it yours — each with a real screen picture and a **Try it** that opens the real feature. It adds no page to your space and sends no request. Skip it whenever you like, or take it again from the quiet link below your pages on Home.

Everything else can wait until you want it: make another space in the space menu, rename this one or yourself in Settings, invite people from Settings, bring in notes as a copy (below), or keep a folder in step later ([A folder in step](folder.md)). Assistants are not part of the first day. The space lives in the data folder below; a folder that you connect stays where it is.

## Bring in notes from a folder

**Get started** on a new Home offers **Bring in notes**, an everyday Home keeps a quiet **Bring in notes from a folder** link below the pages, and **Settings → Space → Bring in notes** opens the same page. Choose a folder of Markdown notes. Factkeep shows the note names, how many notes it found and how many other files stay out. Names that may hold a private secret or other people's information start unticked; read one before you tick it. Nothing comes in until you press **Bring in N notes**.

The notes become ordinary pages under **Pages**, in a folder named after the source folder; subfolders, the Markdown text and the first heading (or file name) are kept. If the source name is taken, the new folder gets a number, such as “Tea notes 2”. No agent, key, folder rule or approval is involved.

**This brings in a copy.** The chosen folder stays where it is and is not changed, and later edits in the folder do not come across. Keeping a folder in step is a separate path ([A folder in step](folder.md)). Only `.md` and `.markdown` notes up to 2 MB each come in, up to 500 at a time; pictures, hidden files and folders, `node_modules` and larger files stay out.

## Create a space from folders and files

**Get started** on a new Home, **Settings → Space → Create a space**, the Bring in notes page and the space menu’s **New space** open one **Create a space** dialog over Home. Give the space a name, keep or change the prompt already filled in, add one or more folders and individual files under **Files and folders**, then choose **How to make it?**. Every kind of file is accepted: notes, PDFs, pictures, spreadsheets, anything.

**From a script or process.** For now the one way here is **Plain space**: **Create space** makes a new space and copies the files into it, with no task and no key. Markdown notes (`.md`, `.markdown`) become pages with their words kept and a title from their first heading or file name; every other file becomes a file page. A folder source becomes a folder of pages named after it, with its subfolders kept. The chosen files are not changed, and later edits there do not come across.

**With AI.** Choose **Built-in** or **Claude**; the prompt sits above and is never hidden. Factkeep makes the new space first, copies the files in, creates the task **Set up this space** with your prompt and the files as its inputs, and hands it over. **Built-in** starts on it at once: the click is the yes to admin's handbook, a DeepSeek key is asked for only if none is saved (one small dialog with a link to where to get it), and the desktop app prepares and starts the runner. **Claude** gets a prompt dialog with **Copy prompt** (on the desktop app Claude Code or Cowork opens with it); its task waits in **To do** for a small Claude window agent, and Claude joins and takes it. Plan first stays: the AI writes a plan, you approve it, then it builds the space.

**If a built-in agent cannot start here,** the dialog says so plainly and offers **Use Claude instead**; creating a plain space always works. No key is shown to a person, and none is in the prompt or the task. Only someone who may manage makes a space.

## Updates

Once you have the app, it updates itself. About five seconds after the window opens, and once a day while it runs, it asks the public release feed whether a newer version is out; **Check for Updates…** in the Factkeep menu (below About Factkeep) asks at once. A build that you run from a folder is not a packed app: it says that only the packed app updates itself.

A newer version shows a native dialog, **Factkeep <version> is available**, with its notes and **Update** and **Later**. **Later** downloads nothing, and the app asks again on its next start or the next day. **Update** downloads the release for this Mac's processor in the background, so you can keep working, and checks it before anything is installed: the manifest is signed with Factkeep's update key, the version is newer, the download address is a release of this repository over HTTPS, the size and SHA-256 match, the app's code signature is valid, and the app is the version that the manifest names. If any check fails, the update is refused with a native alert, **Factkeep could not update**, that says why, and the running app and your data are untouched.

When the update is installed, another dialog, **Factkeep <version> is ready**, offers **Restart Now** and **Later**. **Restart Now** stops the server the way Quit does; if an agent is at work it asks first, as Quit does, and **Cancel** leaves the old version running with the update kept for the next start. **Later** keeps the old version running; the next time you open the app, the new version starts without downloading it again. Your data folder, spaces, pages, agents, runners and settings stay as they were. The update replaces only the app bundle: if the app is somewhere that cannot be written, such as a read-only folder, it says where the app must be.

Only one check or download runs at a time: choosing **Check for Updates…** meanwhile says that it is already checking or downloading. Without a newer release, a manual check says that this is the newest version. An automatic check that cannot reach the feed says nothing and the app goes on; a manual one says why.

An update is staged in `updates/` in the data folder, in a folder named after the version, and removed once the new version starts. The previous app is kept at `updates/previous/Factkeep.app` until then. If replacing the app fails, the old app stays where it was; if the previous app cannot be put back (or a swap is interrupted), it is at `updates/previous/Factkeep.app`: move it back to the app's place, such as Applications. The manifest and its signature are `latest.json` and `latest.json.sig` of the release; a manual download of the zip still works as before.

Put the app in a real folder such as Applications: a copy run through a symlink can install an update but does not relaunch itself into the new version.

**Not signed by Apple yet.** An update is checked by Factkeep's own update key and its code signature, not by Apple: the app is not notarized, and a Mac can treat a replaced app more strictly on some versions. A first install from a browser still needs the allow step in System Settings. [Releasing](releasing.md) says how the update key is made and kept.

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

In `Library/Application Support/dev.factkeep.desktop` in your home folder. `server` in it is the folder of an ordinary server, so [a copy of it](backup.md) works in the same way. The log is `server.log`. `updates` in it holds what an update stages, and the previous app while a swap is being made; the new version removes it when it starts.

## What it cannot do yet

- Be notarized by Apple; see [Updates](#updates).
- Open the server of a team that runs elsewhere. Use your browser for that.
- Come to the front with a key from any program.