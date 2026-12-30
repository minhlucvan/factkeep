# Spec Delta

## ADDED Requirements

### Requirement: The files say the same as the app
`space get` SHALL write kinds, views, rules and mandates as files, as far as the reader may read them. Reading a file that nobody changed MUST give no change.

#### Scenario: There and back
- **WHEN** an agent gets a space and hands it in unchanged
- **THEN** nothing is stored, and the answer says that nothing is different

#### Scenario: Changed in the app
- **GIVEN** a person renamed a property in the app
- **WHEN** an agent gets the space again
- **THEN** the new name stands in the file, and the comments in it are still there

#### Scenario: A view after a rename
- **GIVEN** a view that names a property, with comments in its file, and a person who gave the property another name since
- **WHEN** an agent gets the space
- **THEN** the file of the view has the new name, and every other byte of it is as it was written

#### Scenario: A view that needs something that is gone
- **WHEN** a view names a property that was taken off its kind
- **THEN** its file keeps that word, and the answer names the line and what is gone
- **AND** the word never means another property that took the name since

#### Scenario: What the agent may not read
- **WHEN** there is a kind in a place that the agent may not read
- **THEN** it is neither in the files nor named in any answer

#### Scenario: Something closed inside a kind that the agent may read
- **GIVEN** a kind with a sum over pages of a kind that the agent may not read
- **WHEN** the agent gets the space, changes another property and hands it in
- **THEN** the file says "something here is closed to you" in that place, in the same words for a kind, a person and an agent
- **AND** the sum is stored as it was

#### Scenario: Somebody edits the closed line
- **WHEN** an agent changes the line that is closed to it, or takes it out
- **THEN** the hand-in is refused with the file and the line, or with the name of the property or the rule if the line is gone
- **AND** the closed part is neither changed nor deleted, and the answer does not say what it is

#### Scenario: Comments of another agent
- **GIVEN** an agent wrote comments into its folder and handed in
- **WHEN** another agent gets the space for the first time
- **THEN** the files say the same without these comments, and the first folder still has them

### Requirement: What is not in the folder stays
A file or a folder that is missing SHALL change nothing. A hand-in MUST NOT put a kind into the trash: a person does that in the app.

#### Scenario: A folder is gone
- **GIVEN** an agent got the space and deleted the folder of a kind, or only got a part of it
- **WHEN** it hands in
- **THEN** the kind stays with its rules and pages, nobody is asked about the trash, and the answer says that this folder is not here

#### Scenario: A kind in the trash
- **GIVEN** a person put a kind into the trash after the agent got the space
- **WHEN** the agent hands in a change of it
- **THEN** it is refused, it stays in the trash, and the answer says that a person can bring it back

#### Scenario: A file on the page of a kind
- **GIVEN** a person put a picture or a workbook on the page of a kind
- **WHEN** an agent changes the text of its `README.md` and leaves the line of that file
- **THEN** the file is still there and opens as before, and its bytes were never in the folder

### Requirement: Work is not in the files
The files of a space SHALL say how it is built, and never what is being done. A page of work, its plan, its questions and answers MUST NOT be in them, and a hand-in MUST NOT change them.

#### Scenario: Pages are asked for
- **GIVEN** a page that a person handed over, with an answer on it, and a page of the handbook that it follows
- **WHEN** an agent gets the space with its pages
- **THEN** the page of the handbook is there, the page of work is not, and the answer says how many pages of work were left out

#### Scenario: How new work begins changes
- **WHEN** a yes counts for a new `begins.md`
- **THEN** pages that are there stay as they are, also one that is not handed over yet

### Requirement: One hand-in is one change
A hand-in SHALL be stored as one commit, and nothing of it MUST count before a person who may approve all of it says yes to exactly this commit.

#### Scenario: One part does not fit
- **WHEN** a hand-in has a good kind and a view that names a missing property
- **THEN** nothing is stored, and the answer names the file and the line

#### Scenario: The yes
- **WHEN** a person says yes
- **THEN** the kind, the view and the rule count from the same moment

#### Scenario: A rule that already waits
- **GIVEN** a kind with a rule that nobody said yes to
- **WHEN** a person says yes to a hand-in that leaves this rule as it is
- **THEN** the rule goes on waiting for its own yes, and only the rules and checks that the hand-in makes or changes count

#### Scenario: A text with a yes of its own
- **WHEN** a yes counts for new texts of two kinds, and a person had approved only the text of the first
- **THEN** the new text of the first is approved, and the one of the second waits as it did before

#### Scenario: Not what was read
- **WHEN** a yes comes without the word for what was read, or with another one
- **THEN** nothing is stored, and the answer says to look at it again

