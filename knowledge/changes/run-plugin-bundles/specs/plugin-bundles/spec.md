# Spec Delta

## Purpose

How a team adds its own scripts and agents as tools, asks them, and lets events start them, without giving code more rights than a person allowed.

## ADDED Requirements

### Requirement: Only an approved bundle works
A bundle SHALL be a folder with `plugin.toml` in the `plugins` folder of its scope. A wrong or missing part MUST be refused by name when it is written. Only its newest approved version SHALL answer questions.

#### Scenario: Someone proposes a bundle
- **WHEN** an agent hands in a whole bundle, and one whose tools wait for each other in a circle
- **THEN** the first waits for a person, and the second is refused with the names of the tools

#### Scenario: A newer version waits
- **GIVEN** a bundle whose version 1 is approved and whose version 2 is proposed
- **WHEN** someone asks one of its tools
- **THEN** version 1 answers, and the answer names it

### Requirement: Anyone who may work can ask a tool
A question SHALL become a task, and its answer an artifact that is `proposed` and rests on the exact facts and answers that it was given. The whole question MUST use one version of the bundle.

#### Scenario: A script answers
- **GIVEN** an approved bundle with a script, and a runner that may run it
- **WHEN** an agent asks the tool
- **THEN** it gets the answer, with the version of the tool and of each fact

#### Scenario: An agent puts it together
- **GIVEN** an agent tool that names two scripts as first
- **WHEN** a person asks it
- **THEN** both scripts run before it, and its report rests on both answers

#### Scenario: A first tool fails
- **GIVEN** the same tool, and one script that fails
- **WHEN** a person asks it
- **THEN** the agent is not started, and the question says which tool failed and why

#### Scenario: A source moves later
- **GIVEN** an answer that rests on a price
- **WHEN** the price changes
- **THEN** the answer is stale

#### Scenario: No runner is there
- **WHEN** someone asks a tool that no runner may run
- **THEN** the question stays on the board, and the command says what is missing

### Requirement: A script gets only what it was given
A script SHALL get the question and the facts in the scopes it reads. It MUST NOT get a key, the address of the server, or a setting that it did not name. A value of a setting MUST NOT appear in what is kept.

#### Scenario: A script looks for a key
- **GIVEN** a runner with a key and a setting that the tool did not name
- **WHEN** the script writes out all of its environment and its request
- **THEN** neither is there

#### Scenario: A script fails with a password in its words
- **WHEN** a script writes the value of a setting to its error output and fails
- **THEN** the failure is kept without that value

#### Scenario: A script gives a wrong answer
- **WHEN** a script is too slow, writes too much, breaks the shape, or rests a fact on one it was not given
- **THEN** nothing of its answer is kept, and the task says which of these it was

### Requirement: Code runs only where someone allowed it
The server MUST NOT run code of a bundle. A runner SHALL run only the exact version that the settings of its own computer name, and only if a person approved it too.

#### Scenario: Approved but not allowed
- **GIVEN** a runner that allows version 1, and a version 2 that a person has approved
- **WHEN** someone asks a tool of version 2
- **THEN** the runner starts nothing, and says which command shows the difference and allows it

#### Scenario: Allowed but not approved
- **WHEN** a runner allows a version that no person approved, and someone asks it
- **THEN** nothing runs

#### Scenario: A runner dies
- **GIVEN** a runner that is killed while a script runs
- **WHEN** its claim has ended and a second runner is there
- **THEN** the second answers, and one answer is kept

### Requirement: An event asks once
A trigger SHALL ask its tool for a change, an approval or a time of day. One event MUST make one question, however many runners see it.

#### Scenario: A price changes
- **GIVEN** a trigger on a scope of prices, and two runners
- **WHEN** an agent changes a price
- **THEN** the tool is asked once, and gets the key and the version

#### Scenario: The runner was off
- **GIVEN** a runner that was off while one price changed three times and two mornings passed
- **WHEN** it starts
- **THEN** it asks once for the newest price, and once for the newest morning

#### Scenario: An event from outside
- **WHEN** a script sends the same event twice with `query`
- **THEN** there is one question, and both get its answer

### Requirement: A trigger stops by itself
A trigger MUST NOT be started by the work of its own bundle, go deeper than the limit of tasks, or ask more often than its limit for a day. After five failures or refusals in a row it SHALL stop until a person approves the bundle again. Its page SHALL say why it stopped.

#### Scenario: A tool changes what it watches
- **GIVEN** a trigger on a scope where its own tool writes
- **WHEN** the tool answers
- **THEN** no new question is made

#### Scenario: Two bundles start each other
- **GIVEN** two bundles that each watch what the other writes
- **WHEN** one is asked
- **THEN** the chain ends at the depth limit, and a person sees it in the inbox

#### Scenario: Too many events
- **GIVEN** a trigger that allows 3 questions a day
- **WHEN** 50 facts change in its scope
- **THEN** 3 questions are made, and people get one note

#### Scenario: It keeps failing
- **GIVEN** a trigger whose last five questions failed
- **WHEN** another event comes
- **THEN** nothing is asked, and after a person approves the bundle again the next event is

### Requirement: Accounts stay separate
A bundle, its questions, its answers and its triggers SHALL stay in one workspace. A runner MUST do only the work of the workspace that its login belongs to.

#### Scenario: The same name in two workspaces
- **GIVEN** two workspaces with a bundle of the same name, and a runner for the first
- **WHEN** someone in the second asks the tool
- **THEN** the runner of the first does nothing and sees nothing of it
