# Tasks

## 1. Contract and records

- [x] 1.1 Write the proposal, design, the \`company-starters\` spec and this list; update the still-open \`first-day\` and \`tour\` wording for Company and starter pages; validate with \`pnpm exec openspec validate start-a-space-with-a-company --strict --no-interactive\`

## 2. Server

- [x] 2.1 Add \`crates/server/src/seed/about.md\` and \`seed/offer.md\` and the two pages to \`seed::fill\`; a new space has About the company, How we work here and Products and services, approved. Tests in \`crates/cli/tests/server/starting.rs\` (or a new server test module): a new space has starter pages; a starter page asks and invents nothing; starter pages are ordinary pages (changed or removed as any page).
- [x] 2.2 No other path changes: a bare workspace and an existing space keep their pages. Tests: the same server test file.

## 3. Web

- [x] 3.1 Home shows a Company section with the handbook pages for a space with no page of its own, before Get started; an everyday Home shows its pages and no Company section. Tests: \`web/app/welcome/index.test.tsx\`.
- [x] 3.2 Side list shows Company (Handbook, Policies, Mandates) in a personal space and keeps Team hidden; a team space keeps both. Tests: \`web/app/frame/side.test.tsx\` (new) or \`personal.test.ts\`.
- [x] 3.3 \`pnpm --dir web test\`; \`pnpm --dir web run types\`; \`cargo xtask app\` (first load stays under 200,000 bytes).

## 4. Docs, gate and commit

- [x] 4.1 Docs and changelog: \`docs/desktop.md\` (first start: Company and starter pages), \`docs/start.md\`, \`CHANGELOG.md\`; \`cargo xtask index\`; \`cargo xtask check\`.
- [x] 4.2 Run the full gate \`cargo xtask verify\` as a managed background job; record red, green and not-run in \`verification.md\`; commit on \`release/0.5\` without push, tag or release.

## Workflow follow-up

- After the owner reads the result, record any decision note if the seed and the Company frame outlive the change, and archive the change with \`cargo xtask archive start-a-space-with-a-company\`.
