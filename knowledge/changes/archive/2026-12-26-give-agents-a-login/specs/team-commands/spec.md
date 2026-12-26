# Spec Delta

## MODIFIED Requirements

### Requirement: A key is enough
After `login` with a key, every command that the kept login allows SHALL work in any folder without another setting. The key MUST be read from standard input or the environment. The own key of a person MUST NOT be kept: `login` SHALL keep only the login of this computer. What is kept SHALL be in a file that only its owner can read.

#### Scenario: An agent starts on a new computer
- **WHEN** someone runs `login` with an address and a key in an empty home folder, and then `inbox`
- **THEN** the inbox of that key is shown

#### Scenario: A key as an argument
- **WHEN** a key is given on the command line
- **THEN** it is refused, and the error says where to put it

#### Scenario: A person logs in
- **WHEN** a person runs `login` with their own key, and every file in their settings folder is searched
- **THEN** the key is in none of them, and the answer says that decisions are made in the browser

## ADDED Requirements

### Requirement: A computer has only the name that a person gives it
`login` SHALL send a name for the computer only if the person typed one. It MUST NOT send the name of the machine or of its user.

#### Scenario: A person gives no name
- **WHEN** a person runs `login` without a name for the computer
- **THEN** nothing about the machine is sent, and the answer says how to give it a name

### Requirement: An agent logs in by its name
`login --as NAME` SHALL give an agent a key of its own through the login of its owner on this computer, and keep it apart from that login. It MUST NOT print the key or change who the person is.

#### Scenario: An agent takes its name
- **GIVEN** a computer on which a person is logged in
- **WHEN** an agent runs `login --as agents/researcher` and then does a task
- **THEN** the task and its result carry `agents/researcher`, and a command of the person in another terminal still carries the person

#### Scenario: The same agent comes again
- **WHEN** an agent runs the same command again on that computer, also in a new session
- **THEN** it is the same agent, and no second key is made while the first is good

#### Scenario: Nobody is logged in
- **WHEN** an agent runs `login --as agents/researcher` where no person is logged in
- **THEN** it is refused, and the message says what the owner types

### Requirement: A command knows which agent it is
Several agents SHALL work on one computer at once, each under its own name. An agent that has not logged in MUST NOT work on a server under the name of its owner.

#### Scenario: Two agents on one computer
- **GIVEN** two sessions, each logged in as another agent
- **WHEN** both write at the same time
- **THEN** each fact carries the agent of its session

#### Scenario: Helpers in one session
- **WHEN** two helpers share a session and each sets `FACTKEEP_AGENT` to its own name
- **THEN** each works under that name

#### Scenario: A task folder is opened later
- **GIVEN** a folder that `agents/researcher` pulled
- **WHEN** another session pushes from it
- **THEN** the work is that of `agents/researcher`

#### Scenario: An agent forgets to log in
- **GIVEN** a session of an agent on a computer where only the person is logged in
- **WHEN** it runs a command to the server
- **THEN** nothing is read or written, and the message gives the line to type

### Requirement: A decision in the terminal needs the person's own key
With the login of a computer, `approve`, `refuse` and `answer` SHALL decide nothing and give the address of the page where the person decides. With the person's own key in `FACTKEEP_KEY` they SHALL work.

#### Scenario: A person approves after a login
- **WHEN** a person who may approve runs `approve reports/may --saw 2` with only the login of the computer
- **THEN** nothing is decided, and the message has the address of that report in the app

#### Scenario: A person looks at what waits
- **WHEN** that person runs `inbox` with only the login of the computer
- **THEN** what waits for people is listed first, each with its address in the app
