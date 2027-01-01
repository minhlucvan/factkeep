# Comments on the onboarding path of 0.5

The owner's comments on [onboarding-ux.md](onboarding-ux.md) and its [HTML view](onboarding-ux.html), collected as they come on 2 January 2027. Each has an id (C1, C2…), the steps it belongs to and the owner's words. This is not a change yet: when the owner has finished commenting, it turns into one OpenSpec change and the work is handed to the team.

## C1 — the first screen is a make-space form

**Owner, 2 January 2027, 00:30:** “đầu tiên màn đầu là 1 form tạo sapce, bỏ form đó thay vào đó là 1 màn login hoặc enter luôn mà không cần login, vào trong sẽ là space bandaau, welcome screen hoăck today gì đó”

**In short:** the first thing a person sees should not be the “Make your space” form (your name, what is it called). Drop that form. The first screen is either a sign-in screen, or the person enters straight away without signing in. Inside, they are in their first space, and what they land on is a welcome screen or Today, or something like that.

**Steps:** S1.1 (Make your space), S1.2 (“… is ready”), S1.3 (Home of a new space); the desktop first run (A in the map) already makes “My space” and opens Home, so the browser first day would speak the same way as the desktop. The /begin form and the ready page that follow it are the same first screen.

**Addendum, 2 January 2027, 00:33 — what stays inside.** Asked whether the first screen inside is a welcome screen of its own, Home as it is today (Welcome + Start here + Company + Get started) or Today, and whether Start here, the Company starters and Get started stay there, the owner said: **“có giữ”**.

So **Start here, the Company starter pages and Get started stay** on that first screen; with the three kept, the first screen inside is Home as it is today — Welcome to Factkeep, Start here, Company (About the company, How we work here, Products and services) and Get started (the tour, Bring in notes, Create a space). The question of a separate welcome screen, or of Today, as the very first screen is not settled by this; the reading above keeps Home as it is now, and a welcome/Today step before it, if wanted, is a separate choice.

**What I still read as open (for the owner to settle, or for the change to propose):**
- What the first screen offers: a sign-in, for a person who already has a space or comes from another device, with a way to just go in, or no screen at all and straight into the space.
- What the first space is called (e.g. “My space”), and whether the person can rename it later.
- Where the link with /begin#code goes, if the first screen no longer asks for a name and a space name.

## C2 — the 3-minute tour should teach the real features, with pictures and text

**Owner, 2 January 2027, 00:37:** “phần The 3-minute tour cần được làm lại thành hướng dẫn user dùng các chức năng thật, hoặc model mà có ảnh và text, nói chujng tour cần covs value hơn với user”

**In short:** the tour (S1.6) should be made again as a guide to using the real features — or as a mockup/model with pictures and text; in general, the tour has to cover more value for the user.

**Steps:** S1.6 (the 3-minute tour), and the places it points at (S1.4 Start here, S1.7 a page, S2.5 the history beside a page, S2.4 Search, S2.9 Bring in notes, S2.10–S2.11 Create a space, S3 agents and AI). Today the tour is five text steps with small EXAMPLE boxes — Welcome (Write anything · Keep the story · Helpers ask first), Write anything (Start blank · Folders are optional · Search from anywhere), Every page keeps its story (History beside a page · Look back without losing now), Helpers ask first (Suggestions wait in Today · You decide · Only a person approves), Make it yours (Home · Search · Pages) — and it ends at Back to Home / Write your first page or Back to Home.

**What I read as the ask, and what it leaves open:**
- **Teach the real functions, not just principles:** each step should show a thing the person can actually do in this space — write a page, find it (Search ⌘K), see its versions (History), bring notes in, ask an agent / hand work over and say yes, make another space — and how to do it, not only what the idea is.
- **With pictures and text:** the tour should have screenshots or a small mockup of the real screen beside the words (or be a model with ảnh + text), not text bullets alone. The real screens of this space, or a closely matching mockup.
- **More value to the user:** the tour must leave the person able to do the useful things; value first, not a list of features.
- **How it is delivered:** open left for the change to propose — a walk inside the real space (the tour drives the person through the pages), a page of steps with pictures and text, or a mix; its length (still about three minutes?); whether it replaces the current five steps or adds to them.

## C3 — Create a space with AI: one form with a default prompt, files, and how to make it

