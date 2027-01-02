# Design

## Context

Home is now a calm, key-free page with one writing action, the person's pages and only real waits (`open-without-setup`). It has no map of the rest of the system. The owner asked for **Welcome to Factkeep / GET STARTED** back and for either a demo space or a three-minute walkthrough. The app is a single React shell that draws a part per address; the server lists those addresses in `PAGES_OF_APP` and hands the same list to the app. Home's first load is close to its 200 KB budget, and the web tests render static markup rather than driving a browser.

## Goals / Non-Goals

**Goals:** a short, friendly explanation of pages, history and approvals; one visible way in from Home; a real ending that writes a first page or returns Home; no account, key, folder or assistant setup; no change to the person's data; a read-only person can take it.

**Non-Goals:** teaching every feature, seeded sample content, interactive approval demos, saved progress or “seen” state, keyboard shortcuts of its own, and a public unauthenticated tour.

## Decisions

### A routed page at `/tour`, not a modal or a seeded demo space

The tour is an ordinary app page inside the real Frame, at `/tour`, opened by a link from Home. It shows the actual sidebar and page chrome, can be linked to and reached with browser back and forward, and needs no overlay focus trap or Escape handling. `web/app/app.tsx` adds a lazy `TOUR` part, so the tour's code is not in Home's first-load chunk.

**Rejected:** seeding a demo space on first start. It would put invented pages in the person's store, need a clean way to hide or remove them, and blur what is theirs. The owner allowed either a demo space or a walkthrough; the walkthrough comes first. **Rejected:** a modal wizard over Home. It hides the frame, adds focus and Escape code, and cannot be linked to. **Rejected:** a public `/demo` outside the app. There is no public cloud service yet, and the first-day problem is a signed-in person on Home. **Reversible if:** people want to write and say yes inside a sample without touching their own pages; then add a clearly marked demo space as its own change and keep `/tour` as the introduction.

### Five fixed steps, copy first, labelled examples

The steps are Welcome to Factkeep, Write anything, Every page keeps its story, Helpers ask first, and Make it yours. They move from the simplest act (writing) to the system's promise (history and approvals) to what is optional. Each step has a short lead and at most three compact points; steps 2–4 carry a small **Example** card drawn from the real app's vocabulary: the page “Tea notes”, a History list, and a change waiting in Today. The examples are static text, not buttons, so they never pretend to approve or write anything. Step 5 names Home, Search (⌘K), Pages and favourites, and ends with **Write your first page** or **Back to Home**.

The copy avoids “account” and “key” as walls. It may say the desktop is free and needs no sign-in, matching the first-day promise. It names the real places a person will meet: Today for approvals, History beside a page, and Pages in the side list. The last step's write action uses `useNewPage()`; that hook is absent for someone who may only read, so the button is not drawn for them. Links use `useGoing().link()` so a space prefix stays in front.

**Rejected:** an interactive fake page or fake approval. It would invite clicks that either do nothing or write into the person's real space, which the spec says the tour must not need. **Reversible if:** the tour shows low understanding in use; then add one optional real action inside a dedicated demo space, not inside the tour.

### Two Homes: a first day and an everyday page

Home adapts without a stored mode. A new space (no page of its own; its starter pages stand under Company) gives the tour the stage: after the welcome and **Write a page**, a **Get started** section shows a single bordered card with a yellow sign, **Take the 3-minute tour**, one line of what it covers, and an arrow. A space with pages is an everyday Home: the greeting and the pages stay first, and a quiet line below them says **Take the 3-minute tour**. The tour stays one click away without turning every return into an onboarding screen. There is no new preference, server field or “seen” flag.

**Rejected:** showing Get started on every Home. It makes an everyday page read like a setup screen and competes with the person's own content. **Rejected:** hiding the tour after the first visit. There is no preference for it and people should be able to find it again. **Reversible if:** a stored “seen” mark is wanted; then the first-day card can also retire and the tour can move under Help.

### Position and read-only behaviour

A small progress line, “Step n of 5 · about 3 minutes”, and an always-available **Skip tour** link to Home sit at the top. Back and Next sit at the bottom; Back is disabled on the first step, and the last step replaces Next with its ending actions. The person may only read: every step is still available, the last step shows Back to Home and no write button. No tour state is stored. The `startAt` prop is only for tests to draw the last step and the read-only ending; the app always starts at step one.

### Keys, data and the server route

The tour adds no keyboard listener: the repo's keys check keeps global shortcuts in `commands.json`, and plain buttons and links work for everyone. It reads no answer and sends no request. `/tour` is added to `PAGES_OF_APP`, `is_page`, the people-only text route, and the server's app-route test, in the same order as the app's list. No dependency, image or contract change is needed; its CSS uses the existing tokens.

## Risks / Trade-offs

- **The copy drifts from the real screens.** → Use only existing labels (History, Today, Pages, ⌘K, Write a page), and review the tour on the real app after the build. The spec tests pin the structure and read-only ending, not every word of explanation.
- **Three minutes becomes ten.** → Five short steps, at most three compact points, and examples that can be skimmed. The step count and time estimate are part of the spec.
- **First load crosses 200 KB again.** → The tour is a lazy part; Home gains only its link markup and a few styles. `cargo xtask app` must print the budget without an error.
- **Home feels busier.** → The card sits below the person's pages, under a small heading, and has one action. Returning users see their pages before it.
- **Route lists drift between server and app.** → Update `PAGES_OF_APP`, `is_page`, the text route and the route test together; the app build follows the same list.

## Migration Plan

No data migration. Add the tests and route first, then the tour part and the Home card. Rollback removes the Home card, the `/tour` part and the server route entry; no stored data needs repair. The change is archived with the release, not before the owner's go.
