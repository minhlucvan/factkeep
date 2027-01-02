# first-day Specification

## Purpose

First open and every day in a personal space: the space already exists, Home is where a person writes and continues, and the frame stays calm until a team, an assistant or a folder is asked for.

## Requirements

### Requirement: The first open is already a space
On a computer where the desktop app has never run, opening the app SHALL make one local space, sign the window in, and show Home. It MUST NOT ask for a folder, a name, a terminal, a code, a key, an agent or a checklist before the person can write. On every later start it SHALL show the same space and still ask for none of these.

#### Scenario: The first open asks nothing
- **GIVEN** a clean data folder of the desktop app, and no `factkeep` on `PATH`
- **WHEN** the app is opened
- **THEN** the window shows Home in a local space, and no folder chooser, form, terminal prompt, code field, key or setup checklist appears

#### Scenario: A returning window lands on Home
- **GIVEN** a local space that holds a page
- **WHEN** the app is opened again
- **THEN** the window is at Home, the page is still there, and no setup is shown

### Requirement: A space made in a browser opens Home without an agent step
The one-time link that `factkeep server new` prints SHALL sign this browser in, make the first space named “My space” with its person “You”, and land on Home. The page behind the link MUST NOT show a form, a key, an admin prompt, a code or a folder instruction. The desktop app SHALL pass the computer's name and still make “My space”; a name or title it sends that cannot be used SHALL fall back to “You” and “My space”.

#### Scenario: A space made in a browser opens Home
- **GIVEN** a server with no space and its first-space link
- **WHEN** a person opens the link
- **THEN** the answer signs the browser in as “You” in “My space” and leads to Home, with no form, key, ready page or admin prompt

#### Scenario: The first page has nothing to fill in
- **GIVEN** a server with no space and its first-space link
- **WHEN** the page behind the link is opened, without the code
- **THEN** no field for a name, a space or a key stands on it, the code is not in the page, and one script of the server sends the code in the link on

### Requirement: A browser without a session is asked for the owner's link
The sign-in page SHALL NOT ask for a key, an email, a passcode or a passkey. A browser that is not signed in SHALL get a page with no field that says Factkeep has no accounts yet and asks the person to open or ask for the sign-in link that the space's owner sent. A sign-in link SHALL carry its secret behind `#`, which the page sends on; a good key SHALL still sign the browser in.

#### Scenario: A browser that is not signed in is asked for a link
- **GIVEN** a server and a browser with no session
- **WHEN** the browser opens the app or the sign-in page
- **THEN** the page has no field for an email, a passcode, a key or a name, says that Factkeep has no accounts yet, and asks the person to open or ask for the sign-in link that the space's owner sent

#### Scenario: A sign-in link signs the browser in
- **GIVEN** a person and the secret that a sign-in link the owner sent carries behind `#`
- **WHEN** the page sends that secret in its hidden form
- **THEN** the browser is signed in with a cookie scripts cannot read, and the page never shows the secret

### Requirement: No account, sign-in, key or assistant setup stands in the first day
The desktop app SHALL work with no account, sign-in or key. A new personal space's Home MUST NOT show a sign-in form, a key, an account prompt or an assistant setup entry. A key for another device and an assistant setup are advanced choices, reached from Settings, never from Home.

#### Scenario: No account, key or assistant stands in the first day
- **GIVEN** a fresh desktop app and a new personal space
- **WHEN** Home opens
- **THEN** no sign-in form, key, account prompt or “Add an assistant” entry appears, and “Write a page” is offered

### Requirement: Home is where a person writes and continues
Home SHALL offer one action that makes a page and opens it for writing, and SHALL list the person's own pages and folders. In a space with no page of its own other than the starter page Start here, it SHALL also show the pages of the Company handbook under a **Company** heading before **Get started**, with Start here under **Your pages**. It SHALL show what waits for the person only when at least one thing waits, and MUST link to Today then. A person who may only read MUST see no writing action.

#### Scenario: Home offers a page and lists the pages
- **GIVEN** a personal space with a page titled “Prices”
- **WHEN** Home is opened
- **THEN** it has a “Write a page” action and lists “Prices”, with no waiting section when nothing waits

#### Scenario: What waits shows only when something waits
- **GIVEN** Home and two things waiting for the person
- **WHEN** Home is opened
- **THEN** Home says that two things wait and links to Today

#### Scenario: Someone who may only read
- **GIVEN** a person who may only read
- **WHEN** Home is opened
- **THEN** there is no “Write a page” action, and the pages are still listed

### Requirement: A personal space has a calm frame
A space with one person, no assistant other than the built-in `agents/admin`, and no connected folder SHALL show a calm side list and space page: no Team group, the Company group with the Handbook and its pages, Policies and Mandates, no four-step “Set up” checklist, no “Set up this space” link and no list of who is here. A space with another member, an added assistant or a connected folder SHALL keep those as before.

#### Scenario: A personal space has a calm side list
- **GIVEN** a personal space
- **WHEN** the side list is drawn
- **THEN** it has Home, Today, Graph, the pages, Company (Handbook, Policies and Mandates) and Settings, and no Members, Tasks or Journal, and no setup checklist

#### Scenario: A team space keeps its frame
- **GIVEN** a space with another person or an added assistant
- **WHEN** the side list and the space page are drawn
- **THEN** Members, Tasks and Journal stand at the side, the Company pages are reachable, and the setup checklist is unchanged

#### Scenario: A page in a personal space carries no draft or approval line
- **GIVEN** a personal space, and a page that its one person wrote
- **WHEN** the page is open
- **THEN** no “Draft, only you wrote here”, no “Nobody has approved it yet” and no “Approve” button stand below its title
