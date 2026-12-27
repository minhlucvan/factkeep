# Spec Delta

## ADDED Requirements

### Requirement: Today shows what is for this person
Today SHALL show what needs the yes of this person, what agents ask, and what others changed since they last looked. It MUST be worked out from what is stored, and hold no messages of its own.

#### Scenario: Work is finished
- **GIVEN** a result that waits, a question of an agent, and a page that an agent changed
- **WHEN** a person opens Today
- **THEN** each stands in its part, with who did it, and leads to the page. A question and a change say when at the right. What waits for a yes says it only under the pointer and to a screen reader

#### Scenario: A folder came in
- **GIVEN** a round of the folder that brought 3,000 pages
- **WHEN** a person opens Today
- **THEN** it is one line, and none of these pages waits for a yes

#### Scenario: The number of a folder stays the same
- **GIVEN** a round of the folder that is new to a person
- **WHEN** this person opens some of its pages, approves one, or changes one, or the folder brings a newer version of one
- **THEN** the line of the folder still says how many pages the folder brought, as the journal and the steps of a new space do. A page in the trash is not counted. When none of the pages is new to this person any more, the line is gone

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
- **WHEN** a person who may approve looks at the tasks, or opens "···" on the page of an agent that does tasks
- **THEN** they give it there in one line, and from the page of an agent it is for that agent. Today has no button for it

#### Scenario: Someone who cannot say yes
- **WHEN** a person who only writes opens Today
- **THEN** nothing stands under what needs a yes

#### Scenario: A person decided on it themself
- **WHEN** a person approved or refused exactly the version that is new
- **THEN** it is no news to them, and still new for everyone else. The next version is news again

#### Scenario: The folder carries a change
- **GIVEN** an approved page that someone changed in the folder
- **WHEN** a person looks at Today or at the journal
- **THEN** both say that the change came from the folder, and do not say that the agent that keeps the folder wrote it

#### Scenario: Someone reads a day
- **WHEN** a person opens the journal
- **THEN** each line is a sentence of who did what, such as "admin wrote a handbook for reporter"

#### Scenario: Someone reads what is new
- **GIVEN** a page in which an agent changed two values
- **WHEN** a person opens Today
- **THEN** each value has a line of its own, such as "Left 20, was 26", and who did it and when stand at the right

#### Scenario: Two people
- **WHEN** one person has seen a change
- **THEN** it is still new for the other

### Requirement: Favourites belong to one person
A person SHALL be able to keep pages and folders as favourites and find them at the side on every computer. Favourites SHALL be kept on the server for each person in each space, beside what they have seen. Nobody else MUST be able to read them, also not a program with the login of their computer, and they MUST NOT be a fact.

#### Scenario: Two people keep favourites
- **GIVEN** two people of one space, and one of them in a second space too
- **WHEN** one keeps a page and a folder as favourites
- **THEN** only this person sees them, only in this space, in the order in which they were kept, and no fact was written

#### Scenario: A favourite goes to the trash
- **GIVEN** a favourite that someone moved to the trash
- **WHEN** the person looks at their favourites, and again after the page came back
- **THEN** at first it is not among them, and later it is again

#### Scenario: Someone keeps what is not there
- **WHEN** a person wants to keep a page that this space does not have
- **THEN** the server refuses it and keeps nothing

### Requirement: A new space leads to its first day
For 14 days, the page of a new space SHALL show a person who may approve what comes next: start admin, choose what comes in, the pages come in, meet the agents, start them. What is done MUST be worked out from what is stored. It MUST NOT be shown once all is done, or in an older space.

#### Scenario: A new space
- **GIVEN** a space that a person just made
- **WHEN** admin comes in, suggests a folder, a person approves it, and the pages arrive
- **THEN** each step has its tick at that moment, and the next one says what to do and leads there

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

### Requirement: A task and an agent begin with what a person came for
The page of a task SHALL say the first line of what someone wants once, and draw what stands between two backticks as code. The page of an agent SHALL begin with its handbook in short and what it did last. How to start it MUST come first only while it has never been started. Both SHALL show a name for programs only after a press.

#### Scenario: A person opens a task
- **GIVEN** a task whose title is the first line of its words, with the name of a file between two backticks
- **WHEN** a person opens it
- **THEN** that line stands there once, the name of the file is drawn as code without the backticks, and a press shows the name of the task for programs

#### Scenario: A person opens the page of an agent
- **GIVEN** an agent with an approved handbook that nobody has started
- **WHEN** a person opens its page, and again after it has finished a task
- **THEN** at first the page begins with how to start it, and later with the first words of its handbook and that task. A press shows the whole handbook