**Owner, 2 January 2027, 01:05:** “trang Create a space with AI, tôi muốn đổi UI có vẻ gần giống modal tạo space nới hiện taik, ta sẽ có 1 input cho prompt mặc định luôn và cho chọn folder/files bên dưới, dứoi nữa là chọn cách tạo 1 là tạo bằng script hoặc process có sẵn, 2 là tạo bằng AI, nếu AI có thể chọn là buildin hoặn local ai như claude, nếu là ai thì sẽ tạo task r hand cho ai, claude thì copy prompt xuống, buildin thì cần setup deepseek key”

**In short:** the Create a space form (S2.10–S2.11) should be reworked — close to the current new-space creation UI — into one form:
- **A prompt input at the top, with a default prompt already in it** (not only a textarea that appears after ticking a checkbox).
- **Folder/files below it** — the existing Add a folder… / Add files… picker and the list of what will come in.
- **Below that, how the space is made:** (1) by a script or a process that is already there, or (2) by AI.
- **If AI, which AI:** the built-in one, or a local AI such as Claude.
- **An AI way makes a task and hands it to the AI.** For Claude, copy the prompt down (to paste into Claude). For the built-in one, the DeepSeek key has to be set up.

**Steps:** S2.10 (Create a space), S2.11 (Create a space with AI), S4.9 (a space made with AI hides its Set up), and the setup screens it points at: S4.4/S4.7 (Set up admin — choose the Mac, answer, yes) and S4.8 (the DeepSeek key in Vault, a route, a profile). It replaces the current **Start with AI** branch (Assistant: admin · What should the space be for? · Create space and task) with this form.

**What 0.5 has today (for the change to know):**
- There is **no separate Create a space with AI page and no modal**: `/create-space` is an ordinary page (opened from Home’s Get started, Settings → Space, the space menu’s New space and Bring in notes) with **Name of the new space**, **Files and folders** (Add a folder…, Add files…), a **Start with AI** checkbox, and **Create space** / **Back to Home**.
- Ticking **Start with AI** shows “Assistant: admin”, a textarea **What should the space be for?**, the hint about **Set up this space**, and the button becomes **Create space and task**. The space is made first, the files are kept as a hidden handout, and a real task **Set up this space** is created with those files as inputs; the browser goes to that task page.
- On its own, **Create space** makes the space with the starter pages and copies the files in; the space opens from “Open <name>”.
- The AI way does not hand over by itself: the person presses **Hand over** on the task page (S2.11). The built-in assistant (admin) needs the **Set up admin** three steps (a Mac, answers in Terminal, a yes) and a DeepSeek key — in Vault/a profile or typed on that Mac (S4.4, S4.7, S4.8). In a space made with AI those steps are hidden (S4.9).
- There is **no “script or process” way** in 0.5: the plain path only copies files and starter pages. Option 1 has to be defined by the change.

**What I read as the ask, and what it leaves open:**
- **Default prompt:** the field stands at the top with a default prompt in it, which the person may edit. What the default says is open (e.g. “Set up this space: a home page, …”); is it one default for every space, or one per script / per AI?
- **“modal tạo space mới hiện tại”:** in 0.5 there is no modal to create a space — New space and Create a space open the `/create-space` page, whose form is a card that reads like a modal. I read it as that current form: keep its look and fields but reorder them as prompt → files → how to make, and maybe show it as a modal. Whether it becomes a modal, and what opens it (Home’s Create a space, the space menu’s New space), is for the owner/change to settle.
- **The name:** the ask mentions the prompt and the files but not **Name of the new space**. I read the name as still there (above the prompt, as now); or should the space be named from the prompt’s first line?
- **Option 1 — “script hoặc process có sẵn”:** what are they? A command or script the person already has (in the folder, a template, a recipe), the existing “Create space” process (starter pages + copy), or a playbook that runs after the space is made? How does the person choose (a list, a command line, a file in the folder), and what does running it make? 0.5 has no such option today.
- **Option 2 — AI:** the choices are the built-in one and a local AI such as Claude. Is Claude the only local one, or Claude Code / Codex / any program? For the local AI, “copy the prompt down”: from a dialog (like Open Claude Code, or the admin window text of S4.6) with a Copy button, or the prompt shown in the form to copy?
- **“Tạo task rồi hand cho AI”:** for the built-in one, is the task **Set up this space** created and then handed over by hand (as today), or does the form hand it over itself? For Claude in a window of its own, is the copied prompt the text that joins the space and takes the task (like S4.6) or the plan/instruction text? What state is the task left in?
- **Built-in + DeepSeek key:** where is the key set up — in the same form (a key field / a Vault step), or after creating, on the Set up admin page (S4.4/S4.7/S4.8)? If Vault already has a DeepSeek key and admin already has a profile, skip it? And should the Set up admin steps be reachable from this form and from the new space (S4.9)?
- **After the click:** script way → open the new space? Claude → copy the prompt and leave the task waiting? Built-in → go to the task, or to Set up admin? And the **Start with AI** checkbox goes away.

