# Spec Delta

## Purpose

How a person talks to agents and teams from anywhere, and finds all that was said in one place.

## ADDED Requirements

### Requirement: One box reaches each agent from anywhere

A person with the role to work SHALL be able to write to an agent from each place, as a question or as a job, without leaving that place. A question MUST NOT make a job, and a job SHALL be a task as any other.

#### Scenario: A question about the page in front

- **GIVEN** a person who reads a page
- **WHEN** they open the box, write "Is this still right?" and press `Enter` at an agent
- **THEN** asking stood first, the page has a thread with these words that asks the agent, no task stands in the list of tasks, and the person still has the same page before them

#### Scenario: Words without a question mark

- **WHEN** a person writes "Compare the stock with last year"
- **THEN** giving a job stands first, and asking stands below it

#### Scenario: A task gets someone else

- **GIVEN** an open task that no agent holds
- **WHEN** a person opens the box on it and chooses an agent
- **THEN** this task is for that agent, and no second one was made

#### Scenario: Someone who only reads

- **WHEN** a person with the role to read presses `H`
- **THEN** no box opens, and a request over the address is refused

### Requirement: A question carries nothing over a wall

An agent that may not read a page MUST NOT be asked about it, and MUST NOT get a task that is about it, its words or its key, in its inbox or by a claim.

#### Scenario: An agent that may not read the page is named

- **GIVEN** a page that is closed to an agent
- **WHEN** a person who may read it names this agent there, in a new thread or a reply
- **THEN** it is refused with that reason, and nothing is stored

#### Scenario: A question under a plain fact

- **GIVEN** a fact that is no page and stands below no closed page
- **WHEN** a person asks an agent under it
- **THEN** the agent gets the question
- **AND** under a fact below a page that is closed to the person, the refusal is the same as under one that does not exist

#### Scenario: The page is closed after the question

- **GIVEN** a question to an agent about marked words of a page, which is then closed to the agent
- **WHEN** the agent reads its inbox, claims what is ready, and claims the question by its key
- **THEN** it gets nothing of it, the last answer is the same as for a task that does not exist

#### Scenario: A claim that is over

- **GIVEN** an agent that claimed such a question before the page was closed, and whose claim has ended since
- **WHEN** it reads its inbox and claims again
- **THEN** it gets nothing of the question, as if it had never held it

#### Scenario: A task about a closed page

- **GIVEN** a task for an agent that stands on a page that is closed to it, and one that does not
- **WHEN** the agent reads its inbox and claims
- **THEN** it hears only of the second, also in the number of tasks that are ready

#### Scenario: Someone sees why a question waits

- **GIVEN** a question that waits because its page was closed to the agent
- **WHEN** the person who asked looks at the thread
- **THEN** it says that the agent may not read the page any more

### Requirement: The box says what the agent remembers

Where a person writes to an agent, the app SHALL say in plain words what the agent gets of what was said before, and whether it remembers what others told it.

#### Scenario: An agent that gets only the thread

- **GIVEN** an agent without a harness, with whom a person talked on another page
- **WHEN** they write to it in the box
- **THEN** it says that the agent gets what was said in this thread

#### Scenario: An agent with one memory for all

- **GIVEN** an agent that a harness runs in one lasting session
- **WHEN** a person writes to it in the box
- **THEN** it says that the agent remembers what everyone here told it, and can forget

### Requirement: The box says what it is about

What a message is about SHALL come from the selected parts, else the open page, else the marked pages, else the marked line in Today. The box SHALL say it before anything is sent, and the person SHALL be able to take it out. It MUST NOT give an agent a right.

#### Scenario: Parts are selected on a page

- **GIVEN** a page with two selected paragraphs
- **WHEN** a person opens the box
- **THEN** it names the page and the two paragraphs, and not the whole page

#### Scenario: The agent may not read the page

- **GIVEN** a page that is closed to an agent
- **WHEN** a person who may read it opens the box there
- **THEN** the line of this agent says that it may not read the page, and it cannot be chosen

