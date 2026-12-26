# review-app Specification

## Purpose

A page on the person's own computer where they see what agents made, follow any number to its source, comment, and approve or refuse an exact version.

## Requirements

### Requirement: Only the person who started it can use it
The app SHALL answer only on this computer, and only requests for its own address that carry the secret of this start. Requests from another website MUST be refused. A refusal MUST show nothing of what is stored.

#### Scenario: The app is started
- **WHEN** the app starts twice
- **THEN** it listens on 127.0.0.1 only, and each start has its own secret

#### Scenario: A request has no secret
- **WHEN** a request for data has no secret, or the wrong one
- **THEN** it is refused, and the answer says how to open the app

#### Scenario: A request names another host
- **WHEN** a request with the right secret names `attacker.example` as its host
- **THEN** it is refused

#### Scenario: Another website posts to the app
- **WHEN** a request to approve an artifact comes from another origin, with or without the secret
- **THEN** it is refused and nothing is written

### Requirement: One command starts it
`factkeep review` SHALL start the app over the store of the project and show its link. It MUST show the link only at a terminal, because the link lets whoever has it decide in the person's name. It MUST keep the seal key in the person's own settings folder.

#### Scenario: A person starts the app at a terminal
- **WHEN** a person types `factkeep review` with their name in a project with an artifact
- **THEN** the link opens the app over that store, and what they decide carries their name

#### Scenario: The app is started again
- **GIVEN** an artifact approved in the app
- **WHEN** the app stops and starts again, and the store is named by another path to the same place
- **THEN** the approval still counts

#### Scenario: A program starts the app
- **WHEN** the command runs where its output is not a terminal
- **THEN** it is refused before it makes a key, and says why

#### Scenario: New folders are open to a group
- **GIVEN** a system where a new folder can be written by others in the person's group
- **WHEN** the app starts for the first time
- **THEN** it starts, and only the person can use the folder of the key

#### Scenario: The command cannot know who decides
- **WHEN** no name is given, the name cannot be a name, the store forgets everything, or a past date is given
- **THEN** it is refused, and says what to do

### Requirement: No other program can stop it
The app SHALL limit the size, the time and the number of requests that it takes before it knows who asks.

#### Scenario: A program sends broken requests
- **WHEN** a program without the secret sends false lengths, endless headers and hundreds of silent connections
- **THEN** the app still answers the person within two seconds, and an answer it already works on is not cut off

#### Scenario: Programs do not take their answers
- **WHEN** as many programs without the secret as the app serves at once ask for something and do not read it
- **THEN** the person is still answered at once, and an answer to the person is not cut off for them

### Requirement: The person sees what waits for them
The app SHALL list every artifact with where it stands, and whether it still holds.

#### Scenario: Artifacts stand in different places
- **WHEN** one artifact is new, one is refused, one is approved, and one is approved and rests on a fact that moved
- **THEN** each is listed with its own state, and the last one says that it no longer holds

### Requirement: Every cited place shows its source
The app SHALL show, for each cited place, the source's key, value, version, recorded date, public date, evidence and whether it still holds.

#### Scenario: A person points at a number
- **GIVEN** a table cell that cites version 1 of `spend/search`
- **WHEN** that fact gets version 2
- **THEN** the cell shows the value and dates of version 1, and that version 2 exists

### Requirement: Changes are shown
The app SHALL compare an artifact with the last version the person decided on, or else with the version before it.

#### Scenario: One cell and one sentence changed
- **GIVEN** a report refused at version 1
- **WHEN** version 2 changes one cell and one word
- **THEN** only that cell and that word are marked, with what stood there before

#### Scenario: Only the title, the value or the reasons changed
- **WHEN** a new version has the same text, and another title, value, evidence or form
- **THEN** each such change is named with what stood there before, and the app never says that nothing changed

#### Scenario: A change that the text does not show
- **WHEN** a new version changes the kind of a value, the order of rows or columns, the way a chart is drawn, or the place of a citation
- **THEN** the app names that change
- **AND** if two versions differ in a way it cannot name, it says that instead of saying that nothing changed

### Requirement: Nothing that is approved is hidden
The app SHALL show all that a decision covers, or say what it does not show.

#### Scenario: A document holds words that are not shown
- **WHEN** the source of a document holds words that its page leaves out
- **THEN** the app lists those words

#### Scenario: A value is too long to show
- **WHEN** a value is cut
- **THEN** the app says so, and the whole fact can be read as it is stored

#### Scenario: A person sees all that an approval covers
- **WHEN** a fact says how it is known, its status, when it is true, since when it is public or when to look again
- **THEN** the app shows each of these for the fact, and for each source

