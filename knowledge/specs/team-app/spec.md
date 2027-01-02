# team-app Specification

## Purpose

What people see and do in the browser with the tasks, artifacts, agents and keys of a workspace on a server.

## Requirements

### Requirement: The page belongs to one person and one workspace
The server SHALL show the app only to a browser that signed in, with the facts, tasks, artifacts, agents and keys of that key's workspace. No address or request MUST reach another workspace. A browser that is not signed in SHALL get a page with no fields that asks for the sign-in link the space's owner sent, and no field for a key.

#### Scenario: Someone is not signed in
- **WHEN** a browser without a good cookie asks for a page or for any of its data
- **THEN** it gets the page with no fields that asks for a sign-in link, or a refusal, and nothing from a workspace

#### Scenario: Someone asks for another workspace
- **GIVEN** two workspaces with an artifact, a task and a key each
- **WHEN** a person of one uses the names from the other in every address and act of the app
- **THEN** each says that there is no such thing, and nothing changes

#### Scenario: The key ends while the page is open
- **WHEN** a key is ended while its person looks at the app
- **THEN** the next act is refused, and the page asks them to sign in again

### Requirement: The board shows what waits first
The board SHALL begin with what only a person can move on: questions, tasks that failed too often, and artifacts and facts that wait for approval. Many facts MUST NOT hide the rest: then one line SHALL say how many there are and lead to them. Below it SHALL show tasks by how far they are, for one agent or one asker if the person chooses so.

#### Scenario: Several things wait
- **GIVEN** a task with a question, a task that was claimed three times in vain and an artifact that nobody decided on
- **WHEN** a person opens the app
- **THEN** all three stand first, each with why it waits, and each opens with one press

#### Scenario: A fact waits
- **GIVEN** a fact that an agent proposed and that nobody decided on
- **WHEN** a person opens the app
- **THEN** it stands with what waits, opens with one press, and is gone after a decision on that version

#### Scenario: Many facts wait
- **GIVEN** twelve such facts
- **WHEN** a person opens the app
- **THEN** one line says that 12 facts wait, stands after the questions and artifacts, and leads to the facts

#### Scenario: Someone looks for one agent's tasks
- **WHEN** a person chooses an agent, an asker or a state
- **THEN** only those tasks are listed, with how many there are, and the address can be shared

#### Scenario: There are 10,000 tasks
- **WHEN** a person opens the board of a workspace with 10,000 tasks
- **THEN** it shows the counts and the first tasks within a second, and more as they scroll

### Requirement: A task tells its whole story
A task SHALL show its goal, who holds it and until when, its inputs and outputs at exact versions, the tasks before and after it as a picture, and every step with who did it.

#### Scenario: A person opens a task in a chain
- **GIVEN** tasks where two come after the first and a last one comes after both
- **WHEN** a person opens one of the two
- **THEN** the picture has all four with their states and arrows, in the order in which they were asked for, and each opens its task

#### Scenario: Very many tasks stand beside a chain
- **GIVEN** followers of a task that also wait for hundreds of other tasks
- **WHEN** a person opens that task
- **THEN** the page names a part of the others and says how many more there are

#### Scenario: A person follows an output
- **WHEN** a person opens an output of a task that has changed since
- **THEN** they see the exact version that the task gave

### Requirement: A person moves tasks on
A key that may approve SHALL answer a question, reopen and drop a task, and make one task, a sequence, or several that run at once and one after them. An act on a task that has changed since the person saw it MUST be refused and show the new state.

#### Scenario: A person answers a question
- **WHEN** a person answers a task that waits
- **THEN** the task is open again, and the agent that claims it reads the answer

#### Scenario: Someone was faster
- **GIVEN** two people who look at the same question
- **WHEN** both answer
- **THEN** the second is told that the task moved, their words are kept, and only the first answer counts

#### Scenario: A person makes several tasks
- **WHEN** a person makes three tasks that run at once and one that joins them
- **THEN** all four are made or none, and the last waits for the three

### Requirement: Artifacts are reviewed in the app
The app SHALL show artifacts as the review app does, with the task, the agent's version and the inputs that made each version. A decision or comment SHALL carry the name on the person's key.

#### Scenario: A person approves on the server
- **WHEN** a person with a key that may approve accepts a version
- **THEN** it is approved under the name on their key, also for others and after a new start of the server

#### Scenario: Someone who may approve writes an artifact as supported
- **WHEN** a person with a key that may approve writes a version as `supported`
- **THEN** it waits like any other, until a person decides on that exact version

#### Scenario: A person refuses an older version
- **GIVEN** an artifact or agent whose newest version is approved
- **WHEN** a person then refuses an older version
- **THEN** the newest one is still approved, in the app and for a claim

#### Scenario: An approved artifact was stored as a proposal
- **WHEN** a person opens an artifact that is stored as `proposed` or `supported`
- **THEN** its top names only the decision, and the stored status stands with everything that is stored

#### Scenario: An artifact warns about itself
- **WHEN** an artifact is stored as `wrong`, `superseded` or `disputed`
- **THEN** its top shows that status too