#### Scenario: A second answer
- **WHEN** somebody answers a hand-in that has a yes, a no or was taken back
- **THEN** nothing is stored, and they hear what happened to it

#### Scenario: A no
- **WHEN** a person says no, or whoever handed it in takes it back
- **THEN** nothing of the space changes, and a no has some words for whoever handed it in

#### Scenario: An agent says yes
- **WHEN** an agent says yes to a hand-in, whatever its key allows
- **THEN** it is refused

#### Scenario: An address that is taken
- **WHEN** something stands or stood where a hand-in makes a new kind
- **THEN** it is refused, and what stands there stays

#### Scenario: Only a part is theirs
- **WHEN** the person may approve views and not kinds
- **THEN** they cannot say yes to it, and it says who can

#### Scenario: A mandate among it
- **WHEN** a hand-in holds a mandate
- **THEN** the yes to the change does not give it, and it asks by itself

### Requirement: What waits has no copy of anything closed
A hand-in SHALL keep only what whoever handed it in sees. Where something is closed to them it MUST keep a mark, which part it is and the version that it was made from, and never the closed content or its name.

#### Scenario: What waits is read past the app
- **GIVEN** a hand-in from an agent to which a sum, a person and another agent are closed
- **WHEN** somebody reads the stored hand-in, its history, a search, or gets the space
- **THEN** none of them has the closed content or its name

#### Scenario: No way around the doors
- **GIVEN** a hand-in that waits, on a server
- **WHEN** anybody, whatever their role, reads its address or its id, its history, a search, a copy of the space, or what changed since a commit
- **THEN** there is nothing of it: only the list of hand-ins and the page of one give it, and they give each reader what they may read

#### Scenario: Whoever handed it in sees more
- **GIVEN** a hand-in that names a kind, a person or an agent that a reader may not read
- **WHEN** this reader opens it
- **THEN** its title, and what people said about it, are not there, and the answer says "something here is closed to you" if it changes something closed

#### Scenario: Something changed before the yes
- **WHEN** a kind got another version after it was handed in, also if only a closed part changed
- **THEN** nobody can say yes, nothing is stored, and the answer says that the hand-in is out of date
- **AND** it names no place that this reader may not read

#### Scenario: A yes from a person who may not read all of it
- **WHEN** a person says yes who may not read a part
- **THEN** that part is stored as it was if the hand-in does not change it
- **AND** if the hand-in changes it, their yes is refused, and they read only "something here is closed to you"

### Requirement: A person reads what will be different
The question for the yes SHALL say in plain words what is new, what changes and what goes, and SHALL name each rule and each page that no longer fits. It MUST NOT ask a person to read a file.

#### Scenario: Pages that no longer fit
- **WHEN** a choice is taken off that 12 pages have
- **THEN** the question says so before the yes, and leads to those that the person may read

#### Scenario: It waits in Today
- **GIVEN** a hand-in of an agent that waits
- **WHEN** a person who may approve opens Today
- **THEN** one line says that this agent wants to change how the space is built, and the number of what waits counts it
- **AND** opened, it lists what is new, what changes and what goes, and marks each rule and each check as something that acts by itself

#### Scenario: Something moved while it was read
- **WHEN** another change moves what a hand-in would do, while a person reads it
- **THEN** what they read stays, it says that something changed, and there is no yes before they see how it is now

#### Scenario: Nothing to say yes to
- **WHEN** a hand-in changes something closed to the person, or is out of date
- **THEN** one sentence says so in the place of the yes, and a no with words is still possible

### Requirement: It can be tried without any effect
`space try` MUST work on a copy, and MUST NOT write to the space, make a task, tell anybody or start an agent.

#### Scenario: A rule in the copy
- **WHEN** a value changes in the copy and a new rule fires
- **THEN** the answer says what it would have done, and there is no task in the space

### Requirement: Neither side overwrites the other
A hand-in SHALL be compared with the versions that it was got from.

#### Scenario: Both changed the same line
- **WHEN** a person changed a limit in the app and an agent changes the same limit in the file
- **THEN** the hand-in is refused, and shows both

#### Scenario: Different lines
- **WHEN** they changed different properties
- **THEN** both are kept

### Requirement: It can be taken back as a whole
A person who may approve it SHALL be able to take back an approved change as one. This MUST be a new version, and MUST NOT take away what stands in a page.

#### Scenario: Back
- **GIVEN** a change that added a property, and two pages where people filled it
- **WHEN** a person takes the change back
- **THEN** they are told of the two pages first, the property is gone from the kind, and the values still stand in the pages

### Requirement: No keys in the files
A hand-in with something that looks like a key or a password MUST be refused without showing it.

#### Scenario: A key in a script
- **WHEN** a file holds a key of a known service
- **THEN** it is refused with the name of the file, and the key is in no answer and no log
