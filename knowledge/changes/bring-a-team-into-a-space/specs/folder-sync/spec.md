# Spec Delta

## ADDED Requirements

### Requirement: A person says what comes in
Nothing of a folder SHALL be sent before a person approved the rule that names it. An agent MAY suggest the rule, with the number of files, the place of each part, and what stays out and why.

#### Scenario: An agent suggests a rule
- **WHEN** an agent hands in a rule and starts the first round without a yes
- **THEN** no file is sent, and the message says who must approve which version

#### Scenario: The rule changes
- **GIVEN** a folder in step
- **WHEN** an agent adds a part to the rule
- **THEN** the old rule goes on, and nothing of the new part is sent before a yes

#### Scenario: A person reads the rule
- **WHEN** a person opens a rule that waits
- **THEN** it has a title in words, and says what comes in, how much stays out and why, and what a yes means. How it is stored is behind one press

#### Scenario: Folders side by side
- **GIVEN** a folder with two folders at its top from which something could come in, such as an inbox and projects
- **WHEN** an agent looks at it, or a page is about to move from one part of a rule to another
- **THEN** both say that a page moves only inside its part, and that one part must hold both folders if notes shall move between them

#### Scenario: Two folders become one part
- **GIVEN** two folders that came in as two parts, at the places that the look named
- **WHEN** a person approves a rule with one part that holds both
- **THEN** no page is made anew, and a page can move from one to the other with its file

#### Scenario: A rule gets a second version
- **GIVEN** a rule that a person approved
- **WHEN** a second version adds a part, moves one, and leaves something out
- **THEN** the page says each of these in words. If it cannot name a change, it says that

### Requirement: Some files never leave
The program SHALL hold back names that begin with a dot, what Git ignores, links that lead outside the folder, files for keys and logins, and text that looks like a key, also if the rule names them. It SHALL list what it held back by name and reason, without the content.

#### Scenario: A key stands in a note
- **GIVEN** an approved part with a note that holds something like a key
- **WHEN** a round runs
- **THEN** that note is not sent, its name and the reason are shown, and the key is in no message, log or fact

#### Scenario: A link leads outside
- **WHEN** a file of an approved part is a link to a file outside the folder
- **THEN** it is held back

### Requirement: A person sees before the yes how much stays out
The rule that the program suggests SHALL say how many files and folders in its parts the program holds back, by the kind of reason. It MUST NOT hold a name, a path or a text of them, also not in the reason. The program SHALL count them itself, whatever the one who suggests says.

#### Scenario: The program holds something back
- **GIVEN** a part with a file for keys and a folder that Git ignores
- **WHEN** an agent suggests the rule, and a person opens it before the yes
- **THEN** the page says how many are held back and why, as the program on that computer counted, that their names stay there, and which command lists them. No name of them is in the rule

#### Scenario: A rule without numbers
- **GIVEN** a rule that does not say how many are held back
- **WHEN** a person opens it
- **THEN** the page says that this is not known, and never that nothing stays out

### Requirement: Both sides stay in step
A change on one side SHALL reach the other as a new version or a written file. A file that nobody changed MUST come back byte for byte. A round that stops at any moment MUST be finished by the next one without losing or doubling anything.

#### Scenario: A file changes
- **WHEN** a file is changed in the folder
- **THEN** its page has one new version with exactly these bytes

#### Scenario: A page changes
- **WHEN** a person changes a page in the space
- **THEN** the file has the new text, and no other byte of the folder changed

#### Scenario: Both change
- **GIVEN** a file and its page that both changed since the last round
- **WHEN** a round runs
- **THEN** parts that do not touch are joined. If they touch, both texts are kept, the file stays as it is, and a person is asked

#### Scenario: Someone types during a round
- **GIVEN** a file that changes after it was read and before it is written
- **WHEN** the round comes to it
- **THEN** it is not overwritten, and the next round looks again

#### Scenario: The program is killed
- **WHEN** a round is killed at any call, and another one runs
- **THEN** both sides are the same as if nothing had happened

### Requirement: Nothing is deleted
A file that is gone SHALL move its page to the trash with all its versions. A page in the trash SHALL move its file to a trash on that computer. If many files are gone or many pages changed, at once or in small steps within a day, nothing more SHALL move or be written before a person agrees.

