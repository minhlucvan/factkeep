## ADDED Requirements

### Requirement: A person moves tasks by hand

A person SHALL move a task that is for them, that they asked for or that is for nobody, and one who may approve SHALL move any. Each move SHALL give the way back. Nobody SHALL move by hand what an agent works on or what waits for a yes, except to drop it.

#### Scenario: A person begins and finishes their task

- **GIVEN** a task that is for Tom
- **WHEN** Tom moves it to in work, and then to done with a note
- **THEN** the lists say in work since that moment, and then done with the note, and no claim was made that ends by itself

#### Scenario: The own page of a task ends it
- **GIVEN** an open task that is for Ana
- **WHEN** Ana opens the page of the task
- **THEN** it says that it is hers and has "Done", and a press on that ends it like a tick in the list

#### Scenario: A person takes a move back

- **GIVEN** a task that Tom had begun and then moved to done
- **WHEN** Tom sends the way back that the answer gave
- **THEN** it is in work again
- **AND** if someone changed the task in between, the way back is refused and changes nothing

#### Scenario: A task for nobody is begun

- **GIVEN** a task that is for nobody
- **WHEN** Tom moves it to in work
- **THEN** it is for Tom

#### Scenario: Someone moves the task of another

- **GIVEN** a task that Ana asked for and that is for Tom
- **WHEN** Mai, who may write and not approve, moves it
- **THEN** it is refused with who may, and the task stays

#### Scenario: A person moves what an agent works on

- **GIVEN** a task that an agent has claimed
- **WHEN** a person moves it to done
- **THEN** it is refused, and says that the agent moves it when it is done

#### Scenario: Someone moves a task to waits

- **WHEN** a person moves a task to waits
- **THEN** it is refused, and says that this comes from the work

#### Scenario: An agent moves a task by hand

- **WHEN** an agent calls the move or the change of a person
- **THEN** it is refused, and says to claim the task and hand it in

#### Scenario: A person moves a step or a question

- **GIVEN** a step of a run and a question about a page
- **WHEN** a person moves either by hand
- **THEN** it is refused with the way that each has of its own

### Requirement: The words of a task can be changed

Whoever may move a task by hand SHALL change its title, its words, its last day, whom it is for and where it stands. A change SHALL not take the task from an agent that works on it.

#### Scenario: The words change while an agent works

- **GIVEN** a task that an agent has claimed
- **WHEN** the person who asked for it changes the words
- **THEN** the agent still holds it, and its next request names the new words, their version and who changed them
- **AND** if it hands in without naming that version, the task says that its result follows the older words

#### Scenario: The agent follows the new words

- **GIVEN** the same change
- **WHEN** the agent hands in and names the version of the new words
- **THEN** the task says that its result follows the new ones

#### Scenario: A claim that ended is not brought back

- **GIVEN** a task whose words were changed and whose claim has ended, and that another instance claimed
- **WHEN** the first instance hands in with its old claim
- **THEN** it is refused, as if nobody had changed the words

#### Scenario: Someone else gets it while an agent works

- **WHEN** a person says that a task is for another agent while one works on it
- **THEN** it is refused, and says to wait or to drop it

#### Scenario: A day that is none

- **WHEN** the last day is `2027-02-30`
- **THEN** it is refused with a day as it is written

### Requirement: A task stands on a page

A task SHALL stand on the page that a person or its maker named, or else on that of its scope. Where it stands SHALL give no right to change that page, and SHALL follow the page when it moves.

#### Scenario: A task moves to another page

- **GIVEN** a task with the scope `shop/launch`
- **WHEN** a person puts it on `shop/plan`
- **THEN** the lists show it there and no longer at `shop/launch`, and an agent that claims it may still write only in `shop/launch`

#### Scenario: A task is taken from its page

- **WHEN** a person says that it stands on no page
- **THEN** it stands on none, and nothing else about it changed

#### Scenario: The page of a task moves

- **GIVEN** a task on the page `shop/launch`
- **WHEN** the page goes to `shop/old/launch`
- **THEN** the task stands there

#### Scenario: A page that the person may not read

- **WHEN** a person puts a task on a page that is closed to them
- **THEN** it is refused as if the page did not exist

### Requirement: A task can be opened as a page

A person SHALL open a task as a page below the page where it stands. Both SHALL have one title.

#### Scenario: A task is opened as a page

- **WHEN** a person opens a task as a page, and does so again
- **THEN** there is one page below the page of the task, and the task names it

#### Scenario: One title for both

- **GIVEN** a task that was opened as a page
- **WHEN** the title of the page changes, or that of the task
- **THEN** the other one has it too

#### Scenario: A new title for an approved page

- **GIVEN** a task whose page a person approved
- **WHEN** Tom, who may not approve, changes the title of the task
- **THEN** the new version of the page waits for a yes, and the approved one still counts

### Requirement: Tasks are read by page and by person

A list of tasks SHALL take a page with all below it, a person or an agent, and the word for where they stand. It SHALL leave out, and not count, tasks on pages that the caller may not read.

#### Scenario: The tasks of a page

- **GIVEN** tasks on `shop/launch`, on `shop/launch/web` and on `shop/launches`
- **WHEN** a person asks for those of `shop/launch`
- **THEN** they get the first two

#### Scenario: The tasks of a person

- **GIVEN** tasks for Tom that end this week, that ended last week, that end later and that have no day, and one that Tom asked an agent for
- **WHEN** Tom asks for theirs
- **THEN** this week has the first two, later the next two with the one without a day last, and the last one stands with what they asked others for

#### Scenario: A task on a closed page

- **GIVEN** a task on a page that is closed to Mai
- **WHEN** Mai asks for all tasks
- **THEN** it is not there, and no count tells of it

#### Scenario: What came out of a task

- **GIVEN** a task with two results
- **WHEN** it is listed
- **THEN** the line names both pages with their versions

#### Scenario: A space from before

- **GIVEN** a folder that 0.1 wrote, with tasks in each state
- **WHEN** it is opened
- **THEN** every task reads as before, stands on the page of its scope, and nothing was written