#### Scenario: An agent tries to approve
- **WHEN** a key of an agent, or one that may only read or work, sends a decision, a comment or a fact that looks like one
- **THEN** it is refused, and the artifact still waits

#### Scenario: Something changed under the artifact
- **WHEN** a person approves an artifact after a fact under it moved, or after a newer version arrived
- **THEN** nothing is written, and the app says what changed, also when both happen at the same moment

#### Scenario: A person comments, refuses and settles
- **WHEN** a person comments on a version, refuses it with no more words, and settles the comment
- **THEN** each carries the name on their key, and the comment no longer asks for anything

#### Scenario: A person refuses without a reason
- **WHEN** a person refuses a version without words and has no open comment of their own on it
- **THEN** nothing is written, and the app asks what is wrong, also if someone else commented

#### Scenario: Someone wonders who made it
- **WHEN** a person opens an artifact that a task gave
- **THEN** they see that task by its title and can open it, the version of the agent that worked, and the inputs at their versions

#### Scenario: Something only names a task
- **WHEN** an agent writes an artifact that names a task as its evidence, and that task did not give it
- **THEN** the app shows the name as evidence, and does not say that the task made it

#### Scenario: An artifact names large files
- **WHEN** a person opens a folder, a picture or a page whose bytes are files of the workspace
- **THEN** they are shown as in the review app, and a file that is too large to show can be saved

### Requirement: A person looks after the agents
The app SHALL show each agent with its approved version, the version that waits, what its instances work on now, and for a key that may manage, its keys. Such a key SHALL make and end keys of its own workspace.

#### Scenario: A new version of an agent waits
- **GIVEN** an agent with an approved version and a newer one
- **WHEN** a person opens the agents
- **THEN** both versions are named, and one press compares them

#### Scenario: A person takes back every approval of an agent
- **WHEN** no version of an agent is approved any more, though one was
- **THEN** the page says that the agent gets no task, and a claim by that agent is refused

#### Scenario: A person makes a key
- **WHEN** a person who may manage makes a key for an agent
- **THEN** the key is shown once and works, and no later page or request shows it again

#### Scenario: A person makes a key for an agent
- **WHEN** a person writes the name of an agent into the form for a key
- **THEN** the form offers only to work and to read, and a refusal for a wrong role names no option of the command line

#### Scenario: A person ends a key
- **WHEN** a person who may manage ends a key of the workspace
- **THEN** its next request is refused, and the key of the person's own page and keys of other workspaces cannot be ended here

#### Scenario: A key may not manage
- **WHEN** a key that may only read, work or approve asks for keys, or tries to make or end one
- **THEN** it is refused and learns of no key

### Requirement: The app follows what happens
Every page SHALL show a change by anyone within a few seconds, without a new start of the page. What a person is typing, and where the keyboard is, MUST stay. A text that they read MUST not change under them: the page offers the new version.

#### Scenario: An agent works while someone looks
- **WHEN** an agent claims a task, asks a question or pushes an artifact
- **THEN** the board and the activity show it with who did it, and an open answer keeps its words

#### Scenario: The server was away
- **WHEN** a page cannot reach the server for a while
- **THEN** the page says so, goes on by itself, and shows what changed meanwhile

#### Scenario: The server started again
- **WHEN** the server stops and starts again while a page is open
- **THEN** the page says that the person must sign in again, and keeps what they typed until they do

#### Scenario: A person decides while they look
- **WHEN** a person approves, refuses, comments on or settles something in the artifact they read
- **THEN** the page shows the result, and never offers their own act as news

### Requirement: Stored text can do nothing
Everything in a workspace SHALL be shown as text. A page or drawing that an agent made SHALL be closed in as in the review app. The app MUST load nothing from another computer.

#### Scenario: Names and goals hold markup
- **GIVEN** tasks, artifacts, agents and notes whose texts hold tags, scripts, addresses and signs that turn the reading direction
- **WHEN** a person opens every page of the app
- **THEN** they see those texts as they are written, nothing runs, and no request leaves for another computer

#### Scenario: An agent's page tries to act
- **WHEN** a person opens a page of an agent that has scripts, forms and links to the server
- **THEN** none of it runs or sends anything, and its address shows nothing without the cookie of the workspace

### Requirement: Everyone can use it
Every act SHALL be possible with the keyboard alone and on a phone, in light and in dark, and each state SHALL be named in words and not only by color.

#### Scenario: A phone and a keyboard
- **WHEN** a person uses each page 375 pixels wide, or with the keyboard only
- **THEN** nothing is cut off, everything can be reached and pressed, and it is visible where the keyboard is

### Requirement: The app shows where work belongs
The board SHALL name the scope of each task that has one, and SHALL let a person choose one scope with all below it. The page of a task SHALL name its scope and, in their order, the pages that applied at its last claim, each with its version and whether it was approved at that time.

#### Scenario: Someone looks at one scope
- **GIVEN** tasks for `prices`, `prices/energy` and `prices-old`, and one without a scope
- **WHEN** a person chooses `prices` on the board
- **THEN** they see the first two with their scopes, also after more tasks load, and the address leads others to the same choice

