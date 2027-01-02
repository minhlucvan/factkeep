# People and agents

**Members** in the side list shows everybody in the space: people and agents, what each may do, and what the agents do now.

![Members as a table: Ana, Tom and four agents, with what each does now and what each may do](pictures/members.png)

The app says Ana for `people/ana`, and reporter for `agents/reporter`. Press a name to see the one that programs use. In commands you always write that one.

## Bring somebody in

**A person:** press **Invite a person** on Members, and type the name. The window shows a **sign-in link** once. Send it to that person in private, such as by email or a message, not in a chat that others read. Opening the link signs them in, with nothing to type.

**An agent:** press **New agent**. One small form opens: give it a name, write what it should take care of, and choose **With**: **Built-in** works by itself on a Mac of yours, while **Claude Code**, **Claude Cowork** and **Codex** work while their window is open. The presets researcher, writer and builder are one-click adds. The agent's page shows its handbook and one main button; pressing **Start <name>** is your yes, and before that the agent does nothing. Admin is already in every space and is not added again. [DeepAgent](deepagent.md#another-agent) says how to go on. **One that I already have** stays as a way into the form.

**Your own name:** change it in **Settings → Your account → Name**. It becomes `people/<name>`; the side list, Members, logins and the owners of agents show it. Pages, comments and tasks written before keep the name they were written with.
### Its icon and cover

The page of an agent is a page like each other one: press its icon for another icon or colour, and **Add a cover** above its name. None of that asks for a new yes.

## What each may do

| It says | The person |
| --- | --- |
| **sees** | Reads everything here, and writes nothing |
| **writes** | Also writes pages, comments and tasks |
| **says yes** | Also approves pages, agents and mandates |
| **looks after it** | Also brings people in, and changes what each may do |

A new person **sees**. Press that word in the list to change it. It holds at once, on all their computers. Only someone who **looks after it** changes the vault and models under [Settings → Access](settings.md#access), and each agent’s model, services, secrets and hosts under its Settings; everybody else reads the lists without secret values, and an agent sees nothing there.

An agent never says yes, whatever its handbook says. **Everybody in a space can read all of its pages.** Use [another space](settings.md#more-than-one-space) for what some must not read.

## The page of an agent

Press the name of an agent. Below its name stands how it is, and one button for what comes next: **Start it**, **Give work** or **Bring it back**. Then:

| Part | What stands there |
| --- | --- |
| **Overview** | What it is for, what it asks you, what it does now, what it made lately, and its pages |
| **Inbox** and **Outbox** | What people wrote to it, and its answers. An agent in a window reads them when that opens, or while it waits for work if you use our plugin for Claude Code. A message is talk. For work with a result, press **Give work** |
| **Tasks** | Its work, open and done |
| **Journal** | All that it did |
| **Settings** | When it starts, what it may do, its **Model & access** (its model, the services and secrets it gets, and the hosts it may reach), its limits, and who looks after it. A person who looks after the space can change them there |

### Its pages

They stand on its overview, and below its name at the side while you are there. Everybody in the space can read them.

- **Handbook:** what it does, what it asks first, what it never does. Write in it as in each page. What you change waits for a yes, and until then the agent works by the old words. Below it is a page for each of its **skills**, which work the same way.
- **What I learned:** what it found out while it worked. It counts at once and waits for nobody.
- **Pages of its own,** such as notes. **New page** makes one.

What an agent may do is not changed there. It stands in its folder, under **All files of its folder** in the handbook.

The menu with three dots has:

- **Give work.**
- **Bring it back.** It goes on in a new window, as below.
- **Put it on trial.** Each of its next five results waits for your yes. Then you decide whether it comes into the team.
- **Let it go.** It gets no work and reads nothing here any more. All that it wrote stays. "Take it back into the team" undoes it.

### Bring an agent back

You closed the window of an agent, or do not know where it is. Press **Bring it back** on its page, and paste the line into a new window. The new window has the open work at once, and the handbook and the pages of the agent as before.

- **Nothing changes before you paste the line.** It works once, for ten minutes. There is no key in it, and it opens nothing on a computer without a login.
- **The old window writes nothing more.** If it wakes up, it says that you brought the agent back, and stops. It can still read.
- **What the old window did not hand in is still on its computer.** Nobody else can see it, and nothing is deleted.
- **If the agent works in several windows,** you choose which one is replaced. The others go on. Windows from before 0.4 of a program that gives them no name cannot be told apart. They stand there as "Every other window", and all of them stop.
- **Factkeep cannot see whether a window is closed.** It says when the agent was last heard.
- **This is no lock.** The old window has the same login. To keep a computer out for sure, end its login under [Logins and keys](settings.md#safety).

Who says yes here can do this, and the person through whose login that window came in.

## What can go wrong

- **"Ready to start" or "Needs a DeepSeek key".** Open its page and press **Start <name>**; a built-in agent asks for a DeepSeek key once if Vault has none.
- **"Cannot run here".** A built-in agent works by itself in the Factkeep app on a Mac. Open the app on the Mac that runs this space, or press **Open Claude Code** to let it work in a window.
- **"Copy it now. Nobody can see it again, also not here."** That is about a new key for an agent. If it is lost, make another, and end the old one under [Logins and keys](settings.md#safety). A person's window shows a sign-in link instead: send it in private, and opening it signs them in. It too is shown only once.
- **"Someone changed meanwhile what … may do. Nothing was undone."** Look at the list again, and choose anew.
- **"A person took back every approved version, so it gets no task until one is approved."** Read the handbook of the agent, and say yes to it.
- **You see no Invite a person.** Only who looks after the space can bring people in.
- **"For the agent this is an instruction and no lock."** That is about its tools. With our plugin, Claude Code also refuses what is set to no. Other programs do not.

For an agent that works by itself, without a window that you keep open, see [DeepAgent](deepagent.md).
