# Start a space with a Company and starter pages

## Why

A new personal space opens on a Home that says “Welcome to Factkeep” and offers a way to write, and a side list whose only pages are none. The owner looked at it on 1 January 2027 and said it still felt empty: “màn mở đầu khi user mới mở app vẫn hơi trống, có lẽ nên có phần company và 1 hoặc vài page starter cho dễ trống”. There is nothing to open or fill in, and the handbook that every space already gets (\`handbook/how-we-work\`) is hidden in a personal space by the calm frame. A first day that shows what a company keeps here, and gives a few honest pages to fill in, makes the space easier to start without inventing anything for the person.

## What Changes

- **A new space comes with a Company handbook of three starter pages.** Beside \`How we work here\` (\`handbook/how-we-work\`), which every new space already gets, the seed writes **About the company** (\`handbook/about\`) and **Products and services** (\`handbook/offer\`), approved in the person's name. They hold prompts to fill in, no invented facts, prices or names; they are ordinary pages that can be changed or removed.
- **A personal space keeps the Company group at the side.** The calm frame hides the Team group still; Company stands with the Handbook (its pages), Policies and Mandates.
- **A new space's Home shows the Company pages.** Below the welcome and **Write a page**, and before **Get started**, Home lists the pages of the handbook under a **Company** heading with a quiet line that every person and helper here reads them. The welcome, **Write a page**, the tour, **Bring in notes** and **Create a space** stay. Once the person has a page of their own, Home lists their pages and keeps the Company at the side only.
- **Docs and screenshots follow:** \`docs/desktop.md\` (first start), \`docs/start.md\`, \`CHANGELOG.md\`, and the built web app; \`verification.md\` records the red and green runs.

## Capabilities

### New Capabilities

- \`company-starters\`: the Company section and the starter pages a new space opens with, and how a new space's Home shows them.

### Modified Capabilities

None. The still-open \`open-without-setup\` change owns \`first-day\` and the still-open \`add-a-three-minute-tour\` change owns \`tour\`; their \`Home is where a person writes and continues\`, \`A personal space has a calm frame\` and \`Home offers a three-minute tour without crowding the everyday page\` wording is updated there for the Company section and the starter pages, while every other promise stands.

## Impact

- **Where:** \`crates/server/src/seed.rs\` and \`crates/server/src/seed/{about,offer}.md\`, server tests in \`crates/cli/tests/server/starting.rs\`; \`web/app/welcome/index.tsx\` (Home), \`web/app/frame/side.tsx\` (Company in a personal space), \`web/app/welcome/home.css\`, web tests; \`docs/\`, \`CHANGELOG.md\`, \`crates/review/built\` from \`cargo xtask app\`.
- **No contract shape, route, API, store format, permission, kind or setting changes.** No new direct dependency. No import rule change.
- **Existing spaces are not changed.** Starter pages are written when a space is made (\`Folder::add_space\` through \`seed::fill\`); no migration adds them to a space that already exists.
- **Not in this change:** removing or hiding the starter pages from Home on demand (they are ordinary pages and can be changed or removed); a Company page of its own at Home beyond the handbook; templates chosen by the person; a seeded demo space or invented example content; any change to the tour's five steps or to the Team group.
