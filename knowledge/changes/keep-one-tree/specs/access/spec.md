# Spec Delta

## ADDED Requirements

### Requirement: A space has members
A person who looks after a page at the top SHALL be able to give it members, each with the level to read, work, approve or manage. In such a space only its list of members MUST count, not the role in the workspace. A page without members above it MUST stay as it was before.

#### Scenario: A member works in one space only
- **GIVEN** a space `teas`, where Ana may work, and a space `offers`, where Ana may read
- **WHEN** Ana writes `teas/green` and `offers/spring`
- **THEN** the first is stored and the second is refused. The same holds over the command line, MCP, HTTP and the calls of a store

#### Scenario: The role in the company does not open a space
- **GIVEN** someone who may approve in the workspace, and is no member of `buyers`
- **WHEN** they ask for a page in it
- **THEN** they get what everybody gets for an address where nothing ever stood

#### Scenario: Nothing has members yet
- **GIVEN** a workspace from before this change
- **WHEN** its people read, search, write and approve
- **THEN** each answer is as before

#### Scenario: The last one who looks after a space
- **WHEN** the only member who may manage a space is taken out of it
- **THEN** that is refused, and it says to name another one first

### Requirement: Nobody gets more than they may have
Only who may manage a space MUST be able to change its members or share a page of it. An agent MUST NOT get the level to approve or to manage.

#### Scenario: An agent asks for more
- **WHEN** an agent makes itself a member, or a person gives an agent the level to approve
- **THEN** each is refused, and nothing changed

### Requirement: What someone may not see is not there
The server MUST give nobody anything of a space that they are no member of: no page, name, number, version, file, comment, task, run or piece of news, and no sign that it is there. The answer MUST be the one for something that never was, in the same words.

#### Scenario: Two servers, one with a closed space
- **GIVEN** two servers with the same work, and on one of them also work in a space of which Ben is no member
- **WHEN** Ben asks both of them everything that can be asked, over each route, each MCP tool, each command and each call of a store
- **THEN** the answers are the same, apart from the numbers of commits

#### Scenario: Someone guesses
- **WHEN** Ben asks for the address, the id, an older address and the file hash of a closed page, and for some that never were
- **THEN** all get the same answer, and the store was asked as often for the one as for the other

#### Scenario: Someone names a file that they never had
- **WHEN** Ben writes a page that names the hash of a file which only a closed page holds
- **THEN** it is refused as a file that is not here

#### Scenario: A task has a closed input
- **GIVEN** a task in an open space with an input from `buyers`
- **WHEN** someone who is no member of `buyers` looks at the board, the journal and the numbers
- **THEN** the task is in none of them. Whoever asked for the task was told so before

#### Scenario: Something open rests on something closed
- **GIVEN** an approved page in the open that rests on a page in `buyers`
- **WHEN** Ben reads it
- **THEN** it is still approved, and its source is shown like one that never was

#### Scenario: Someone tries names at the top
- **GIVEN** a workspace with a space that Ben cannot see
- **WHEN** Ben writes to its address, and to another one at the top where nothing is
- **THEN** both are refused in the same words

#### Scenario: Someone reads the past
- **GIVEN** a page that was open last week and lies in a closed space today
- **WHEN** someone who is no member asks for last week
- **THEN** it is not there

### Requirement: A page can be shared with a space
Whoever manages a space SHALL be able to share a page of it with another space that they can see. The members of that one MUST be able to read the page and what is below it, and nothing else of the space. It stays one page.

#### Scenario: A page is shared
- **GIVEN** `buyers/prices`, shared with `teas`
- **WHEN** a member of `teas` reads it, writes to it, and looks at `buyers/plans`
- **THEN** they read the first, cannot write to it, and `buyers/plans` is not there for them

### Requirement: A desk belongs to one
What lies on the desk of a person MUST be seen by that person only. What lies on the desk of an agent MUST be seen by the agent and by the person who looks after it only.

#### Scenario: Someone looks for the desk of a colleague
- **WHEN** Ben searches for words that stand on the desk of Ana
- **THEN** nothing is found, also if Ben may manage the workspace

### Requirement: A new agent waits
An agent that no person has let in MUST see nothing. On trial it MUST NOT write anywhere but on its desk and through its tasks.

