# The onboarding path of 0.5

**The steps a new person walks through, from a first open to a working team — for the owner to read and comment, 2 January 2027**

This is not a promise and not a guide yet. It writes down what the 0.5 program does today, step by step and as a tree, so that the owner can name what to fix. Every step has an id (`S1.3`, `S2.4`…); a comment can be "S1.3: …".

The same path with the screenshots taken on the walk, the notes beside each step and a comment box under every step is in [onboarding-ux.html](onboarding-ux.html) (its screenshots are in `onboarding-ux/`).

The owner's comments on this walk are in [onboarding-ux-comments.md](onboarding-ux-comments.md). The plan that answers them is [onboarding-fix-plan.md](onboarding-fix-plan.md), with mockups in [mockups/onboarding-fix/](mockups/onboarding-fix/index.html).

**How it was written.** On 1–2 January 2027 I made a fresh `factkeep server new /tmp/fk-walk/team` on a Mac, opened the link it printed in a new Chrome window (dark look), made the space **Larkmoor Seeds** as **Ana Lee**, and walked the first day with the mouse and keyboard. On 2 January the walk went on into settings, agents and AI in the same space, and made a second space, **Fernhill Sensors**, with AI. On 2 January I also made a third fresh server, `/tmp/fk-walk/ai/team` on port 4199, and walked what a newcomer does to get an AI agent: the space **Juniper Studio** as **Mai Tran**, from Home to New agent → marketplace → Set up researcher and Set up admin, and the DeepSeek key in Vault. That is part 4. Steps marked **seen** were looked at on that program; steps marked **code** were read from the app, specs and tests in `web/app`, `crates/` and `knowledge/`, and were not walked in this session. The counting of what is "seen" is exact; the labels in the code steps are quoted from the code.

The walk's own rough places are collected at the end, numbered `N1`–`N21`, each next to the step it belongs to; they are my notes, for the owner to keep or throw away.

## The map

```text
A person arrives
├─ A. Desktop app, first run                 (code — docs/desktop.md, first-day spec)
│   └─ makes "My space" → Home; no account, key, terminal or folder
├─ B. Browser first day: factkeep server new → the link with /begin#code   (seen)
│   └─ S1.1 Make your space ──► S1.2 "Larkmoor Seeds is ready" ──► S1.3 Home
└─ C. A blank space made before 0.5, or with `factkeep server workspace add`  (code — company-starters spec)
    └─ the first time a person opens it in the app: the three Company pages + Start here, once

Home of a new space (no page of the person's own beyond Start here)          (seen)
├─ Welcome to Factkeep · "Write anything here. It saves as you go, and every version is kept."
├─ [Write a page] ──► S1.7 first page of one's own
├─ YOUR PAGES: Start here ──► S1.4
├─ COMPANY: "Every person and helper in this space reads these; fill them in as you go."
│   ├─ About the company ──► S1.5
│   ├─ How we work here
│   └─ Products and services
└─ GET STARTED
    ├─ Take the 3-minute tour ──► S1.6 (5 steps)
    ├─ Bring in notes ──► S2.9
    └─ Create a space ──► S2.10 (S2.11 with AI)

Side list (personal space)                                                      (seen)
├─ Larkmoor Seeds (space menu) ──► S2.8
├─ Search ⌘K ──► S2.4
├─ New page
├─ Home · Today (S2.2) · Graph (S2.3)
├─ Pages: Start here, Spring seed list, …
├─ Company: Handbook, Policies, Mandates, Kinds, [Views, Skills]
├─ Trash
└─ Ana Lee ──► S2.7 (Settings: Look / Your account / Your computers · Space / Members / Agents / Plugins / Safety · Access: Vault / Models / Profiles)

The first page written
└─ Home changes (seen): "Good morning, Ana Lee" · "Pick up where you left off, or start something new."
   ├─ YOUR PAGES: Start here, Spring seed list
   └─ the Company section is gone from Home; Company stays at the side
      └─ "Create a space · Bring in notes from a folder · Take the 3-minute tour"

Working with agents and AI                                                      (seen, except S3.3 partly and S3.6)
├─ a new agent (Claude Code, Codex, another program) ──► S3.1
├─ the built-in admin, in every space ──► S3.2
├─ a task, hand work over, a plan first, a yes ──► S3.3
├─ Create a space → Start with AI → "Set up this space" for admin ──► S2.11
├─ Settings → Access → Vault, Models, Profiles ──► S3.4
├─ an agent's Profile and "In a window" → Open Claude Code ──► S3.5
└─ the command line: factkeep launch, factkeep start, factkeep mcp, plugins ──► S3.6

A newcomer and the first AI agent (walk 3, fresh server, Juniper Studio as Mai Tran)   (part 4)
├─ Make a space → Home                                                   ──► S4.1
├─ ⌘K → New agent → presets → researcher in the marketplace             ──► S4.2–S4.3
├─ Set up researcher: choose the Mac → answer there (key DeepSeek) → yes ──► S4.4
├─ Waits for a yes → Read it and decide → Your yes                       ──► S4.5
├─ a window of your own: Claude Code, or let it run by itself             ──► S4.6
├─ All pages → Set up Juniper Studio → Set up admin                      ──► S4.7
├─ Vault (DeepSeek key) → Models (Smart) → Profiles (Researcher) → Open Claude Code ──► S4.8
└─ a space made with AI hides its Set up admin                           ──► S4.9
```

## 1. The first day

### S1.1 Make your space — seen

The link from `factkeep server new` opens `/begin#code`. The page says **Make your space**, with an icon of two people.

- **Your name** — placeholder "Ana Lee"; autofocus.
- **What is it called?** — placeholder "Larkmoor Seeds".
- Two plain lines: "**Closed to others.** Only people and agents that you let in can see it" and "**Your own pages.** Write now; bring in a folder later if you want".
- One button: **Make the space**.

No key, no terminal, no folder, no agent, no account, no code. Pressing Enter in the second field sends the form. (N1, N2, N11)

