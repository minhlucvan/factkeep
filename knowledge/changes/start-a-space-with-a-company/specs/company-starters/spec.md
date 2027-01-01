# Spec Delta

## Purpose

What a new space opens with: a Company group at the side and a small handbook of starter pages, so the first day has something to open and fill in, with no invented fact and no setup.

## ADDED Requirements

### Requirement: A new space starts with the Company pages
A space created in Factkeep SHALL come with a handbook of three starter pages, approved in the name of the person who made it: **About the company** (\`handbook/about\`), **How we work here** (\`handbook/how-we-work\`) and **Products and services** (\`handbook/offer\`). A starter page SHALL hold only questions and guidance to fill in, and no invented fact, price, name or number. They SHALL be ordinary pages that the person may change or remove.

#### Scenario: A new space has starter pages
- **GIVEN** a new space
- **WHEN** its handbook is read
- **THEN** it lists About the company, How we work here and Products and services, each approved and readable by everybody in the space

#### Scenario: A starter page asks, and invents nothing
- **GIVEN** the starter pages of a new space
- **WHEN** their text is read
- **THEN** each asks what to fill in, and none holds a price, a date, a client name or another invented fact

#### Scenario: Starter pages are ordinary pages
- **GIVEN** a new space and its starter page About the company
- **WHEN** its one person changes or removes it
- **THEN** the change is saved like that of any other page, and nothing puts the old words back

### Requirement: A personal space keeps Company at the side
A space with one person, no assistant other than the built-in \`agents/admin\` and no connected folder SHALL show the Company group in its side list, with the Handbook and its pages, Policies and Mandates. Its Team group SHALL stay hidden.

#### Scenario: A personal space keeps Company at the side
- **GIVEN** a personal space with its starter pages
- **WHEN** the side list is drawn
- **THEN** Company stands there with Handbook, Policies and Mandates, and no Members, Tasks or Journal stand at the side

#### Scenario: A team space keeps its Company as before
- **GIVEN** a space with another person or an added assistant
- **WHEN** the side list is drawn
- **THEN** Company and Team both stand there as before

### Requirement: A new space's Home shows its Company pages
Home SHALL show, for a space with no page of its own (no page outside the Company places and the people apart), a **Company** section listing the pages of the handbook, below the welcome and **Write a page** and before **Get started**. It SHALL keep the welcome, the writing action and **Get started** (the tour, **Bring in notes**, **Create a space**). A space with a page of its own SHALL list its pages instead, with no Company section on Home.

#### Scenario: A new space opens on its Company pages
- **GIVEN** a new personal space with its starter pages
- **WHEN** Home is opened
- **THEN** a Company section lists About the company, How we work here and Products and services before Get started, and Welcome to Factkeep, Write a page and the tour are still there

#### Scenario: A page of the person's own takes the Home back
- **GIVEN** a personal space with its starter pages and a page titled “Prices” of its own
- **WHEN** Home is opened
- **THEN** Home lists “Prices”, has no Company section, and keeps the tour within reach