## C4 — A new agent and the built-in admin are both agents: no separate UI

**Owner, 2 January 2027, 01:12:** “phần A new agent hiện tại UI đang khác với The built-in admin cùng là agent, đáng lẽ không nên có sự phân biệt”

**In short:** the **A new agent** UI (S3.1) and **The built-in admin** (S3.2) differ, though both are agents. There should be no distinction between them in the UI: the built-in admin is an agent like any other, and a new agent goes through the same agent UI.

**Steps:** S3.1 (A new agent), S3.2 (The built-in admin); and where the same difference shows in part 4: S4.2–S4.4 (New agent form → marketplace → Set up researcher) against S4.7/S4.9 (Set up admin only on All pages; admin’s page says Not started yet and Start it). This compares the screens as walked; admin’s Settings tab was not opened, so not every row is compared.

**What the two UIs look like today (from the walk):**
- **A new agent** opens `/people?new`, an editor page **New agent** with “Writing. Esc when done”: **Name of the agent**, **With** (Claude Code; Codex; Another program), **Profile** (Default), **What should it take care of?**, the presets researcher/writer/builder, “One that I already have”, and **Bring it in** / **Let admin write its handbook**. A new agent’s page then shows **With** (Claude Code or DeepSeek Harness) and **Profile**; a preset (researcher) opens **Set up researcher** at once; a window agent (writer) is started with **Start it** → a text to paste into a new Claude Code window; its Settings has **In a window [Open Claude Code]**, Starts, May, On trial.
- **The built-in admin** comes with every space from the first day and has no New agent form. Its page `/agents/admin` shows **Not started yet**, **Profile Default**, **Start it**, “Helps the people of this space to begin, and keeps it in order.”, Its pages (Handbook, New page), **Write to admin** + Send; there is **no With row** and no “In a window”. Its **Start it** gives a text for a window of your program; its **Set up admin** three steps (the same page as Set up researcher: Choose the Mac → Answer there → Say yes) are on All pages, not on its own page; in a space made with AI they are hidden (S4.9).
- The three-step Set up page is shared, but admin gets a few lines by name inside it (“admin looks through this space each morning…”, “Comes: At once, and then each morning at 06:00 UTC”), and its yes is “Yes, start admin”, where a writer or researcher says yes on the handbook page (“Your yes”).

**What I read as the ask, and what it leaves open:**
- **One agent page and one agent flow for all agents:** the built-in admin should be shown and handled like any other agent — the same properties (With, Profile, Model key), the same tabs and settings, the same way to say yes and to start/set it up. What may differ is what the agent really is and does (its handbook, its round, its place in the space), not a separate UI. A new agent should not get a different flow just because it is not built in.
- **The form / the way in:** should the built-in admin also appear through the same “new agent” way (e.g. a **With** choice “Built-in” or preselected), or should the New agent form become the one agent way for both? Today the New agent form is an editor page (“Writing. Esc when done”) and admin has no form.
- **Which difference to remove first:** (a) admin’s page has no **With** row, where a new agent shows With; (b) **Start it / Set up**: a preset agent is set up by itself (three steps on a Mac), a custom agent works in a window, and admin’s page only offers Start it (window text) while its Set up admin sits on All pages (S4.9); (c) where the yes is given: inside Set up admin (“Yes, start admin”) for admin, on the handbook page (“Your yes”) for writer and researcher; (d) “In a window [Open Claude Code]” shows for window agents but not for admin, whose window way is the “Let it work in a window of my own” link.
- **Special words vs special UI:** keep admin’s own handbook and its round/Comes lines (they say what admin is) inside the same frames as other agents? And should **Set up admin** move onto the admin’s page like **Set up researcher** for a preset, so a newcomer finds it there, including in the space made with AI (N20)?
- **New agent form details:** if the built-in admin is just an agent, does **New agent** offer it, or is it already there and cannot be added twice? Should the **With** menu and the way to start (on a Mac by itself, or in a window) be the same choices for admin and for every agent?

## C5 — Access and the agent’s profile are too complex; maybe no profile concept

**Owner, 2 January 2027, 01:17:** “phần Access: Vault, Models, Profiles An agent's profile and “In a window” đang thiết kế quá phức tạp, có thể không cần concept profile nữa”

**In short:** the **Access** area (Vault, Models, Profiles) and the agent’s **Profile** and **“In a window”** are designed too complicated. The profile concept may not be needed any more.