#### Scenario: A disk is missing
- **GIVEN** a part with 300 files
- **WHEN** all are gone at the next round
- **THEN** no page moves, and a person is asked

#### Scenario: Harm comes in small steps
- **GIVEN** a program that watches a part with 100 files
- **WHEN** someone in the space moves pages to the trash, or changes their texts, a few at a time
- **THEN** a person is asked as soon as those of one day are over the limit, and the rest stays as it is

#### Scenario: The record of another computer
- **WHEN** the record of a folder is copied to a computer where the files are older, or is lost
- **THEN** no older text goes over a newer page, and where both differ a person is asked

#### Scenario: The server went back to a backup
- **GIVEN** a folder in step with a server that then went back to a backup from before the last round
- **WHEN** a round runs, also after the server has as many changes again as before
- **THEN** it changes nothing on either side, says that the server is not where it was, names what differs, and says how to go on. It never says that a file is in step with a page that differs

#### Scenario: Two computers share one folder
- **WHEN** both keep it in step at the same time
- **THEN** neither touches a file that the other one is writing, and no change is lost

#### Scenario: One file is deleted and changed
- **WHEN** a file is deleted while its page got a new version
- **THEN** the page stays, and a person is asked

### Requirement: A page gives no orders through the folder
The program MUST NOT write outside the approved parts, or into a file that an agent takes as an order or that runs by itself. It SHALL show such a change as a suggestion.

#### Scenario: Someone rewrites the orders of the agents
- **GIVEN** a page that came from `CLAUDE.md`
- **WHEN** it is changed in the space
- **THEN** the file stays as it is, and the page shows the text to copy

#### Scenario: A name leads outside
- **WHEN** a page in the space would become a file with `..`, an absolute path or a link in its way
- **THEN** nothing is written, and the page is listed with the reason

### Requirement: Everyone sees whether it is in step
A page from a folder SHALL say which file it is and whether both are in step. A version that came from the folder SHALL say so, and MUST NOT name a person as its writer.

#### Scenario: Nobody runs the program any more
- **GIVEN** a folder that was not heard from for an hour
- **WHEN** a person opens one of its pages
- **THEN** the page says since when, and how to start it again

#### Scenario: A page is in step
- **GIVEN** a program that keeps a folder in step and finished a round a minute ago
- **WHEN** a person opens a page of a file that is the same on both sides
- **THEN** the page says that it is in step and when that was looked at, and the ledger has no new commit from the round

#### Scenario: One file is not the same
- **GIVEN** a finished round that left one file alone, because both sides changed, because it was held back, or because the page only suggests its text
- **WHEN** a person opens this page and another one of the folder
- **THEN** the first says that it is not in step, and the other one that it is

#### Scenario: The page changed after the round
- **WHEN** a person changes a page in the space, and opens it before the next round
- **THEN** it does not say that it is in step, and says it again after that round

#### Scenario: A page that was apart moves
- **GIVEN** a finished round that left the file of a page alone
- **WHEN** somebody moves this page, which makes no new version of its text
- **THEN** it never says that it is in step before the next round, and says that it changed

#### Scenario: Another page comes to the address
- **GIVEN** a page that was not the same as its file, and that moved away after the round
- **WHEN** another page comes to its old address
- **THEN** the other page gets nothing of what the round said about the first

#### Scenario: A page that the round made waits already
- **WHEN** a round makes a page from a new file, and this file changes before the round ends
- **THEN** the page does not say that it is in step

#### Scenario: A round does not end
- **WHEN** a round fails, is stopped in the middle, or only tries
- **THEN** nothing is told, and the page still has the time of the last round that ended

#### Scenario: Somebody else tells of a round
- **WHEN** a person, another agent, the login that kept the folder before, or one of another space tells that a round ended, or one for a folder that does not exist
- **THEN** all get the same refusal, which does not say whether there is such a folder, and no page changes what it says

#### Scenario: A page of a closed place
- **GIVEN** a folder whose pages stand in an open and in a closed place
- **WHEN** someone who reads only the open one looks at a page there
- **THEN** nothing says that there are other pages, how many, or whether one of them is not in step

#### Scenario: An old program
- **WHEN** a program that knows nothing of this keeps a folder in step, or a new program meets an old server
- **THEN** both go on as before, and the page says only which file it is