### S1.2 "Larkmoor Seeds is ready" — seen

After the form, the same tab shows a flag and **"Larkmoor Seeds is ready"**, "You are signed in on this browser. Open your space and start writing.", and one button: **Open Larkmoor Seeds**. The address is `/begin`; no key is shown. Pressing the button opens Home.

### S1.3 Home of a new space — seen

The first screen of the space, at `/s/<address>/home`. The window's title is "Home · Factkeep"; the side list is on the left, the page in the middle; top right says "Saved".

- **Side list:** Larkmoor Seeds ▸ · Search (⌘K) · New page · Home (selected) · Today · Graph · **Pages** (Start here) · **Company** (Handbook, Policies, Mandates, Kinds) · Trash · **Ana Lee** (avatar "A").
- **Home:** a home sign, "Home" (small), **Welcome to Factkeep** (big), "Write anything here. It saves as you go, and every version is kept.", a solid blue **Write a page** button.
- **YOUR PAGES**: a row, **Start here**.
- **COMPANY**: "Every person and helper in this space reads these; fill them in as you go.", then **About the company**, **How we work here**, **Products and services** — each with a small sign and a title.
- **GET STARTED**: "New here? Take a quick look around. Nothing changes until you choose.", then a card **Take the 3-minute tour** with "A quick walkthrough: write a page, keep its history, and see how helpers ask first."; below the fold, **Bring in notes** and **Create a space** (code shows them; the first card peeks at the bottom edge of a 921-pixel window — N3).

This is the state after the 0.5 seed change: a new space has the three Company pages and **Start here**, a page of the person's own. Until the person writes another page, Home shows Your pages (Start here), the Company section and Get started.

### S1.4 Start here, the page of your own — seen

Open **Start here** (from Your pages or the side list). The page is at `/pages/start-here`.

- Small sign and title **Start here**; under it a green dot and "Approved by Ana Lee, just now" (N4).
- An "Add a comment" line with the avatar "A".
- The text: "This page is yours. It is here so that a space on its first day has something of your own to write in. Change it, or throw it away and write another."
- **What do you want to write down?** — "Say in a few plain words what you want to keep, plan or share. A line is enough to begin."
- **What happens to it?** — "The page saves as you write, and every version stays. Add a table, a picture or a link to another page whenever it helps."
- **To fill in** — three questions: "What is this space for, in your own words?", "What do you want to write down first?", "Who do you want to work on it with?"
- "+ Add to this page" at the end.

Click into the text and type. The header changes to "Start here  Writing. Esc when done"; top right says "Saved". After the change the page says: "You changed this after your yes: **the text**. just now.  **Yes, take it**  **See what changed**" (N5). **See what changed** opens a Before/Now panel with the added words underlined in green. **Yes, take it** shows a toast "You said yes." and the page is "Approved by Ana Lee, just now" again. The header still says "Writing. Esc when done" after Escape and after Yes, until the page is left (N6).

### S1.5 A Company starter page — code (seen in the film `first-day`)

**About the company** (`handbook/about`), **How we work here** (`handbook/how-we-work`) and **Products and services** (`handbook/offer`) are ordinary pages in the same editor, each approved in the maker's name on the day the space is made. They hold short headings and questions under **To fill in**; no price, date, client name or number is in them. They are read by every person and agent in the space; only people change them. Changing one asks "Yes, take it" as in S1.4.

### S1.6 The 3-minute tour — seen

From Get started on Home, **Take the 3-minute tour** opens `/tour`. The page is **A three-minute tour**, with a row of five progress bars, "STEP 1 OF 5 · ABOUT 3 MINUTES" and a **Skip tour** link. Each step has a heading, a sentence, up to three points with signs, an EXAMPLE box, and **Back** / **Next** at the bottom.

1. **Welcome to Factkeep** — "A calm place for notes, and for the people and helpers around them. Start with a page; everything else is optional." Points: Write anything · Keep the story · Helpers ask first.
2. **Write anything** — "A page is a title and some words. Make one from Home or with New page, and it saves as you type." Points: Start blank · Folders are optional · Search from anywhere. Example: "Tea notes".
3. **Every page keeps its story** — "Every save is a version. Open History beside a page to see what changed, who did it, and when." Points: History sits beside the page · Look back without losing now. Example: a History panel.
4. **Helpers ask first** — "Assistants are optional. Add one when you want a hand; it suggests, and you stay in charge." Points: Suggestions wait in Today · You decide · Only a person approves. Example: "Waiting for you · Spring tea price" with "Yes, this one" / "No, and say why".
5. **Make it yours** — "That's the whole idea. Start with one space; add people, helpers or a folder only when you want them." Points: Home · Search · Pages; then "The desktop app is free, and needs no sign-in to write." and "Take this tour again from Home whenever you like." Buttons: **Back**, **Back to Home**, **Write your first page**.

### S1.7 The first page of one's own — seen

From Home, **Write a page** opens a new page at `/pages/untitled-<4 random>`: "Untitled" as the heading, a title field focused (placeholder "Untitled"), and "Write, or type / for blocks". Type the title ("Spring seed list"), press Enter, type the text. The header says "Writing. Esc when done"; top right "Saved"; the side list gains **Spring seed list** and the tab title becomes "Spring seed list · Factkeep". There is no "Draft" line and no approve button on this page — in a space with one person and no assistant, a page the person writes is theirs (the 0.5 rule). "+ Add to this page" is at the end.

### S1.8 Home after the first page — seen

Home now says **Good morning, Ana Lee** and "Pick up where you left off, or start something new." (N7), with **Write a page**, **YOUR PAGES** (Start here, Spring seed list), and under it one quiet line: "Create a space · Bring in notes from a folder · Take the 3-minute tour". The **Company** section is gone from Home; Company stays in the side list, and Start here is still in Your pages (the starter page never left). The side list has no Team rows (Members, Tasks, Journal) — a personal space is one person, the built-in admin and no folder.

