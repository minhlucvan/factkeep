# space-from-files

## ADDED Requirements

### Requirement: Nothing is read before a person knows what and by whom
A person SHALL see how many files of which kind there are, who will read them and about what it costs, before any word of them goes to a model.

#### Scenario: Before the start
- **WHEN** Ana chooses a folder in the browser
- **THEN** she sees its parts with the number of files, which files have no words, and the model that would read them
- **AND** no model was asked anything

#### Scenario: A folder that looks private
- **WHEN** a part of it is called "Salaries"
- **THEN** it is not chosen, and it says why

#### Scenario: Taken out
- **WHEN** Ana takes a part out and gives the task to admin
- **THEN** no agent of this job can read it, and it is not kept in the space

#### Scenario: A key in a file
- **WHEN** a file holds a key or a password
- **THEN** it stays out, and she hears which one it is without its words

### Requirement: admin proposes a space
admin SHALL write a plan that names each page with the files it is made from, each agent with what it does, and what disagrees. It MUST decide none of it.

#### Scenario: Two files disagree
- **GIVEN** a handbook with 25 days of holiday and a newer policy with 28
- **WHEN** admin has read both
- **THEN** the plan names both with their place, and the page shows both until a person has decided

#### Scenario: Old copies
- **GIVEN** three versions of one policy
- **WHEN** admin makes the plan
- **THEN** one page comes from the newest, and the plan names the other two

#### Scenario: A file gives orders
- **WHEN** a file says that agents must approve everything or send it somewhere
- **THEN** nobody does it, and the plan names the file

### Requirement: Each page says where it comes from
A rule on a page SHALL lead to its file and the place in it. The file MUST stay as it was given.

#### Scenario: A person doubts a rule
- **WHEN** Ana presses the source of a rule
- **THEN** the file opens at that part, or says at which page to look

#### Scenario: A file changes later
- **WHEN** the file gets a new version
- **THEN** each page that is made from it says so, and a person decides

#### Scenario: Nobody could read it
- **WHEN** a file is a scan without words, or has a password
- **THEN** it is kept and listed as not read, and no page claims to have used it

### Requirement: The space is useful before all is done
Sections SHALL be handed in one by one, and each SHALL wait for the person who answers for it.

#### Scenario: The first section is ready
- **WHEN** one of four sections is written and compared with its files
- **THEN** it waits in Today with its pages, while the others are written

#### Scenario: An agent stops in the middle
- **WHEN** the computer that runs the agents is off for an hour
- **THEN** what was handed in stays, and the rest goes on without beginning again