#### Scenario: An artifact rests on very many facts
- **WHEN** an artifact rests on 1,100 facts
- **THEN** the app says that number, also if it shows fewer

### Requirement: What cannot be read is said
The app SHALL show every fact that the store cannot read, with the problem and the fix. It MUST show the other facts, and MUST NOT let an artifact be approved while something under it cannot be read.

#### Scenario: A fact cannot be read
- **WHEN** the store holds a fact that it cannot read
- **THEN** the first page names it with the problem and the fix, lists all other artifacts, and marks each artifact that rests on it as one that cannot be checked

#### Scenario: A source of an artifact cannot be read
- **WHEN** a person opens an artifact with such a source, at any depth
- **THEN** the artifact is shown with the problem, an approval is refused with the same words, and a refusal is taken

#### Scenario: The decision on an artifact cannot be read
- **WHEN** the store cannot read the decision on an artifact
- **THEN** the app says so and writes no new decision

#### Scenario: A source was removed
- **WHEN** a fact is no longer in the store, and its history is
- **THEN** the app says that it is gone, does not show its last version as the present one, and takes no decision on it

### Requirement: A day is the same day everywhere
The app SHALL show dates in the time zone of the store, whatever the browser uses.

#### Scenario: A date is shown
- **WHEN** the app starts for a store whose days are seven hours ahead of UTC
- **THEN** the page gets that offset with every view

### Requirement: Comments stay with their place
A comment SHALL be kept with its place, its version and its author. After a change it MUST be shown at the same place, or listed as lost with its old words.

#### Scenario: The artifact changes under two comments
- **GIVEN** a comment on a cell and a comment on a sentence
- **WHEN** a new version changes the cell's value and rewrites the sentence
- **THEN** the first is at the cell with the old and the new value, and the second is listed as lost with its old words

#### Scenario: A person settles a comment
- **WHEN** a person settles a comment
- **THEN** it leaves the open comments and stays in the history

#### Scenario: An agent takes the last comment number
- **WHEN** an agent writes comments with the first and with the highest number there is
- **THEN** the person can still comment and refuse

#### Scenario: Agents write a thousand comments
- **GIVEN** a comment by the person
- **WHEN** agents write 1,101 comments after it
- **THEN** the person's comment is shown, and the app says how many others are not

#### Scenario: A comment is about a version that does not exist
- **WHEN** an agent writes a comment on version 99 of an artifact with one version
- **THEN** the person can settle it

### Requirement: A decision names the version that was seen
The app SHALL record an approval or a refusal for the exact version shown. A refusal MUST have words or an open comment on that version.

#### Scenario: A person refuses a number
- **WHEN** a person refuses an artifact with a comment on one cell
- **THEN** the refusal and the comment are written together, and an agent finds both in the store

#### Scenario: A person refuses without a reason
- **WHEN** a person refuses an artifact with no words and no open comment
- **THEN** nothing is written, and the app asks what is wrong

#### Scenario: A new version arrived while the person was reading
- **WHEN** a person approves version 1 after version 2 was written
- **THEN** nothing is written, and the app says that there is a newer version

#### Scenario: A version changes in place while the person reads
- **WHEN** the content of the version, or of a fact it rests on, is changed under the same version number after the person opened it
- **THEN** no comment and no decision is written until the person has opened it again, and the page offers that

#### Scenario: A person approves an artifact that no longer holds
- **WHEN** a person approves an artifact that rests on a fact that moved
- **THEN** nothing is written, and the app names what moved

### Requirement: Only the app's own decisions count
The app SHALL seal each decision and comment it writes. It MUST ignore a decision without a right seal and MUST say that it did.

#### Scenario: An agent writes an approval into the store
- **WHEN** an agent writes an approval, with no seal or an invented one
- **THEN** the artifact still waits, and the app says that one decision was not confirmed

#### Scenario: An agent gives the person's name as the writer of an approval
- **WHEN** an agent writes an approval and a comment, and names the person as their writer
- **THEN** the artifact still waits, and neither is shown as the person's

#### Scenario: An old approval is copied
- **GIVEN** an artifact that was approved and then refused at the same version
- **WHEN** an agent writes the old approval again, with its seal
- **THEN** the artifact still stands as refused

#### Scenario: An approved artifact is altered in the store
- **WHEN** the content of an approved version is altered underneath the store
- **THEN** its approval no longer counts

#### Scenario: A source changes in place after the approval
- **WHEN** a fact that an approved artifact rests on is changed under the same version number
- **THEN** the approval no longer counts, and a refusal still does

