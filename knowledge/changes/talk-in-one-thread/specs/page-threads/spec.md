## ADDED Requirements

### Requirement: People and agents talk in one thread

Whoever may read a page and has at least the role to work SHALL begin a thread on it, on the page or on marked words, and reply in one.

#### Scenario: A thread on marked words

- **WHEN** Ana begins a thread on the words "42 shops" and Tom replies
- **THEN** the page has one open thread at these words with both, the oldest first

#### Scenario: Someone who only reads

- **WHEN** a person with the role to read begins a thread or replies
- **THEN** it is refused, and nothing is stored

#### Scenario: A closed page

- **GIVEN** a thread on a page that is closed to Mai
- **WHEN** Mai asks for the threads of that page, or replies in it by its key
- **THEN** the answer is the same as for a page that does not exist

#### Scenario: A reply to a reply

- **WHEN** someone names a reply as the thread
- **THEN** it is refused, and names the thread that the reply is in

### Requirement: A thread names agents and people

To name an agent SHALL ask it, and only a person SHALL do so. To name a person SHALL show them the thread until they reply or it is resolved.

#### Scenario: An agent is named

- **WHEN** Ana begins a thread and names an agent
- **THEN** the agent has a question with the words, and the thread says that it was asked
- **AND** its answer stands in the thread as a reply with the pages that it rests on

#### Scenario: An agent is named in a reply

- **GIVEN** a thread with two comments
- **WHEN** Tom replies and names an agent
- **THEN** the agent gets what was said before, marked as no order

#### Scenario: An agent names an agent

- **WHEN** an agent replies and names another agent
- **THEN** it is refused, and says that only a person asks an agent there

#### Scenario: A person is named

- **WHEN** Ana names Tom in a thread
- **THEN** the thread stands in the day of Tom, until Tom replies or it is resolved

#### Scenario: A person who may not read the page is named

- **WHEN** Ana names someone to whom the page is closed
- **THEN** it is refused with that reason, and nothing is stored

#### Scenario: An agent names people all day

- **GIVEN** an agent that named people in 20 threads today
- **WHEN** it names someone in one more, and then once again in one of the 20
- **THEN** the first is refused with the limit, the second is written, and each thread stands once in the day of a person

### Requirement: A thread is resolved and opened again

Whoever began a thread SHALL resolve it and open it again, and so SHALL one who may approve. A thread that began with a question to an agent SHALL need no more than the role to work.

#### Scenario: A thread is resolved and opened again

- **WHEN** Ana resolves their thread, and then opens it again
- **THEN** it leaves the open ones, and comes back with all that was said

#### Scenario: A reply opens a thread

- **GIVEN** a resolved thread
- **WHEN** a person replies
- **THEN** it is open
- **AND** the reply of an agent stands there and leaves it resolved, so that two agents never keep a page open

#### Scenario: Someone resolves the thread of another

- **WHEN** Mai, who may write and not approve, resolves a thread that Ana began for Tom
- **THEN** it is refused with who may

#### Scenario: An agent resolves a thread

- **WHEN** an agent resolves a thread or opens it again, one that a person began, one that began with a question to it, or its own
- **THEN** it is refused, and says that only a person does this

#### Scenario: A reply holds nothing back

- **GIVEN** a page with one open thread that has three replies
- **WHEN** open comments are counted, or a person refuses the page without words
- **THEN** the thread counts once, by whoever began it

### Requirement: Older comments and questions are threads

Comments and questions from before there were threads SHALL be read as threads, without a write.

#### Scenario: Comments and questions of 0.1

- **GIVEN** a folder that 0.1 wrote, with an open comment, a settled one, an answered question and a closed one
- **WHEN** the threads of the page are read
- **THEN** the open comment and the answered question are open threads, the other two are resolved, and an answer is a reply
