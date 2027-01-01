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
