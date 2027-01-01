# Design

## The three starter pages

\`crates/server/src/seed.rs\` fills a new space through \`Folder::add_space\`, in the name of the person who makes it: it pushes the pages and approves each of them. It already writes \`handbook/how-we-work\` (“How we work here”) and the folder of the built-in \`agents/admin\`. This change adds two pages to the same push, in \`handbook/\` because the handbook is the place that holds for every person and every agent in the space:

| Key | Title | What it is for |
| --- | --- | --- |
| \`handbook/about\` | About the company | What the company does, who it serves, how it makes money, what must never happen, what it is not |
| \`handbook/how-we-work\` | How we work here | The existing page: where a claim comes from, a person says yes, keep secrets out; what we want, who decides, what must never happen |
| \`handbook/offer\` | Products and services | What is offered, to whom, what it costs and where the price page is, what is not offered |

Each new page is written like \`how-we-work.md\`: short headings and questions under **To fill in**, in the voice of a page that the company keeps, not a template of invented facts. No price, date, client name or example number stands in them. The person can change or remove any of them as an ordinary page; nothing restores the old words. Only a new space gets them: \`add_workspace\` (a bare workspace) and spaces that already exist are untouched, because no migration runs on open.

**Rejected:** a seeded demo space or invented example pages. They put fiction in the person's store, blur what is theirs, and the tour already rejected that. **Rejected:** showing the old handbook only. It answers “who decides what” but not “what do we do”, and \`handbook/how-we-work\` was hidden in a personal space anyway. **Rejected:** a top-level \`company/\` folder in the person's own Pages. The Company places are read by Factkeep itself (\`handbook\` is apart, and kinds, views and policies hang there); a second Company in Pages would make two places claim the name, and the Home would list it as a page of the person's own, ending the first-day state that the tour and notes import rely on.

## Company at the side of a personal space

\`web/app/frame/side.tsx\` draws \`<Company />\` only when the space is not personal today. The change keeps \`<Company />\` for every space and keeps the Team group hidden in a personal space (\`isPersonal !== true &&\` around Team only). \`Company\` itself reads \`placesIn("")\`: in a new space it draws **Handbook** (the folder with its pages), **Policies** and **Mandates** (both stand before their first page, as before); Kinds, Views and Skills appear when they exist, as in a team space. A personal space therefore reads Home, Today, Graph, Pages, Company (Handbook, Policies, Mandates), then Settings at the foot; Team (Members, Tasks, Journal) stays away.

This follows the reversible condition written in \`open-without-setup/design.md\`: “a single person with policies or a handbook but no agents or folders needs those rows at the side; then show Company when any of its pages exists”. Showing it always in a personal space is simpler and truer now that every new space has a handbook page. **Rejected:** showing only the Handbook row and hiding Policies and Mandates in a personal space. \`Company\` is one list with one meaning; a second variant of it would drift, and Policies and Mandates are where a solo person gives their first agent a limit. **Rejected:** a setting to show the Team group. The owner asked for Company, not for a setup screen.

## Home of a new space

\`web/app/welcome/index.tsx\` keeps its \`isNew\` as it is: no places outside the apart keys (handbook, policies, mandates, types, views, skills, agents). With the starter pages in \`handbook/\`, a new space is still “new”, so **Welcome to Factkeep**, **Write a page**, **Get started** (the tour, **Bring in notes**, **Create a space**) and the quiet everyday links behave as before. Home reads \`placesIn("handbook")\` as well. When \`isNew\` and that answer holds pages, it shows a **Company** section between the welcome and **Get started**:

- the heading **Company**, in the same small caps as **Your pages**;
- one quiet line: “Start here. Every person and helper in this space reads these; fill them in as you go.”;
- a list of the handbook pages, each with its sign and title, linking to the page by the same \`addressOf\` and \`lookOf\` as \`Your pages\`.

A space with a page of its own (not apart) shows **Your pages** and no Company section; the Company lives at the side. **Rejected:** keeping the starter pages out of Home and only in the side list. The owner named the opening screen; a sidebar row alone would leave Home as it is. **Rejected:** listing the handbook pages inside **Your pages**. They are not the person's own pages; the separate section says what they are and keeps \`isNew\` and the tour's two Homes intact. **Rejected:** a new “starter” kind, a flag on pages or a setting. Nothing in the store needs to remember a page is a starter: the starter pages are the handbook's pages, and the person may keep or change them.

## What would reverse it

- If a new space's Company pages feel like a tutorial that never goes away, add a way to hide them from Home or remove the starter pages together when the person writes their first page; the Company group stays.
- If a solo person's side list feels heavy with Policies and Mandates, split Company for personal spaces or hide rows with no content; the handbook and starter pages stay.
- If starter pages are wanted in spaces that already exist, a versioned seed (a marker in the space) would add them once, never restoring a page the person removed.
- If people want to choose what their space starts with, replace the fixed seed with a small set of starter sets chosen at first open; the Company section and the three pages are the first set.
