# space-from-files

## ADDED Requirements

### Requirement: Files come with a message
A person SHALL be able to attach files and folders to the message with which they give an agent work. The words MUST stand unchanged on the page of the task.

#### Scenario: A message with a folder
- **WHEN** Ana writes to admin what she needs, drops a folder on the page and sends
- **THEN** there is one task for admin with her words and the files that she left in

#### Scenario: Files before words
- **WHEN** Ana drops a folder first and writes afterwards
- **THEN** both stay, and nothing is sent before she sends

#### Scenario: Sent without words
- **WHEN** Ana sends files and has written nothing
- **THEN** nothing is sent, the files stay attached, and it asks what she needs

#### Scenario: The connection breaks
- **WHEN** it breaks while the files are on their way
- **THEN** her words and the list stay, she sees which files are missing, and no agent begins with a part of them

#### Scenario: Without a mouse
- **WHEN** Ana uses only keys
- **THEN** she can add a folder, take a part out and send

### Requirement: Nothing is read before a person knows what and by whom
A person SHALL see how many files of which kind there are, who will read them and about what it costs, before any word of them goes to a model.

#### Scenario: Before the start
- **WHEN** Ana has attached a folder and not sent it
- **THEN** she sees how many files it holds, what stays out, and the model that would read them
- **AND** she can open it and see its parts, and which files have no words
- **AND** no model was asked anything

#### Scenario: A folder that looks private
- **WHEN** a part of it is called "Salaries"
- **THEN** it is not chosen, and it says why

#### Scenario: Taken out
- **WHEN** Ana takes a part out and sends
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
