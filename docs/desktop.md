# The desktop app

Open Factkeep like any other program on your Mac. The app has the server inside, so you need no terminal, no address and no key.

**There is no download yet.** You build it from this repository, for your own computer. Only macOS is tried.

```bash
cargo build --release --locked --package factkeep
```

```bash
desktop/pack.sh target/release/factkeep
```

The second command prints where the app is. The first build takes some minutes and about 3 GB of disk.

## The first start

1. Choose the folder that you and your agents work in. It gives your space its name.
2. Write your name, and make the space.
3. Go on with the steps on the page. **Your files do not come in by themselves:** an agent looks through the folder and suggests what may come in, and you say yes. [A folder in step](folder.md) says how.

Choose **Cancel** if you have no folder yet, and write the name of the space yourself.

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

- Update itself, or be given to others: it is signed for your computer only.
- Open the server of a team that runs elsewhere. Use your browser for that.
- Come to the front with a key from any program.