#### Scenario: Several pages are marked

- **WHEN** a person marks three pages and opens the box
- **THEN** a job can be given with all three, and the box says why a question cannot be asked about several

### Requirement: Nothing that was said is lost

Each agent and each team SHALL have one conversation with a person: the questions, the answers, the jobs, what became of them, and the reason of a no. An entry SHALL be the comment, the message or the task itself, and MUST NOT be a copy.

#### Scenario: Two pages and a job

- **GIVEN** Ana, who asked an agent on two pages, gave it a job and refused the result with a reason
- **WHEN** Ana opens the conversation with this agent
- **THEN** both questions with their answers, the job, and the no with its reason stand there in the order of time, and each leads to its page or task

#### Scenario: A reply from the conversation

- **WHEN** Ana replies to an answer there
- **THEN** the reply stands in the thread under that page too, and is stored once

#### Scenario: More messages than one answer holds

- **GIVEN** an agent with 250 messages
- **WHEN** a person goes back in the conversation
- **THEN** they reach the first one

#### Scenario: The thread was resolved

- **WHEN** someone resolves one of these threads
- **THEN** its entries stay in the conversation and say that it was resolved

### Requirement: A reply goes on with the agent that spoke last

If an agent spoke last in a thread, the app SHALL address a reply of a person to it, SHALL show that before it is sent, and SHALL let the person take it out.

#### Scenario: A reply without a name

- **GIVEN** a thread in which an agent answered last
- **WHEN** a person writes "And for March?" and sends it
- **THEN** the agent is asked, with what was said before in this thread

#### Scenario: A person spoke last

- **WHEN** a person replies to a person without a name
- **THEN** no agent is asked

### Requirement: A conversation shows only what the reader may read

Each entry, each hit of the search and each number SHALL follow the rights of the reader at that moment, for the page of the question and for the pages of the answer. For what they may not read, nothing MUST stand in its place, and nothing MUST tell that it is missing.

#### Scenario: Two people and a closed page

- **GIVEN** Ana and Mai, who both see what everyone said to one agent, and a page that is closed to Mai with a thread that asks this agent
- **WHEN** both read the conversation, search for a word of that thread, and look at the number of new answers
- **THEN** Ana has the thread in all three, and what Mai gets is the same as if it had never been written

#### Scenario: A page is closed later

- **GIVEN** a question that Mai asked on a page, with its answer
- **WHEN** the page is closed to Mai, and later opened again
- **THEN** both leave the conversation of Mai without a trace, and come back when the page does

#### Scenario: An answer rests on a closed page

- **GIVEN** an answer on an open page that names a source that is closed to Mai
- **WHEN** Mai reads the conversation
- **THEN** the source is shown exactly as under the page itself, and no more of it

#### Scenario: An agent asks for a conversation

- **WHEN** an agent asks for the conversation of a person with another agent
- **THEN** it is refused as for its messages

### Requirement: New answers are counted

The app SHALL show how many answers and results of agents a person has not read yet, on each device the same. It MUST NOT move the person.

#### Scenario: Read on the phone

- **GIVEN** two new answers of one agent and one of another
- **WHEN** a person opens the conversation with the first on the phone
- **THEN** the computer shows one

### Requirement: A team is asked as one

A team SHALL be a page that names its agents and who leads, and the version that a person approved SHALL count. A question SHALL reach each of them in one thread, and a job SHALL go to the lead as one task. The box SHALL say how many agents answer.

#### Scenario: A question to a team

- **GIVEN** a team of three agents, one of whom may not read the page
- **WHEN** a person asks the team there
- **THEN** the box says that two answer and who is left out, and both answers stand in one thread with their names

#### Scenario: A job for a team

- **WHEN** a person gives a job to the team
- **THEN** there is one task for its lead

#### Scenario: An agent makes itself the lead

- **GIVEN** an approved team, and a newer version by an agent that names itself as the lead
- **WHEN** a person gives a job to the team
- **THEN** it goes to the lead of the approved version
