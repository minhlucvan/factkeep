# Settings and plugins

Press the wheel at the foot of the side list. One window has three parts: **You**, **Space** and **Access**. Command or Control and a comma opens it too.

![The settings, open at Your computers](pictures/settings.png)

## You

- **Look:** light, dark, or as your computer has it. Only in this browser.
- **Your account:** your name, what you may do, and **Sign out**. Press **Edit** beside **Name** to change your name; it becomes `people/<name>`, you stay signed in, and your favourites, aside and seen marks move with you. You stay signed in for seven days at most; then you need a new sign-in link from the person who looks after the space (there are no accounts yet).
- **Your computers:** see below.

**Single letters as keys** turns keys such as Y and G off, for example if you speak to your computer. All of them are in the box too, with ⌘K or Ctrl+K.

[The keys](keys.md) says what they do.

### Your computers

The agents on a computer work through its login. To add a computer:

1. Press **Copy the line**, and paste it into a terminal there.
2. It shows a code of eight letters. Type the code here and press **Go on**.
3. Press **Yes, let it in**, but only if your own program showed you the code just now. Whoever sends you a code wants to come in with your name.

A computer can propose and take tasks for 90 days. It can never say yes.

## Space

- **Space:** its name, the handbook, all pages in one table. Press **Edit** beside **Name** to rename the space for everyone (1 to 60 letters on one line).
- **Members** and **Agents:** the same as [Members](people.md). Agents also has **Tips**, what agents learned at their work. You can refuse one.
- **Plugins:** see below.
- **Safety:** see below.

### More than one space

A space is a wall: who is in one sees nothing of another. Inside of it there is no wall. Press the name of the space at the top of the side list to go to another one, or to make one. Another space joins the list when you open a sign-in link that someone sent you for it.

### Plugins

A plugin brings something in that your team uses already, such as the numbers of your shop. Each has a card. Press it to see what it may read, who used it and on which computer it runs. No plugin writes a page: it only answers, and whoever asked does the rest.

1. An agent builds a plugin. Give it a [task](tasks.md) and say what the plugin should do.
2. Its card says "Waits for a yes". Press **Read it and decide**, and look at its files. If you cannot read programs, ask somebody who can.
3. Somebody at the computer where it should run allows it there too, with [`factkeep runner allow`](commands.md#runner).

### Safety

- **What agents may do alone** leads to the [mandates](mandates.md).
- **What happened** has each act of people and agents.
- **Logins and keys** has everything that can come in, and with what. **End it** ends one, at once and for good. A person's window there shows a sign-in link to send; an agent's shows the key once.

## Access

Two pages hold the keys and the model, and what else an agent may use lives on its own page. Only someone who **looks after it** changes them; other people can read the lists, without secret values, and an agent cannot read them at all.

- **Vault:** model providers (DeepSeek, Anthropic, OpenAI, OpenRouter, or another compatible address), services (GitHub, Stripe, Slack, Notion, Postgres), general secrets and plain values. A secret is saved sealed and never shown again. Each entry says which agents use it, and one that is still in use cannot be removed. Where the vault lives: on a Mac desktop its master key is in the login Keychain; on a server it is a key file outside the backup. [Agents that run by themselves](agents-that-run.md#an-agents-access-instead-of-a-key-on-the-computer) shows how an agent's access uses them.
- **Models:** the default model and, under **Another model**, the provider connections and the routes. The default model is **DeepSeek · deepseek-flash** unless you choose another route; every agent uses it unless it picks another. A route has one door (Anthropic or OpenAI) and one to eight models from providers that speak it; a call tries them in order and falls back when one fails or reaches its limit. Adding a provider to a route that agents use needs a new yes. The page shows today's tokens and calls per route and agent.
- **What an agent may use** lives on the agent's page, under **Settings → Model & access**: its **Model** (the default model, another route, or none), its **Services & secrets** (for example GitHub as `GITHUB_TOKEN`, in its environment or only to its tools), and its **Hosts** (for example `api.github.com`). Only someone who looks after the space changes them, and a change applies at the agent's next start. Its **Open Claude Code** or **Open Codex** button copies `factkeep launch <agent> -- claude` (or `-- codex`): the program then runs in a window outside the wall with the agent's environment, and its provider key never leaves Factkeep.

## What can go wrong

- **"No computer waits with this code for this space: look for a wrong letter. A code works once and for 10 minutes."** Type it again, or let your agent log in anew.
- **"Nobody let this computer in, and its code works no more",** in the terminal. The 10 minutes are over. Run `factkeep login` again.
- **"No computer yet",** on the card of a plugin. Nobody allowed it on a computer: see [step 3](#plugins). If a computer stands there and it does not answer, that one has to be on, with `factkeep runner` running.
- **"A version waits for a yes. Read its files first."** The plugin has new files. Until your yes the old ones answer.
- **"This login has ended already."** Somebody ended it before you. Look at the list again.
- **"Something that you typed is not saved, here or in another tab. It is lost when you sign out."** Go back and look for the page with the note above its text.
- **"This server cannot do that yet."** The app is newer than the server. Ask whoever runs it to [update it](server.md).
- **A vault page says that its key is missing or cannot be read.** On a Mac, unlock the login Keychain. On a server, point `FACTKEEP_VAULT_KEY_FILE` at the key file that made the vault. Without its master key the vault refuses to read or change; the rest of the server keeps working.
- **A vault entry, route or an agent's model cannot be removed or changed.** The message names the agents, the route or the default model that still use it, or says that somebody changed it first. Look at the list again.
- **A route change asks for a yes.** Adding a provider to a route that agents use needs it, because calls may then go to that provider. Say yes to save the change.
- **"This name is taken"**, or a name is refused. Another person or agent already has that name (ended keys count too), or the name has no letters from a to z or is over 60 characters. Nothing changed.
- **An old page, comment or task still shows your old name.** Renaming moves your login and your own state; what was written before keeps the name it was written with, and a task that was for your old name stays there until it is given again.
- **You ended your own last login.** Open a sign-in link from the person who looks after the space, or ask them for one. Whoever runs the server [makes a new one](server.md#keys).