#### Scenario: A person looks up the rules of a task
- **GIVEN** a task that was claimed when the page of the workspace was approved and that of its scope was only proposed
- **WHEN** a person approves the second page, and then opens the task
- **THEN** it names both in order with their versions, the second as not approved at the claim, and each leads to that version

#### Scenario: Nobody has claimed it yet
- **WHEN** a person opens a task with a scope that was never claimed
- **THEN** it names the scope, and says that the claim fixes the pages

### Requirement: A person gives a task its place
The form for new tasks SHALL take a scope. Asking for a task again SHALL keep its scope, unless the person changes it.

#### Scenario: A task with a scope is asked for again
- **GIVEN** a finished task with the scope `prices`
- **WHEN** a person asks for it again and changes nothing
- **THEN** the new task has the scope `prices`

#### Scenario: A scope is not allowed
- **WHEN** a person asks for a task with the scope `sys/reviews`
- **THEN** the page shows the reason, no task is made, and every typed word stays

### Requirement: The app shows whose agent it is
The page of the agents SHALL name the owner of each agent. Each person SHALL see their own computers and agents there and be able to end them, whatever their role.

#### Scenario: A person looks at the agents
- **WHEN** a person opens the page of the agents
- **THEN** each agent that logged in through a person names that person, and one with a key made by hand says so

#### Scenario: A person ends their own computer
- **GIVEN** a person who may work and not manage
- **WHEN** they end the login of one of their computers
- **THEN** its agents end with it, and the page names them before the person confirms

#### Scenario: A person tries to end what is not theirs
- **WHEN** that person tries to end the login or the agent of someone else
- **THEN** it is refused, and they learn of no key

### Requirement: A person gets a sign-in link, not a key
The app SHALL give a person a sign-in link to get in, and MUST NOT show a person a Factkeep key to type, keep or hand over. A sign-in link SHALL be the space's address followed by `/sign-in#` and the person's secret, with a copy action; opening it SHALL sign that browser in. Inviting a person SHALL show the link once, sent privately, and MUST NOT show the raw key.

#### Scenario: Inviting a person shows a sign-in link
- **GIVEN** a person who may manage the space, and the window for Invite a person
- **WHEN** the manager names a person and the person is made
- **THEN** the window shows the sign-in link for them with a copy action, says it is sent privately and signs them in, and shows no key to type or copy

#### Scenario: A person's key from Logins and keys is a sign-in link
- **GIVEN** a person who may manage, in Logins and keys, with the window for Make a key
- **WHEN** the manager writes a name below `people/` into the form
- **THEN** the window shows that person's sign-in link with a copy action and not the raw key, and the link never appears again after the window closes

### Requirement: A key for a machine stays a key
A key for an agent or a computer SHALL stay a machine key: shown once, with a copy action, because a program types it. A sign-in link MUST NOT be offered for a name below `agents/`.

#### Scenario: A key for an agent stays a key
- **GIVEN** a person who may manage, in Logins and keys, with the window for Make a key
- **WHEN** the manager writes a name below `agents/` into the form
- **THEN** the window shows the key once with a copy action and no sign-in link

### Requirement: The space menu has no key for a person
The space menu SHALL offer a manager Invite a person and New space, and MUST NOT offer “Add one with a key” or any key to sign a person in. A person who may only read SHALL see neither Invite a person nor New space, and no key entry.

#### Scenario: The space menu has no key for a person
- **GIVEN** a person who may manage the space, and a person who may only read
- **WHEN** each opens the space menu
- **THEN** the manager sees Invite a person and New space, neither sees “Add one with a key” or an address to sign in with a key

### Requirement: A person changes the names in Settings
**Settings → Space → Name** SHALL show the space's name with a small **Edit** control, and **Settings → You → Your account → Name** SHALL show the person's own name the same way. **Edit** SHALL show a small field with **Save** and **Cancel**, and a refusal beside it in plain words. A save SHALL refresh the side list, space menu, members, agents' owners and greeting without a new start of the page.

#### Scenario: The space is renamed in Settings
- **GIVEN** a person who may manage the space, in Settings → Space
- **WHEN** they press **Edit**, type another name and press **Save**
- **THEN** the action for the space's name is sent with the typed name, the questions that show a name are asked again, who this is is asked again, and the side list and the space menu show the new name without the page being loaded anew

#### Scenario: A person changes their own name in Settings
- **GIVEN** a person in Settings → You → Your account whose name is still “You”
- **WHEN** they press **Edit**, type their name and press **Save**
- **THEN** the action for their own name is sent with the typed name, the questions that show a name are asked again, who this is is asked again, and the name and the greeting show the new name without the page being loaded anew

#### Scenario: A name that is refused says why
- **GIVEN** a name that the server refuses, and the field of either name open
- **WHEN** they press **Save**
- **THEN** the words of the refusal stand beside the field in plain words, what they typed stays, and nothing is asked again