## 2. An ordinary day

### S2.1 Home — seen

The same as S1.8. **Write a page** is the first action; the pages follow; only links that matter to the person stay quiet below. When something waits, Home adds "N things wait for you." with an **Open Today** button above the welcome (spec `first-day`; seen in the film and tests, not in this walk).

### S2.2 Today — seen

`/today`: a sun sign, **Good morning, Ana Lee**, "Saturday 2 January" (the program's clock), a week strip Fri 1 → Fri 8 with Sat 2 boxed, and **"Nothing waits for you"** / "Your agents ask when they need you." In a space with agents or work, this is where waits, the person's tasks, questions, mentions and briefs appear (docs/today.md).

### S2.3 Graph — seen

`/graph`: top row **Graph** · **Map** · **Trace**; chips **Everything 5** · **Waits for you 0** · **Out of date 0** · **Not approved yet 1** · **Not connected 5**; "Search in the graph"; zoom controls at the bottom right; a note "5 things, 0 lines". The left panel **Show** has Lines (Rests on, Links to, Made by, Approved by), Also show (Measured values, Tasks, People and agents), Colour by **Place**, and a legend: Handbook 3, Other 2, "A green ring: approved". The five things are About the company, How we work here, Products and services, Start here and Spring seed list. (N8)

### S2.4 Search and the command palette — partly seen

The side list's **Search** (shown with ⌘K) opens a dialog **"Find a page, do something, or ask"** with a search field. Before typing, it lists **Anywhere**: Side list (S L), Show or hide the keys (?), New page (A P), New task (A T), Hand work to the team (H), Invite a person, New agent, Settings (⌘,), Connect a plugin, Go to Today (G T), Go to Home (G H), then Go to the pages (G P), Go to the tasks (G K), Go to the agents (G A), Go to the members (G M), Go to the journal (G J) (the last four were in the page tree). Typing a page's words finds the page; the keyboard shortcuts are shown as two letters. Pressing ⌘K on the Graph page in this walk did not open the dialog; the side list's Search did (N9). "or ask" is in the title: asking is only possible when a model and profile answer (S3).

### S2.5 A page's history and its menu — code

Beside a page: a star (favourite), comments, history/version panel (open "the panel beside a page and choose History", the tour's step 3), a split view, and a "…" menu with the page's actions (copy, move, trash, and so on). Every save is a version; bringing an old version back adds a new one and never overwrites (docs/history.md, tour step 3). The **Trash** in the side list holds removed pages; a page thrown away stays there (seen in the tests; not in this walk).

### S2.6 Trash, favourites, folders, comments, numbers — code

The side list's **Trash** lists removed pages; a star keeps a page at hand; folders group pages; comments sit on words; a table or a view of numbers is made from a page's fields (docs/pages.md, docs/views.md, docs/comments.md). Not walked here.

### S2.7 Settings — seen

The settings dialog is reachable from the palette (Settings ⌘,), from the space menu ("Settings of this space") and from the person's menu at the foot of the side list; in the walk it opened from the **Settings** button in the side list. It has three groups:

- **You:** Look · Your account · Your computers.
- **<the space's name>:** Space · Members · Agents · Plugins · Safety.
- **Access:** Vault · Models · Profiles.

In a personal space the Team rows stay out of the side list, while settings still has Members and Agents. The walk's shot of the dialog is `onboarding-ux/33-settings.webp`; Vault, Models and Profiles are in S3.4 and S3.5.

### S2.8 The space menu — code

The name at the top of the side list opens: **Your spaces** (each space, to switch; role in small words) · **Settings of this space** · **Invite a person** (a manager) · **New space** (a manager) · **Add one with a key** (leads to `/sign-in`).

### S2.9 Bring in notes — code

**Bring in notes** (Get started on a new Home; a quiet link on an everyday Home; and Settings → Space) opens `/bring-in`. Choose a folder of Markdown notes, review the names that will come in (names that may hold a secret are left out and counted), and press **Bring in N notes**. Notes come in as a copy; the folder is not changed (docs/start.md, docs/existing-notes.md). Not walked here.

### S2.10 Create a space — seen

**Create a space** opens `/create-space`: "A space of your own. Your folders stay where they are and are not changed."; **Name of the new space** (placeholder "Tea shop"); **Files and folders** with **Add a folder…** and **Add files…** ("Any kind of file: notes, PDFs, pictures, spreadsheets. Nothing yet."); a checkbox **Start with AI**; and **Create space** / **Back to Home**. On its own it makes a new space with the starter pages (S1.3) and copies the files in; the new space opens from "Open <name>". (In this walk the page was seen and the space was made with AI, S2.11; the plain **Create space** press was not made.)

### S2.11 Create a space with AI — seen

Ticking **Start with AI** shows: "**Assistant: admin** — the built-in assistant of the new space.", a textarea **What should the space be for?**, and the hint "After you press **Create space and task**, the new space opens with the task **Set up this space**. Hand it over to admin there. Admin writes a plan first; you approve the plan; then admin builds the space. You can edit the task page before you hand it over." The button becomes **Create space and task**.

In the walk: named the space **Fernhill Sensors**, wrote "A quiet space for Fernhill Sensors: a home page, our products and prices, and our suppliers. Ask me before inventing any price or name.", and pressed **Create space and task**. The browser went to `/s/1c9eae2974364090/pages/set-up-this-space`: **Set up this space** (Who admin, State **Not handed over**, Until, Follows, Page), **What I want** (the person's words), **Files I brought** ("No files. Make the space from what I said above."), and **How to do it, for the assistant** ("Plan first. Write a plan that says what the space will hold: … Do not write any page yet. After I approve the plan, build the space in this space: …"). The new space's side list had Pages (Start here) and Company (Handbook, Policies, Mandates, Kinds), and no Team rows yet. Pressing **Hand over** showed "Handed over." and State **To do**.

On a task's page the person has **Hand over** (and, in the menu, **Hand over, plan first** — not opened in this walk); before handing over, a change by someone else says "… changed this page while you had it open. Read what is new before you hand it over." with **I read it**. After the hand-over the task waits for the assistant's plan; the plan waits in Today for the person's yes (S3.3). The waiting desk was not reached in this walk.

### S2.12 The next day — code

Open the space again: Home, no setup. Today shows the week and what waits; a task or an agent's question waits as **"N things wait for you"** on Home and in Today; a page's history beside it holds every version. The tour can be taken again from the quiet link on Home.

## 3. Agents and AI

### S3.1 A new agent — seen

The palette's **New agent** (or Members → New agent) opens `/people?new`: **New agent**, breadcrumb Members / New agent; a **Name of the agent** field; **With** (Claude Code by default; the menu offers Claude Code, Codex, Another program) and **Profile** (Default); **What should it take care of?**. Until something is typed the page offers **Or begin with one of these**: researcher, writer, builder (each opens `/marketplace?see=agents/…`), and **One that I already have**. Typing the about line shows **Bring it in** and **Let admin write its handbook** (the second was not pressed).

In the walk: named it **writer**, wrote "Writes product pages and supplier notes for the seed shop.", pressed **Bring it in**. The browser went to `/agents/writer`: tag **Waits for a yes**, With Claude Code, Profile Default, a yellow banner "Nobody said yes to this agent yet. Is its handbook right?" with **Read it and decide**; the handbook text (Role / How I work / What I ask first / What I never do / What it may do) and `agent.toml` (`place = "writes"`, `window = true`). A **Team** section appeared in the side list (Members, writer, Handbook, Tasks, Journal), and Today said "1 waits for you".

**Read it and decide** opens `/w/agents/writer`, **The handbook of writer** (Version 1): `AGENTS.md`, **What it may do** ("It reads, does tasks and writes pages. It can never say yes. The server holds it to this."), `agent.toml`, and at the bottom **Your yes**: "Yes means that this agent can come in, and that it works by these words. When its folder changes, the new version needs its own yes." with **Yes / No / Comment**. Pressing **Yes** showed "You said yes."; the page then said " said yes" and offered **Take back the yes**, and the agent's tabs (Overview, Inbox, Outbox, Tasks, Journal, Settings) appeared.

An agent has its own page at `/agents/<name>`: **Start it**, its properties (With — its program, Profile, Model key), and tabs Overview, Inbox, Outbox, Tasks, Journal, Settings. A person says yes to an agent's handbook before it comes in (docs/people.md, docs/your-agent.md).

### S3.2 The built-in admin — seen

Every space has **admin** from its first day (`agents/admin`), with its handbook and a folder of its own. In a personal space it is the only assistant, and the Team rows stay hidden; its page is reachable from members/agents or the palette. Its seed sets `place = "writes"` and `window = true` and no program; "In a window" is shown only when an agent has a program and a profile whose route has a saved key (S3.5).

In the walk `/agents/admin` showed **Not started yet**, Profile Default (no With row), **Start it**, the tabs Overview / Inbox / Outbox / Tasks / Journal / Settings, "Helps the people of this space to begin, and keeps it in order.", **Its pages** (Handbook, New page), and **Write to admin** with Send; no "In a window". Nothing on the page says how admin gets a model or a program (N15).

### S3.3 A task, a hand-over, a yes — partly

**New task** (A T) or **Hand work to the team** (H) from the palette (both entries were seen in the palette; the dialogs were not opened), a task's page from a page or the tasks list, and the board list the work. A task's own page is a real page; its person hands it over with **Hand over** or **Hand over, plan first**. In the walk the task **Set up this space** (Who admin, State **Not handed over**) said "Handed over." and State **To do** when **Hand over** was pressed.

An agent that works claims it, asks a question when it needs one, and hands in; the result waits in Today for a person's yes. Until then the desk shows the read-only result and **Yes, take it** / **No, and say why**; the agent never approves its own work (tour step 4, docs/tasks.md). The waiting desk was not reached in this walk: no agent had produced a result yet.

### S3.4 Access: Vault, Models, Profiles — seen

**Settings → Access** has three parts:

- **Vault** — "The keys and values your agents may use. Kept sealed on this server; never shown in pages, logs, or again after you save them."; badge **On this server**. **SERVICES** with **+ Add a service**: for models DeepSeek ("DeepSeek's models, through its Anthropic-compatible address"), Anthropic, OpenAI, OpenRouter, Another provider; for services GitHub, Stripe, Slack, Notion, Postgres, Another service. A provider asks for a Key and **Save key**; a service such as GitHub asks for a Token and **Save token**. In the walk: a DeepSeek key → "DeepSeek is saved.", row "DeepSeek — Key saved — Model provider · 1 profile"; a GitHub token → "GitHub is saved.", row "GitHub — Saved — Service · GITHUB_TOKEN · api.github.com". **OTHER SECRETS & VALUES** has **+ Add a secret** and **+ Add a value** (not walked). "Only managers can change the vault. Values are encrypted at rest and never shown again; replacing a key here changes every profile that uses it at its next start."
- **Models** — "One door to the models your agents use. Factkeep adds the provider key; an agent only knows its profile."; badge **Router on this Mac**. **ROUTES** with **+ New route**: a Name, a **Door** (Anthropic Messages or OpenAI), "Models, in the order that they are tried" ("No model yet. Add one below."), a provider and a model with **+ Add model**; "A route tries its models in order. It uses one door, and every model in it speaks that door."; and **PROVIDERS**. In the walk: provider DeepSeek, model `deepseek-flash`, route **Smart** ("DeepSeek · deepseek-flash", "Words may go to DeepSeek.", "0 profiles"). "Provider keys never reach an agent. A route falls back when a model fails or runs out. Today: 0 tokens · 0 calls. Limits stay with the computer or account."
- **Profiles** — "A profile is one model route, the services it may use, and the hosts it may reach. Give one to each agent once." **New profile**: Name, What it is for, a **Model** route (No model route / Smart). Its page has **Model**, **Services & secrets** with **+ Add** ("Give something to Coder": choose a service/secret/value, **How the agent gets it**: Environment or tools, **Give it**; e.g. GitHub → `GITHUB_TOKEN`), **Hosts** (the host the grant may reach, e.g. `api.github.com`), and **Agents using it**. In the walk: before anything was in the Vault, **+ Add** said "There is nothing in the vault to give yet." with **Go to Vault**. With GitHub saved, **+ Add** listed "GitHub GITHUB_TOKEN — Service · its hosts come with it"; **Environment: the agent can read it** was chosen → "GitHub is given to Coder."; the grant showed GitHub Service Environment, **Hosts** `api.github.com` ("From GitHub"), and "used by 1 agent". The Coder profile was made with route **Smart** and description "Code, files and GitHub."

The walk's screenshots of this are `onboarding-ux/34-vault-empty.webp` through `47-profile-coder-grant.webp`; the film `access` and its still, `docs/pictures/access.`* show the same flow. DeepSeek is reached through the Anthropic Messages door in these recipes, so a Claude Code window can use a DeepSeek key through the router.

### S3.5 An agent's profile and "In a window" — seen

An agent's page shows **Profile** (the name of its profile and its route) and **Model key** ("Saved. The router adds it to model calls; the agent never sees it.", or "A provider in its route has no key yet. Add it in Vault."). A manager can change the profile from the profile row. In the walk, the writer's settings tab showed Profile **Default**, **Model key** "Saved. The router adds it to model calls; the agent never sees it.", **In a window** with **Open Claude Code**, **Starts** "When a task for it comes, while its window is open", **May** "Read everything here, and write", **On trial** "No · Put it on trial"; changing Profile to **Coder · Smart** showed "writer uses Coder now." and the agent stayed **Not started yet** with **Start it**.

When the agent's program is Claude Code (or Codex), its profile has a route on that door, and the provider's key is saved, the page has **In a window**: **Open Claude Code** (or **Open Codex**) opens a dialog **Open Claude Code with Coder**: "A new terminal window starts with these settings. Nothing is typed, and no provider key is shown.", the environment names it would get (`ANTHROPIC_BASE_URL` "The Factkeep router for this profile", `ANTHROPIC_AUTH_TOKEN` "A profile key for this profile, not a provider key", `GITHUB_TOKEN` "A token for the repositories this profile may use"), a warning ("Claude Code runs outside Factkeep's wall, so it can read these environment values and reach the network. The provider keys stay in Factkeep: the router adds them to its model calls."), and "The command carries no secret: `factkeep launch coder -- claude`", with **Copy command** and **Cancel** (the browser walk had no Open button; the dialog says "The command is to be run on this Mac: factkeep launch opens the program there."). In the walk the first open of the dialog after granting GitHub to Coder did **not** list `GITHUB_TOKEN`; after the page was loaded again it did (N16).

### S3.6 The command line and plugins — code

`factkeep launch <profile> -- claude` (or `-- codex`) starts the program with the router and a profile token; `factkeep start admin` (or an agent's name) starts an agent on the command line; `factkeep mcp` and **Connect a plugin** join a program; `factkeep runner setup` asks three questions when a profile answers and runs agents on a Mac; a runner asks the server for its agent's profile at each start (docs/agents-that-run.md, docs/commands.md). Not walked here.

## 4. A newcomer and the first AI agent

**A walk of its own, on a fresh server.** On 2 January 2027 I made another fresh server, `factkeep server new /tmp/fk-walk/ai/team --listen 127.0.0.1:4199`, opened its `/begin#code` link, and was **Mai Tran** in the space **Juniper Studio**. This part walks what a new person does to get an AI agent: from Home, through New agent and the marketplace, to the setup of an agent on a Mac and the DeepSeek key in Vault. The screenshots are `onboarding-ux/53-juniper-make.webp` to `onboarding-ux/89-fernhill-admin-start.webp`. The Terminal on the Mac and the “Yes, start …” screen after a Mac answers were not reached (N17); S4.9 returns to the Larkmoor Seeds demo for the space made with AI (Fernhill Sensors).

### S4.1 Make the space — seen

The link opened **Make your space** as in S1.1, with the same placeholders “Ana Lee” and “Larkmoor Seeds”. **Your name** “Mai Tran”, **What is it called?** “Juniper Studio”, **Make the space** → **“Juniper Studio is ready”** → **Open Juniper Studio** → Home.

Home is the new-space Home of S1.3: **Welcome to Factkeep**, **Write a page**, **Start here** under Your pages, the three Company pages, and **Get started** with Take the 3-minute tour, Bring in notes and Create a space. No agent, no key, no install and no “Set up” stands on Home.

### S4.2 The way in is the palette — seen

The side list has Home, Today, Graph, the pages and Company; no Team. **Search** (⌘K) opens the palette: **New page**, **New task**, **Hand work to the team**, **Invite a person**, **New agent**, **Settings**, **Connect a plugin**, the “Go to …” lines. There is no Marketplace line and no AI line. **New agent** opens `/people?new`: **Name of the agent**, **With** Claude Code, **Profile** Default, **What should it take care of?**, and under **Or begin with one of these**: researcher, writer, builder, “One that I already have”.

### S4.3 The agent comes from the marketplace — seen

The preset **researcher** opens `/marketplace?see=agents/researcher`: “Finds answers in the space, and names the pages that they rest on. It changes nothing.” **Add researcher** — “Then you choose its Mac. It starts only after your yes.”; **Reads** “All pages of this space. What it reads is sent to DeepSeek and worked on there.”; **Writes** “Nothing. It answers, and names the pages behind its answer”; **Starts** “When you write to it”; **Works on** “A Mac of yours that stays on, or in a window of your own”; **Costs** “What DeepSeek takes for your key. You set a limit for each day on that Mac”; and its handbook (`Role`, `How I work`, …).

After **Add researcher**, the side list gains **Team** (Members, researcher, Handbook, Tasks, Journal), and Today says “1 waits for you”. The agent’s page says **Waits for a yes**, **With** DeepSeek Harness, **Profile** Default, “Nobody said yes to this agent yet. Is its handbook right?”, **Read it and decide**, and then the handbook itself. Today’s card: “researcher — You prepared this agent. Is its handbook right?” with **Look at it**.

### S4.4 Set up researcher: three steps on a Mac — seen (the page; the Terminal was not walked)

Adding an agent goes straight to `/agents/researcher?setup`, **Set up researcher**: “researcher does the tasks that you give it. Nothing counts before your yes.” **Three steps**:

1. **Choose the Mac.** “Take one that stays on. Open Terminal there, and paste this. Then type the code that it shows.” The command: `factkeep runner setup agents/researcher http://127.0.0.1:4199/s/57e421b101cafee7`; **Copy the text**; **The code that it shows** (placeholder `BCDF-GHJK`) and **Go on**; “Is that Mac in already? Then it shows no code, and this page follows by itself. It has to be a Mac: on Linux and Windows, researcher works in a window of your own.”, and **Let it work in a window of my own**.
2. **Answer there.** “Its model key is in the vault. If its profile has none yet, it asks for one on that Mac, so this page never sees it.” (The Vault was empty at this point — N19.)
3. **Say yes.** “You read what researcher does and what it may use. It starts only after that.”

What happens in Terminal — the questions about the pages going to DeepSeek, the download of the DeepSeek Harness, the key, the daily limit — was not walked: I did not download the harness or use a real key (N17). The “Yes, start researcher” screen with Works on / Reads / Key / In a day, which follows a Mac that answered, was not reached either.

### S4.5 Waits for a yes, and the handbook — seen

The agent page’s **Read it and decide** opens `/w/agents/researcher`, **The handbook of researcher** (Version 1): `AGENTS.md`, **What it may do** (“It reads, and answers questions. It writes nothing. The server holds it to this.”), `agent.toml` (`place = "sees"`, `window = false`, `runs = "plugins/dsh"`), and at the bottom **Your yes** with **Yes / No / Comment**. Pressing **Yes** showed “You said yes.”; the page then said “ said yes” and offered **Take back the yes**.

The agent page then said **works by itself** (and, after S4.8, **Profile** Researcher · Smart). No Mac had been chosen, no code typed, no runner was running. The Set up page still said **Choose the Mac**. The words read as a state, where the app means a kind (N18).

### S4.6 The other way: a window of your own — seen

From Set up researcher, **Let it work in a window of my own** opens `/agents/researcher?setup=window`, **researcher in your own window**: “researcher works by itself on a Mac now. In a window of your own, no runner starts it any more. What it reads then goes to the maker of the program in that window, and not to DeepSeek.” with **Let it work in my window** and **Leave it as it is**. (Again “on a Mac now” before any Mac — N18.)

For **admin** in the same space, the same link on All pages opens `/agents/admin?setup=window`, **admin in your own window**: “Open Claude Code in the folder of your project, and paste this. There is no key in it.” The text: “Join the space “Juniper Studio” as admin. How to do it: …/llms.txt. Run `factkeep login …` in the background. If it shows a code, write me the code and the page, and end your turn. When the command ends, run `factkeep start admin`, and do what it prints.” **Copy the text**, the code and **Go on**; then “It works as long as that window is open. What it reads goes to the maker of the program in that window, and not to DeepSeek.” and **Let it work by itself instead**.

### S4.7 All pages: the first steps — seen

With researcher in, `/pages` (All pages) shows **Set up Juniper Studio** with the chips Mai Tran looks after · admin writes · researcher sees · Members:

1. **Start admin** — “admin keeps this space in order. It works by itself on a Mac of yours, and suggests. You say yes or no.” — **“The pages that it reads are sent to DeepSeek and worked on there.”** — **Set up admin** and **Let it work in a window of my own**.
2. **Choose what comes in** — “admin looks through your folder and suggests what comes in.”
3. **The pages come in** — “The folder stays where it is. From then on, a change on one side comes to the other.”
4. **Meet your agents** — “There is a handbook for one agent. None needs a window of its own.”
**Hide these steps**.

The page is reached from Today’s **Set up this space** link and from Settings → Space → **All pages**; not from Home or the side list (N21). **Set up admin** opens `/agents/admin?setup`: the same **Three steps** with `factkeep runner setup agents/admin http://127.0.0.1:4199/s/57e421b101cafee7`, the code and **Go on**, “Answer there” (the key in the vault, or on that Mac), “Say yes”; its window link leads to S4.6.

### S4.8 The DeepSeek key by hand — seen

Settings → Access → **Vault** on the fresh server: “No service or provider is saved yet.” **+ Add a service** shows MODELS — DeepSeek, Anthropic, OpenAI, OpenRouter, Another provider — and SERVICES — GitHub, Stripe, Slack, Notion, Postgres, Another service. Picking **DeepSeek** (“DeepSeek’s models, through its Anthropic-compatible address”) asks for **Key** (a password field, with the link platform.deepseek.com/api_keys) and **Save key**. After **Save key** the toast says “DeepSeek is saved.” and the row stands as “DeepSeek — Key saved — Model provider · 1 profile”. The key in this walk was invented; no real key was placed and no model was called.

**Models**: “No route is saved yet. Add a provider and a route, then give the route to a profile.” PROVIDERS lists “DeepSeek — Key saved — 2 models · deepseek-flash, deepseek-v4-pro”. **+ New route**: Name “Smart”, Door Anthropic Messages (or OpenAI), “Models, in the order that they are tried” (“No model yet. Add one below.”) → provider DeepSeek, model `deepseek-flash` → **+ Add model** → “DeepSeek · deepseek-flash — Tried first” → **Add route** → “Smart is added.” The card: Smart, “DeepSeek · deepseek-flash”, “Words may go to DeepSeek.”, “0 profiles”.

**Profiles**: 1 PROFILE, Default (Model None, Services None, “used by no agent”). **New profile**: Name “Researcher”, What it is for “Answers questions from the pages.”, Model “Smart” → **Add profile** → “Researcher is added.” Its page: Model Smart (“DeepSeek · deepseek-flash”, “Words may go to DeepSeek.”, “1 profile”), “used by 0 agents”, Services & secrets (nothing), Hosts (no host yet), Agents using it: **Assign an agent** → admin Default / researcher Default → choose researcher → “researcher uses Researcher now.”, “used by 1 agent”, chip researcher.

On that page **Open Claude Code** opens **Open Claude Code with Researcher**: “A new terminal window starts with these settings. Nothing is typed, and no provider key is shown.”; `ANTHROPIC_BASE_URL` “The Factkeep router for this profile”; `ANTHROPIC_AUTH_TOKEN` “A profile key for this profile, not a provider key”; the warning “Claude Code runs outside Factkeep’s wall, so it can read these environment values and reach the network. The provider keys stay in Factkeep: the router adds them to its model calls.”; “The command carries no secret: `factkeep launch researcher -- claude`”; and **Copy command** / **Cancel** (the browser has no Open button). The dialog says “The command is to be run on this Mac: factkeep launch opens the program there. A window agent runs outside Factkeep’s wall and can read everything in its environment. Provider keys stay in Factkeep; only this profile’s grants and a profile key go to the program.”

### S4.9 A space made with AI hides its own Set up — seen (Larkmoor Seeds demo)

In the earlier walk I made **Fernhill Sensors** with **Create a space → Start with AI** and handed its task **Set up this space** to admin (State To do, S2.11). Back in that space:

- Today says **Nothing waits for you**, and under “Your day” the handed-over task is only “You asked others 1”.
- `/pages` for Fernhill Sensors shows “Fernhill Sensors / Pages: Start here” — no “Set up” steps, no Team.
- `/agents/admin` says **Not started yet**, Profile Default, **Start it**.
- **Start it** opens `?start`: “Paste this into a new window of your program” with “Join the space “Fernhill Sensors” as admin … run `factkeep start admin` …” — the window way of S4.6, with no word of a runner, a Mac, or the DeepSeek key.

The three-step **Set up admin** exists at `/agents/admin?setup`, but nothing in this space links to it: the space still counts as personal (one person, only admin, no folder), so the “Set up <space>” steps stay hidden. Adding a second agent — as researcher was added in Juniper Studio — makes them appear (S4.7). (N20.)


## My notes while walking (for the owner to confirm or reject)

These are the places I would look at first; none is a decision.

- **N1 (S1.1).** The form's placeholders are "Ana Lee" and "Larkmoor Seeds" — the invented names of the film. A new person may think they are examples to keep or real defaults. Consider neutral examples or a first line that says "you can change this later".
- **N2 (S1.1).** Nothing on the form says the space can be renamed, that another person can be invited, or that AI comes later. That is on purpose (no setup), but the two bullets are the only words on what this is.
- **N3 (S1.3).** On a 921-pixel window **Get started** is at the very bottom; on a shorter laptop it is below the fold. The two paths a new person is meant to find first (tour and bring in notes) sit under Your pages and Company.
- **N4 (S1.4, S1.5).** Start here and the three Company pages arrive "Approved by Ana Lee, just now" — they are the person's first view of an approved page, and they wrote none of it. The approval line is true (the seed approves in the maker's name), but a new person reads it as "I approved this" (or "who is Ana Lee?").
- **N5 (S1.4).** On the very first edit of Start here the page says "You changed this after your yes: the text. just now. Yes, take it / See what changed". The person never gave a yes to Start here; the message and the "Yes, take it" button (the same as for a team's approval) teach that editing one's own page asks for an approval. The first page the person writes (S1.7) has no such line — the two pages behave differently in the first five minutes.
- **N6 (S1.4).** After pressing Escape and after **Yes, take it**, the header still says "Writing. Esc when done" until the page is left. It is not clear whether the person is still writing or not.
- **N7 (S1.8).** At 00:20 (after midnight) Home and Today say **"Good morning, Ana Lee"**. The greeting counts any hour before 12 as morning; it should say evening/night after midnight (or its own words for that).
- **N8 (S2.3).** On a two-page space the Graph says "Not approved yet 1" (Spring seed list — a page in a personal space that never needs a yes) and "Not connected 5" (every node). For a new person the first look at the graph is a set of numbers that mostly say something is missing.
- **N9 (S2.4).** ⌘K on the Graph page did not open the palette in my walk; the side list's Search did open it. The palette is also the only place where New task, Hand work to the team, Invite a person, New agent, Connect a plugin and "ask" live, so a shortcut that does not answer on every page is a gap. In a personal space the palette still lists Go to the agents / members / journal, and titles the dialog "…or ask" although no model answers yet.
- **N10 (S1.3, S2.2).** The new side list has **Kinds** under Company from the first minute (with Handbook, Policies, Mandates). "Kinds" is a word from the manual; a new person has no way to guess it. Policies and Mandates are empty rooms on the first day.
- **N11 (S1.1).** After "Make the space", Chrome offered "Save password?" in this walk. It is the browser's, not Factkeep's; still, the sign-in form of a space with no password may be inviting it (autocomplete on the fields).
- **N12 (S1.3, S2.1).** The address bar shows `/s/f5e01fd352af7ae6/home` — a random 16-hex address a new person sees at once. It is the space's address (the design); saying so in a word would help.
- **N13 (S3.1).** The New agent page opens with presets (researcher, writer, builder) and "One that I already have" before anything is typed; the page also behaves as an editor page ("Writing. Esc when done"), though there is nothing yet to write. A new person may take the presets for the only thing they can do; the three presets open the marketplace, not a form.
- **N14 (S3.1).** The handbook decision is a separate page reached only through "Read it and decide"; Yes / No / Comment sit at the bottom of a long text (AGENTS.md, What it may do, agent.toml). A person who wants to say yes has to scroll through the whole file; until then the agent stays "Waits for a yes" with no other marker of what is missing.
- **N15 (S3.2).** admin's page says **Not started yet** and has Profile Default, no With row, and no "In a window". It offers **Start it** and **Write to admin**, but nothing on the page says how admin gets a model or a program. A new person cannot tell what pressing Start it will run.
- **N16 (S3.5) — a real bug.** After **Give it** on a profile page, **Open Claude Code** opened from the same loaded page did not list the newly granted `GITHUB_TOKEN`; after the page was loaded again the dialog listed it. The cause was not traced; the dialog on the loaded page kept the old list.
- **N17 (S4.4, S4.8) — what “install” means is never said.** No screen says where to get Claude Code, Node or Factkeep; the Set up page gives one command, `factkeep runner setup agents/researcher <address>` (or `agents/admin`), to paste into Terminal on a Mac. The docs (docs/deepagent.md, docs/commands.md) say that command asks for privacy, downloads the DeepSeek Harness (740 MB from npm, in the versions Factkeep names), asks for a key of the provider (DeepSeek unless a profile routes it) and how many tokens a day, and needs Factkeep, Node and the Harness on that Mac. The page itself says none of that; a newcomer with an empty Mac learns about the install only from the docs. I did not run it (N19's second home for the key, and the Terminal part of this walk, are from the docs and the code).
- **N18 (S4.5, S4.6) — “works by itself” before a Mac is set up.** After **Add researcher** the page says **Waits for a yes**, and **Read it and decide** opens the ordinary handbook page with **Yes / No / Comment**. Pressing **Yes** gives “You said yes.”; the agent page then says **works by itself**, and the “in your own window” page says “researcher works by itself on a Mac now”, although no Mac was chosen and no runner is there. The only page that still asks for the Mac is the Set up page. The words read as a state where the app means a kind; a person can believe the agent is running.
- **N19 (S4.4, S4.8) — two homes for the DeepSeek key, and no line joins them.** The key can be typed in **Vault** (then it needs a route, a profile, and the profile assigned to the agent) or typed in Terminal on the Mac (then it lives only there). The only sentence about the two is the small line under **Answer there**: “Its model key is in the vault. If its profile has none yet, it asks for one on that Mac, so this page never sees it.” — and it says “in the vault” even when the Vault is empty. Neither Vault nor the profile page mentions the Set up page, and after adding the key, the route, the profile and the assignment, the Set up page looked the same; the line that names the profile appears only after a Mac answers. A newcomer has to guess which order is enough.
- **N20 (S4.9) — the space made with AI hides its own Set up.** **Create a space + Start with AI** puts a real task for admin in the new space, but the space is still “personal” (one person, no other agent, no folder), so All pages and Today show no **Set up <space>** steps; Today says “Nothing waits for you” and lists the handed-over task only under “You asked others”; admin says “Not started yet”, and **Start it** gives a text for a window of “your program” (Claude Code), not the runner and the DeepSeek key. The three-step **Set up admin** exists at `/agents/admin?setup`, but nothing links to it from that space. Adding a second agent (as researcher was added in Juniper Studio) or approving a folder makes the steps appear. This is the main break in the “workspace with AI” flow.
- **N21 (S4.7) — All pages is the only home of the first steps.** Home of a new space has no hint that AI needs any setup; the **Set up <space>** steps stand on All pages (`/pages`), which appears in Today’s “Set up this space” link and in Settings → Space → All pages, but not in the side list or on Home. A newcomer who begins on Home and adds an agent later has to find that page to see **Set up admin**; the agent’s own page has no “Set up its Mac” link once it is a window agent.

## Not walked, not tested here

- The desktop app's first run (A), the ready page on a Mac, and the self-update (docs/desktop.md) — not walked in this session; the browser first day was.
- Bring in notes (S2.9), the space menu (S2.8), the history beside a page (S2.5), Trash, favourites, folders, comments, numbers and views (S2.6), and the next day (S2.12) — read from the app, the specs and the tests; not clicked through in this session.
- Also not walked: the plain **Create space** press (without AI) and the "Open <name>" link; the New task and Hand work to the team dialogs; the waiting desk for an agent's result (**Yes, take it** / **No, and say why**); **Hand over, plan first**; "Let admin write its handbook"; "One that I already have"; the agent's other tabs; other Vault services, routes and profile grants; **Start it** on an agent; **Copy command** or any launch (nothing was launched; no model was called); the command line and plugins (S3.6).
- In the newcomer walk (part 4): the Terminal side of **Set up researcher** and **Set up admin** was not run — the command `factkeep runner setup …`, the code, the questions (the pages going to DeepSeek, the download of the DeepSeek Harness, the key, the daily limit), the **Yes, start researcher** / **Yes, start admin** screen that follows a Mac that answered, and any launch. No harness was downloaded, no real key was placed, no model was called, and Claude Code was not installed or opened. **Let it work in my window** was not pressed either.
- No change was made for this document. The program, the spec and the tests are as the 0.5 tree had them; the walks' spaces are throwaway servers: `/tmp/fk-walk/team` on port 4197 — **Larkmoor Seeds** (writer brought in and said yes to, admin, DeepSeek and GitHub keys invented and saved, route Smart, profile Coder with the GitHub grant, writer uses Coder) and **Fernhill Sensors** (made with AI; task Set up this space handed over to admin, State To do); and `/tmp/fk-walk/ai/team` on port 4199 — **Juniper Studio** as **Mai Tran** (researcher from the marketplace, said yes to its handbook, a DeepSeek key invented and saved, route Smart, profile Researcher with route Smart assigned to researcher; admin not set up).
