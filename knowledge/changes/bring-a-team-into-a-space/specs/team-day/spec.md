# Spec Delta

## ADDED Requirements

### Requirement: Today shows what is for this person
Today SHALL show what needs the yes of this person, what agents ask, and what others changed since they last looked. It MUST be worked out from what is stored, and hold no messages of its own.

#### Scenario: Work is finished
- **GIVEN** a result that waits, a question of an agent, and a page that an agent changed
- **WHEN** a person opens Today
- **THEN** each stands in its part, with who and when, and leads to the page

#### Scenario: A folder came in
- **GIVEN** a round of the folder that brought 3,000 pages
- **WHEN** a person opens Today
- **THEN** it is one line, and none of these pages waits for a yes

#### Scenario: An approved page changed
- **GIVEN** a page that came from the folder, and that a person approved
- **WHEN** it changes, here or by the folder
- **THEN** the change waits for a yes, and does not hide in the line of the folder

#### Scenario: A person changed what they approved
- **GIVEN** a page that a person approved and that only this person changed since
- **WHEN** this person and another one who may approve open Today
- **THEN** it waits for the yes of the other one, and the first is not asked

#### Scenario: A person signs in
- **WHEN** a person signs in, and followed no link to another page
- **THEN** they are on Today. A program that reads the first address still gets the board as text

#### Scenario: A person has work to give
- **WHEN** a person who may approve looks at Today, or at the page of an agent that does tasks
- **THEN** a new task is one press away, and from the page of an agent it is for that agent

#### Scenario: Someone who cannot say yes
- **WHEN** a person who only writes opens Today
- **THEN** nothing stands under what needs a yes

#### Scenario: Two people
- **WHEN** one person has seen a change
- **THEN** it is still new for the other

### Requirement: The journal shows who did what
The journal SHALL show what was done, learned and asked, with the name, the space and the page of each. It MUST NOT be possible to write or change an entry.

#### Scenario: A day of three agents
- **GIVEN** a day on which agents finished work, answered, asked and learned
- **WHEN** a person opens the journal, and asks for one agent
- **THEN** each act is there once, the newest first, and then only those of that agent

#### Scenario: A folder brought many pages
- **GIVEN** a round of the folder that brought many pages
- **WHEN** a person opens the journal
- **THEN** it calls them so many pages from that folder, as Today does, and not by the title of one of them

#### Scenario: Someone changes how a collection is shown
- **WHEN** an agent changes the views of a collection, alone or as part of a task
- **THEN** Today has no news of it, and the journal has one entry with the words "changed how it is shown" and no page

#### Scenario: Nobody did anything
- **WHEN** an agent only looked for work
- **THEN** the journal has no entry for it