**Steps:** S3.4 (Access: Vault, Models, Profiles), S3.5 (An agent’s profile and “In a window”); and in part 4 the same thing: S4.8 (the DeepSeek key by hand: Vault → Models Smart → Profile Researcher → Assign an agent → Open Claude Code with Researcher), the profile/key lines in S4.4 and S4.7 (“Its model key is in the vault. If its profile has none yet, it asks for one on that Mac…”), and N19 (two homes for the key, and no line joins them). It also meets C4: the **Profile** row on every agent’s page and the **Profile** field in the New agent form would go with the concept.

**What is there today (from the walk and docs):**
- **Three pages under Settings → Access:** **Vault** (provider keys such as DeepSeek; services GitHub, Stripe, Slack, Notion, Postgres; secrets and values), **Models** (providers; routes with one door and one to eight models in order, falling back; “Router on this Mac”; today’s tokens and calls), **Profiles** (a named thing with one model route, the services/secrets/values an agent gets — in its environment or only to its tools — and the hosts it may reach; **Default** for every agent without its own; a used profile cannot be removed; changing a profile changes every agent that uses it).
- **To make one agent work in the walk, a person went through:** Settings → Vault (DeepSeek key) → Models (New route **Smart**, `deepseek-flash`) → Profiles (New profile **Researcher**, route Smart) → **Assign an agent** (researcher) → then the agent’s page: **Profile** Researcher · Smart, **Model key** “Saved. The router adds it to model calls; the agent never sees it.”, **In a window [Open Claude Code]** → the dialog **Open Claude Code with Researcher**: `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN`, the warning that Claude Code runs outside Factkeep’s wall, and `factkeep launch researcher -- claude` with Copy command. That is five places (Vault, Models, Profiles, Assign, the dialog) to give one agent a key and a model.
- **The runner is the other way:** with a route and a saved key in the agent’s profile, `factkeep runner setup` asks no key on the Mac and one question fewer; without a profile it keeps the key on the Mac (S4.4 step 2, N19). A window launch takes its route, keys and hosts from the profile (`factkeep launch <profile> -- claude`); the router adds the provider key, the agent never holds it.
- **The same aim is spread out:** a key (Vault), a route (Models), a named bundle of route + grants + hosts (Profiles), an assignment (agent or Default), the agent’s page (Profile, Model key, In a window), and the launch dialog. The key can also live on the Mac. A newcomer has to learn what a route, a profile, Default, and a profile assignment are before an agent can answer.

**What I read as the ask, and what it leaves open:**
- **Fewer concepts for a new person:** a space should let someone put in a key and pick a model for an agent without a separate **profile** layer to create, name, grant and assign. The capability should stay: the provider key is never shown to the agent (Factkeep adds it), an agent gets only what it may use, and hosts stay limited. Consider removing the profile concept and folding its job into the agent (or into Vault + Models).
- **What stays, what goes:** Vault keys stay? Models routes stay (the fallback is worth something), or does “Models” become simply picking a provider/model (DeepSeek, Anthropic, OpenAI…)? If profiles go, where do an agent’s **route**, **services/secrets** and **hosts** live — on the agent’s own page (a Model / Access part of its Settings), or one per-space choice that every agent gets, with an override on the agent where needed? What happens to **Default**?
- **Several agents, different needs:** e.g. one agent on DeepSeek, another on Anthropic; a window agent with GitHub. Without profiles, is the model chosen per agent in its Settings (or when it is created, **With**)? Or is one model route for the whole space enough for this release, with per-agent only for services?
- **The window way:** without profiles, what does **In a window** show and copy — `factkeep launch <agent> -- claude` from the agent’s page, or the agent’s settings, or a simpler “Open Claude Code” after choosing the model/keys on the agent? Does the copy-command + env-list dialog stay, or does opening a window get a simpler form?
- **The runner:** does `factkeep runner setup` take the model and key from the agent (Vault key + route chosen on the agent), and ask for the key on the Mac only when there is none? Does it still ask the questions the profile answered (privacy, download, key, limit)?
- **The DeepSeek key:** is it entered only in Vault (or only on the agent), and does the setup page point at it (N19)? If there is no profile, the sentence “Its model key is in the vault. If its profile has none yet…” needs a new, simpler form.
- **What profile holds that must not be lost:** a tools-only secret never reaches the agent; reserved environment names are refused; a host of a model provider is not granted; a used profile is not removed; changing access changes the agent at its next start. Wherever that goes, those rules need a home. Existing spaces have routes and profiles; the change should say what happens to them.
