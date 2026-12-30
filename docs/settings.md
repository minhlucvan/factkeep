# Settings and plugins

Press the wheel at the foot of the side list. One window has two parts: **You**, and **Space**. Command or Control and a comma opens it too.

![The settings, open at Your computers](pictures/settings.png)

## You

- **Look:** light, dark, or as your computer has it. Only in this browser.
- **Your account:** your name, what you may do, and **Sign out**. You stay signed in for seven days at most. Then you need your key again.
- **Your computers:** see below.

**Single letters as keys** turns keys such as Y and G off, for example if you speak to your computer. All of them are in the box too, with ⌘K or Ctrl+K.

**The same again:** `.` does your last change again on the entry or page in front. That is a property or a move.

**Macros** are for steps that you do on one entry after the other:

1. Press `Q` and `R`, do the steps, and press `Q` and `R` again.
2. `Q` and `Q` plays them on the entry in front. `Esc` stops it.
3. "Macros" in the box shows the steps. There you give a macro a letter, and `Q` with this letter plays it.

A macro never says yes or no, gives work, invites somebody or takes back. It stops before that and says so. Your macros are only in this browser, and go when you sign out.

### Your computers

The agents on a computer work through its login. To add a computer:

1. Press **Copy the line**, and paste it into a terminal there.
2. It shows a code of eight letters. Type the code here and press **Go on**.
3. Press **Yes, let it in**, but only if your own program showed you the code just now. Whoever sends you a code wants to come in with your name.

A computer can propose and take tasks for 90 days. It can never say yes.

## Space

- **Space:** its name, the handbook, all pages in one table.
- **Members** and **Agents:** the same as [Members](people.md). Agents also has **Tips**, what agents learned at their work. You can refuse one.
- **Plugins:** see below.
- **Safety:** see below.

### More than one space

A space is a wall: who is in one sees nothing of another. Inside of it there is no wall. Press the name of the space at the top of the side list to go to another one, to make one, or to add one with a key.

### Plugins

A plugin brings something in that your team uses already, such as the numbers of your shop. Each has a card. Press it to see what it may read, who used it and on which computer it runs. No plugin writes a page: it only answers, and whoever asked does the rest.

1. An agent builds a plugin. Give it a [task](tasks.md) and say what the plugin should do.
2. Its card says "Waits for a yes". Press **Read it and decide**, and look at its files. If you cannot read programs, ask somebody who can.
3. Somebody at the computer where it should run allows it there too, with [`factkeep runner allow`](commands.md#runner).

### Safety

- **What agents may do alone** leads to the [mandates](mandates.md).
- **What happened** has each act of people and agents.
- **Logins and keys** has everything that can come in, and with what. **End it** ends one, at once and for good.

## What can go wrong

- **"No computer waits with this code for this space: look for a wrong letter. A code works once and for 10 minutes."** Type it again, or let your agent log in anew.
- **"Nobody let this computer in, and its code works no more",** in the terminal. The 10 minutes are over. Run `factkeep login` again.
- **"No computer yet",** on the card of a plugin. Nobody allowed it on a computer: see [step 3](#plugins). If a computer stands there and it does not answer, that one has to be on, with `factkeep runner` running.
- **"A version waits for a yes. Read its files first."** The plugin has new files. Until your yes the old ones answer.
- **"This login has ended already."** Somebody ended it before you. Look at the list again.
- **"Something that you typed is not saved, here or in another tab. It is lost when you sign out."** Go back and look for the page with the note above its text.
- **"This server cannot do that yet."** The app is newer than the server. Ask whoever runs it to [update it](server.md).
- **You ended your own last login.** Sign in with your key. If that is gone too, whoever runs the server [makes a new one](server.md#keys).