#### Scenario: An agent approves a proposed fact by itself
- **WHEN** an agent writes an approval without a seal for a proposed fact
- **THEN** the fact stays in the list of what needs attention

#### Scenario: An approval comes from another store
- **GIVEN** an artifact that was approved in one store
- **WHEN** the artifact and its approval are copied to another store
- **THEN** the artifact waits there

#### Scenario: An agent writes a comment under the person's name
- **WHEN** the person settles a comment that the app did not write
- **THEN** the settled record is the person's, and holds none of the agent's words

#### Scenario: The seal key can be read by others
- **WHEN** the key file can be read by other users of the computer, or belongs to one
- **THEN** the app refuses to start and says how to fix it

### Requirement: Who wrote a version is shown as a claim
The app SHALL show who wrote each version, source and unconfirmed comment, as what the writer said about itself. It MUST write the person's name on what they do in the app.

#### Scenario: A person looks at who wrote a version
- **WHEN** versions were written by an agent and by a person
- **THEN** each version shows the names its own writer gave, and a source shows the writer of the version that was used

#### Scenario: The person writes through the app
- **WHEN** a person refuses, comments or settles
- **THEN** the store has their name as the person, and no agent, model or session

#### Scenario: The person's name cannot be a name
- **WHEN** the app starts with a name that no store takes
- **THEN** it refuses to start and says what a name may be

### Requirement: Stored text cannot act
The app SHALL send stored text only as data. An agent-made page SHALL be sent with rules that forbid scripts, forms, network and contact with the app.

#### Scenario: Titles, values and documents hold scripts
- **WHEN** a title, a value, a comment and a document hold script tags
- **THEN** the app sends them as data of the type JSON, and its page allows no script but its own

#### Scenario: A page holds a script
- **WHEN** a person opens a page that holds a script and an address on another website
- **THEN** it is sent sandboxed, with scripts and network forbidden, at an address that shows only this version

#### Scenario: A file name tries to leave its folder
- **WHEN** a request or a file's hash holds `..`, a slash or an encoded slash
- **THEN** nothing outside the app's own files is sent

#### Scenario: A file in the folder is not a plain file
- **WHEN** the folder holds a pipe or a link under the name of a file
- **THEN** it is not read

#### Scenario: The bytes of a large file were changed
- **WHEN** the bytes in the folder no longer match the hash in the fact
- **THEN** they are not sent, and the app says so

### Requirement: A folder is reviewed file by file
The app SHALL list the files of a folder and mark which are new, changed or gone. It SHALL open each file that it can show, with what changed in it, by the same rules as an artifact of that kind. It MUST show only bytes that have the hash in the folder.

#### Scenario: A person opens a file of a folder
- **WHEN** a person opens a Markdown file, a text file, a page, a picture and a file of an unknown kind
- **THEN** the first two are shown as text, with a warning about words that are left out
- **AND** the page is shown without rights, the picture as a picture, and the last can only be downloaded

#### Scenario: A file of a folder changed
- **WHEN** a person opens a file that changed since the version they compare with
- **THEN** the changed lines are marked, and a change that cannot be marked is said in words

#### Scenario: A file of a folder is not there
- **WHEN** the bytes of a file are missing, or have another hash
- **THEN** the app says so and shows none of them

### Requirement: Large artifacts stay usable
The app SHALL open an artifact of 20,000 rows. It MUST offer a download in place of the content when an artifact is too large to show.

#### Scenario: A table has 20,000 rows
- **WHEN** a person opens it
- **THEN** every row can be reached

#### Scenario: An artifact is too large to show
- **WHEN** an artifact is larger than 8 MB
- **THEN** the app answers with its size and no content, and the content can be downloaded

#### Scenario: A small artifact would grow too large
- **WHEN** a small artifact holds names, headings or charts that would repeat until they fill the memory
- **THEN** the app answers within five seconds, with less than 20 MB

### Requirement: What the store refuses can be put right
The app SHALL say why the store refused a decision or a comment. If a change that is not recorded yet stands in the way, it MUST answer as for any other change since the person looked.

#### Scenario: A note has changes that are not committed
- **WHEN** a person approves an artifact in a vault whose note was edited and not committed
- **THEN** it is refused with 409, the answer says to commit the edit first, and nothing is saved

### Requirement: Two versions stand side by side
A person SHALL be able to choose any earlier version of an artifact and see it beside the one they read, with each changed part on the same height in both.

#### Scenario: A person compares two versions
- **GIVEN** a document of which one paragraph changed, one is new and one is gone
- **WHEN** a person puts the versions side by side
- **THEN** the old text is on one side and the new one on the other, and the new and the gone paragraph have an empty place beside them
