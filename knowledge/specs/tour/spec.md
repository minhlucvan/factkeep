# tour Specification

## Purpose

An optional, three-minute walkthrough from Home that helps a person understand pages, history and approvals without adding data or setup to their space.

## Requirements

### Requirement: Home offers a three-minute tour without crowding the everyday page
A new space's Home SHALL show a **Get started** section with a **Take the 3-minute tour** link to `/tour`. A space with a page of its own SHALL list its pages first and keep a quiet **Take the 3-minute tour** link below them, with no Get started section. The tour entry MUST NOT add an account, sign-in, key, folder or assistant setup.

#### Scenario: A new space offers the tour
- **GIVEN** a new personal space
- **WHEN** Home is opened
- **THEN** Get started stands with “Take the 3-minute tour” linking to `/tour`, and no account, sign-in, key or assistant setup appears

#### Scenario: A returning space keeps the tour within reach
- **GIVEN** a personal space with a page of its own
- **WHEN** Home is opened
- **THEN** its pages are listed before a quiet tour link, and no Get started section stands there

### Requirement: The tour asks for nothing
The tour SHALL be a read-only guide over the app. It MUST NOT ask for an account, sign-in, key, folder or assistant. Opening any step MUST NOT ask the space for data, send an action or a request, or add a page; the step's own picture is the only file it loads. Someone who may only read SHALL be able to take every step and MUST see no write or create action: no Write a page, Bring in notes, Hand work or Create a space, and no Write your first page at the end.

#### Scenario: The tour asks for no setup
- **GIVEN** the tour
- **WHEN** any of its six steps is drawn
- **THEN** no sign-in form, key, account prompt, assistant setup or marketplace link appears, and there is no form to send

#### Scenario: The tour adds no page and sends no request
- **GIVEN** the tour and a space whose answers and actions would record any use
- **WHEN** every one of its six steps is drawn
- **THEN** the space is asked no question and sent no action, no page is added, and no request is made

#### Scenario: Someone who may only read can take the tour
- **GIVEN** a person who may only read
- **WHEN** each of the six steps is drawn
- **THEN** every step is there with its picture and text, the write and create Try its stand nowhere, Write your first page is not offered, and Search, History, Today, Settings and Back to Home are offered where each belongs

### Requirement: The tour is six steps with a picture, a text and a Try it
The tour at `/tour` SHALL show six value-first steps in order: Write a page, Find anything, Look back, Bring in notes, Ask a helper, Make it yours. Each SHALL show a real picture of the app, two to four sentences on what the person can do and why, and a **Try it** action. It SHALL show “Step n of 6 · about 3 minutes”, a clickable step index, Skip tour to Home, Back, and Next before the last step; no EXAMPLE box or principle-only step.

#### Scenario: The tour starts at Write a page
- **GIVEN** the tour
- **WHEN** it is opened
- **THEN** it says “Step 1 of 6” and “about 3 minutes”, starts with Write a page, links Skip tour to Home, has a disabled Back and offers Next

#### Scenario: The tour has six steps in order
- **GIVEN** the tour
- **WHEN** each of its six steps is drawn
- **THEN** it says “Step 1 of 6” through “Step 6 of 6” and its headings are Write a page, Find anything, Look back, Bring in notes, Ask a helper and Make it yours, in that order

#### Scenario: Every step has a picture, a text and a Try it action
- **GIVEN** a person who may write and manage the space
- **WHEN** each of the six steps is drawn
- **THEN** the step has a picture from `/built/tour-<n>-<name>.webp` with alt text, two to four sentences of text and one Try it action

### Requirement: Every Try it opens the real feature
A **Try it** SHALL open the real thing it names, as a link to the real address or the same action as the app's own control: Write a page via `useNewPage`; Find anything: Search; Look back: `/pages/start-here?panel=history`; Bring in notes: `/bring-in`; Ask a helper: Hand work and Today; Make it yours: `/home?create-space` and Settings. Opening a step MUST NOT perform its action. Someone who may only read SHALL see only Search, History, Today and Settings.

#### Scenario: Each Try it opens the real action
- **GIVEN** the tour and a person who may manage the space
- **WHEN** a step is drawn
- **THEN** its Try it is the same writing, finding, hand-over or settings action or the real link for that feature

### Requirement: A page address can open its History
A page address with `panel=history` SHALL open the panel beside the page on History when the page is shown. The rest of the address SHALL stay for the page, and an unknown panel name SHALL open nothing.

#### Scenario: A link opens a page's History
- **GIVEN** a page address with `panel=history`
- **WHEN** the page is opened
- **THEN** the panel stands open on History, the rest of the address is kept for the page, and an unknown panel name opens nothing

### Requirement: The tour ends at Home or a first page
On the last step the tour SHALL offer Back to Home and, to someone who may write, Write your first page; someone who may only read SHALL see Back to Home and no write action. There SHALL be no Next button on the last step and no stored “done” state.

#### Scenario: The tour ends at Home or a first page
- **GIVEN** the last step of the tour and a person who may write
- **WHEN** the step is drawn
- **THEN** Back to Home links to `/home`, Write your first page is offered, and no Next button stands there

### Requirement: The tour's pictures are real captures served beside it
The six pictures SHALL be real captures of the app, kept flat at `web/app/tour/pictures/tour-<n>-<name>.webp`: each a 1200×750 WebP of at most 80 KB, at most 400 KB together. The app SHALL serve each at `/built/<name>` as `image/webp` under the app's own CSP to a signed-in session only. The pictures MUST NOT enter the Vite manifest or the first load.

#### Scenario: The tour's pictures are real captures kept beside it
- **GIVEN** the six source files beside the tour
- **WHEN** the app is built and the pictures are read and requested
- **THEN** each file exists as a 1200×750 WebP within the size budget, each is in the app and answers a signed-in request with `image/webp`, and a signed-out request is refused

#### Scenario: The pictures stay out of the first load
- **GIVEN** the app's first-load page
- **WHEN** it is requested by a signed-in person
- **THEN** it names no `.webp` picture and none of the six tour pictures
