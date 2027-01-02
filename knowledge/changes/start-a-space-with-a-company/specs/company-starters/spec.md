# Spec Delta

## Purpose

What a new or blank space opens with: a Company group at the side, a small handbook of starter pages and one page of the person's own to begin with, so the first day has something to open and fill in, with no invented fact and no setup.

## ADDED Requirements

### Requirement: A new space starts with the Company pages
A space created in Factkeep SHALL come with a handbook of three starter pages, approved in the name of the person who made it: **About the company** (`handbook/about`), **How we work here** (`handbook/how-we-work`) and **Products and services** (`handbook/offer`). A starter page SHALL hold only questions and guidance to fill in, and no invented fact, price, name or number. They SHALL be ordinary pages that the person may change or remove.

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

### Requirement: A new space starts with a page of your own
A space created in Factkeep SHALL also come with one page of the person's own, **Start here** (`start-here`), approved in the name of the person who made it. It SHALL hold only questions and guidance to fill in, and no invented fact, price, name or number. It SHALL be an ordinary page that the person may change or remove.

#### Scenario: A new space starts with a page of your own
- **GIVEN** a new space
- **WHEN** its pages are read
- **THEN** it has Start here (`start-here`), approved in the name of the person who made it and readable by everybody in the space

#### Scenario: The page of your own asks, and invents nothing
- **GIVEN** the starter page Start here of a new space
- **WHEN** its text is read
- **THEN** it asks what to fill in, and holds no price, date, client name or other invented fact

### Requirement: A blank space gets the starter pages once
A space with no page of its own that was not made with the starter pages SHALL get the missing three Company pages and Start here the first time a person opens it in the app, in the name of the first person who may manage it or else the first person with a key. A key or an agent alone SHALL NOT fill it. The space SHALL then be marked, and the mark SHALL stay in a backup. A space with a page of its own SHALL get none, and a removed starter page SHALL never come back.

#### Scenario: A blank space gets the starter pages once
- **GIVEN** a workspace made by `factkeep server workspace add`, with no pages and no starter mark
- **WHEN** a person with a key first opens it in the app
- **THEN** the handbook lists About the company, How we work here and Products and services, Start here stands in the person's own pages, each is approved in the person's name, and opening the server again adds no second copy

#### Scenario: A key alone does not fill a blank space
- **GIVEN** a workspace made by `factkeep server workspace add`, with no pages and no starter mark
- **WHEN** a program lists its pages with a key, without the app
- **THEN** no page is added and the space is not marked

#### Scenario: A space that already has a page of its own gets none
- **GIVEN** a space with a page titled “Prices” and no starter mark
- **WHEN** it is opened
- **THEN** its pages are as they were: no Company page and no Start here is added

#### Scenario: An old space with only a handbook page completes the set
- **GIVEN** a space whose only page is the handbook page How we work here, and no starter mark
- **WHEN** it is opened
- **THEN** About the company, Products and services and Start here are added, and How we work here keeps its words and its version

#### Scenario: A removed starter page does not come back
- **GIVEN** a space with the starter mark and its starter pages
- **WHEN** its person removes Start here and a Company page, and the server is opened again
- **THEN** the removed pages stay gone and the others keep their words

### Requirement: A personal space keeps Company at the side
A space with one person, no assistant other than the built-in `agents/admin` and no connected folder SHALL show the Company group in its side list, with the Handbook and its pages, Policies and Mandates. Its Team group SHALL stay hidden.

#### Scenario: A personal space keeps Company at the side
- **GIVEN** a personal space with its starter pages
- **WHEN** the side list is drawn
- **THEN** Company stands there with Handbook, Policies and Mandates, and no Members, Tasks or Journal stand at the side

#### Scenario: A team space keeps its Company as before
- **GIVEN** a space with another person or an added assistant
- **WHEN** the side list is drawn
- **THEN** Company and Team both stand there as before

### Requirement: A new space's Home shows its Company pages
Home SHALL show a **Company** section listing the pages of the handbook, below the welcome and **Write a page** and before **Get started**, when the person has no page of their own other than the starter page Start here; it SHALL list Start here under **Your pages** when it is there. A space with a page of its own beyond Start here SHALL show no Company section on Home.

#### Scenario: A new space opens on its Company pages
- **GIVEN** a new personal space with its starter pages
- **WHEN** Home is opened
- **THEN** Your pages lists Start here, a Company section lists About the company, How we work here and Products and services before Get started, and Welcome to Factkeep, Write a page and the tour are still there

#### Scenario: Start here does not take the Company away
- **GIVEN** a new personal space with its starter pages and no other page of its own
- **WHEN** Home is opened
- **THEN** Your pages lists Start here, and the Company section and Get started are still there

#### Scenario: A page of the person's own takes the Home back
- **GIVEN** a personal space with its starter pages and a page titled “Prices” of its own
- **WHEN** Home is opened
- **THEN** Home lists Start here and “Prices”, has no Company section, and keeps the tour within reach