#### Scenario: An agent asks before it is let in
- **WHEN** a new agent asks for pages, tasks and people
- **THEN** it hears that it waits for a person, and nothing else

### Requirement: Taking someone out counts at once
Whoever is taken out of a space MUST get nothing of it from their next question on, whatever is still open from before.

#### Scenario: Someone is taken out in the middle of work
- **GIVEN** Ben in `buyers`, with an open line of news, a task there that they have claimed, and a page that they read a moment ago
- **WHEN** Ben is taken out, and then a page there changes, and Ben reads the page again and sends the result
- **THEN** the line says nothing of the change, the page is not there, and the result is refused and stored nowhere

### Requirement: Whoever makes a space learns nothing
A person who may write SHALL be able to make a space. Without the right to approve in the workspace, its address MUST always get an ending that nobody chose.

#### Scenario: A name is taken by a closed space
- **WHEN** a person who may not approve makes a space with the name of a closed one, and one with a name that is free
- **THEN** both are made, both addresses have such an ending, and nothing tells the two cases apart

### Requirement: Work shows no more than its readers may see
While an agent works on a task or a question, the server MUST give it only what every reader of the place where the result will stand can read. This MUST only ever take away.

#### Scenario: Someone asks an agent that sees more
- **GIVEN** an agent that is a member of `buyers`, and a question of Ben under an open page
- **WHEN** the agent claims it and searches for what Ben asked
- **THEN** it finds nothing of `buyers`, also with a second program that has the same key, until the claim ends

#### Scenario: A result goes to another space
- **GIVEN** steps that a person approved, whose result goes from `buyers` to `teas`
- **WHEN** the person chooses this, and then an agent works on it
- **THEN** the person is told before who can read the result in `teas`, and the agent gets only what the readers of both can read

#### Scenario: An agent writes elsewhere
- **WHEN** the agent writes to another space while it works for that page
- **THEN** it is refused

### Requirement: A name belongs to one for ever
A key for a name that had one before MUST be made only if whoever makes it says that it is for the same person or agent.

#### Scenario: A second Ana
- **GIVEN** `people/ana`, whose keys have ended
- **WHEN** someone makes a key for `people/ana`
- **THEN** it is refused, and it says to choose another name for somebody new. With the word that it is the same person, Ana has the desk, the spaces and the tasks from before

### Requirement: Who follows hears that they see less or more
A program that asks what changed MUST hear when it sees other pages than before. A folder in step MUST NOT delete a file because its page is not seen any more.

#### Scenario: Someone becomes a member later
- **GIVEN** a copy that is up to date, and pages in `buyers` that are older
- **WHEN** its owner becomes a member of `buyers`
- **THEN** the next round has those pages

#### Scenario: Someone is taken out
- **GIVEN** a folder in step with `buyers`
- **WHEN** its owner is taken out of `buyers`
- **THEN** each file stays as it is, nothing is sent, and it says why it stopped

### Requirement: A move tells what it changes
A move SHALL say before it is done who can read the pages by it and could not before, who no longer can, that the history and the comments come along, which pages need a new yes, and which pages get another type or lose theirs. It MUST NOT write into a page because of this. An agent MUST NOT move a page over the edge of a space. A person MUST be able to manage the space that the page leaves.

#### Scenario: A page would go to other people
- **GIVEN** `buyers/plans`, and an open page `archive`
- **WHEN** someone asks to move the first below the second
- **THEN** a dry run says that everybody can read it then, with its older versions. An agent and a member who may only work are refused, and who manages `buyers` can do it

#### Scenario: A shared page moves away
- **WHEN** a page that is shared with `teas` moves into another space
- **THEN** it is shared with nobody, and the dry run said so

#### Scenario: Pages below get another type
- **GIVEN** `teas` with 40 pages, of which 3 name their type themselves, below a page whose table says that they are products
- **WHEN** someone asks to move them below a page whose table says that they are events
- **THEN** a dry run says that 37 pages become events. After the move no page has a new version, each value is as it was written, and each yes stays

### Requirement: Whoever writes a link hears who cannot follow it
Saving a page SHALL say which of its links lead to a page that not all of its readers can read. It MUST NOT change the words.

#### Scenario: A link into a closed space
- **WHEN** a member of `buyers` saves an open page with a link to `buyers/plans`
- **THEN** the page is stored as written, and the answer names the link and says that its address can be read by all
