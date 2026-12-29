## MODIFIED Requirements

### Requirement: Both sides stay in step
A change of a file SHALL reach its page as a new version. A page that has an approved version SHALL give its file only text that a person approved or a mandate accepted. A page that nobody ever approved SHALL give its file the newest text. A file that nobody changed MUST come back byte for byte. A round that stops at any moment MUST be finished by the next one without losing or doubling anything.

#### Scenario: A file changes
- **WHEN** a file is changed in the folder
- **THEN** its page has one new version with exactly these bytes

#### Scenario: A page changes
- **GIVEN** a page that nobody ever approved
- **WHEN** a person changes it in the space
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

## ADDED Requirements

### Requirement: A change that waits stays out of the file
While a change of an approved page waits, its file SHALL keep the approved text. A decision in the space SHALL reach the file in the next round, also if no page changed.

#### Scenario: An approved page changes
- **GIVEN** an approved page that says 91, and its file in step
- **WHEN** an agent, or a person in the app, changes it to 61, and a round runs
- **THEN** the file still says 91, the round makes no new version of the page, and it says that a change waits

#### Scenario: The yes comes
- **GIVEN** the same page, whose file still says 91
- **WHEN** a person approves 61, and a round runs
- **THEN** the file says 61

#### Scenario: The answer is no
- **GIVEN** the same page, whose file still says 91
- **WHEN** a person refuses 61, and a round runs
- **THEN** the file says 91, and nothing in the folder changed at any time

#### Scenario: A mandate accepts a change
- **WHEN** a mandate accepts a new version of an approved page, and a round runs
- **THEN** the file has the new text without a yes of a person

#### Scenario: An older version gets the first yes
- **GIVEN** a page that nobody ever approved, and whose file has its third version, written by the program
- **WHEN** a person approves the second one, and a round runs
- **THEN** the file has the text of the second one

#### Scenario: A yes is taken back
- **GIVEN** a page with two approved versions, and the program wrote the newer one into the file
- **WHEN** the person takes back the newer yes, and a round runs
- **THEN** the file has the text of the older one

#### Scenario: An approved page goes to the trash
- **GIVEN** an approved page and its file
- **WHEN** an agent moves the page to the trash, and nobody has agreed yet
- **THEN** the file stays. After the yes it goes to the trash of the computer, as today

#### Scenario: An approved page moves into the handbook
- **GIVEN** an approved page that moved into the handbook, where its old yes does not count
- **WHEN** a round runs, and then an agent changes the page
- **THEN** the file moved along with its bytes, and the change stays out of it until someone says yes

#### Scenario: A forged yes
- **WHEN** an agent writes a decision that looks like a yes of a person
- **THEN** the file keeps the approved text

#### Scenario: A second computer
- **GIVEN** two computers that keep the same pages in step
- **WHEN** a person changes the file of an approved page on the first one
- **THEN** the file on the second one keeps the approved text until someone says yes

### Requirement: What a person typed is not taken back
Text that did not come from the program itself MUST NOT be replaced by an older version, whatever anybody decides. An approved version that is newer than the text in the file SHALL replace it once that text is a version of the page, because it is kept there.

#### Scenario: A person changes the file of an approved page
- **GIVEN** an approved page and its file
- **WHEN** a person changes the file, and two rounds run
- **THEN** the page has one new version that waits, and the file has what the person typed

#### Scenario: Their text gets a no
- **GIVEN** the same file, whose new text waits
- **WHEN** someone refuses it, and a round runs
- **THEN** the file still has what the person typed, and the round names it as not approved

#### Scenario: A newer text is approved after theirs
- **GIVEN** the same file, whose text waits or was refused, and which nobody touched since
- **WHEN** a version that is newer than theirs is approved, and a round runs
- **THEN** the file has that version, and theirs is still among the versions of the page

#### Scenario: The file changes while another change waits
- **GIVEN** an approved page, a waiting change of its first line, and a file that still has the approved text
- **WHEN** a person changes the last line of the file, and a round runs
- **THEN** the new version of the page has both changes and waits, and the file has only that of the person

#### Scenario: The file changes where another change waits
- **GIVEN** an approved page, a waiting change of its first line, and a file that still has the approved text
- **WHEN** a person changes the first line of the file in another way, and a round runs
- **THEN** neither side is touched, and a person is asked

#### Scenario: A person deletes the file
- **GIVEN** an approved page and its file
- **WHEN** a person deletes the file, and the move of the page to the trash waits or gets a no
- **THEN** the file does not come back by itself

### Requirement: Files from before get the approved text back
The first round after the update SHALL find files with a text that waits or was refused, on pages that have an approved version. It SHALL put the approved text back only where the file is exactly what the program itself wrote.

#### Scenario: The program wrote a waiting text
- **GIVEN** a folder that an older program kept in step, and a file with a text of an agent that waits or was refused
- **WHEN** the new program runs its first round
- **THEN** the file has the approved text

#### Scenario: It is not known who wrote it
- **GIVEN** a file with a text that waits, and that came from a folder on this or another computer
- **WHEN** the first round runs
- **THEN** the file stays as it is, and the round names it as not approved

#### Scenario: Many would get another text
- **WHEN** so many files would get the approved text back that a person must agree
- **THEN** none of them is written, and the command says how many wait and what to run

#### Scenario: An older program meets the new record
- **GIVEN** a folder that the new program kept in step while changes waited
- **WHEN** an older program is started with the same record
- **THEN** it refuses and says to update it, and nothing is sent or written

### Requirement: The page and the command say what the file has
`factkeep folder status`, each round and the page itself SHALL say whether a change waits while the file has the approved text, and whether a file has a text that nobody approved. Whoever may not read a page MUST NOT hear of it.

#### Scenario: A change waits
- **GIVEN** an approved page with a waiting change, and a finished round
- **WHEN** a person opens the page, or runs `factkeep folder status`
- **THEN** both say that a change waits for a yes and that the file has the approved text, and not that a person must repair something

#### Scenario: A file has a text that nobody approved
- **GIVEN** an approved page, and its file with a text that was refused
- **WHEN** a person opens the page, or runs `factkeep folder status`
- **THEN** both say that the file has a text that nobody approved

#### Scenario: A page of a closed place waits
- **GIVEN** a folder whose pages stand in an open and in a closed place, and a waiting change in the closed one
- **WHEN** someone who reads only the open one looks at a page there
- **THEN** nothing says that there is another page or that a change waits

#### Scenario: An older program tells of a round
- **WHEN** a program that knows nothing of this tells that a round ended
- **THEN** the server takes it as before, and the page does not say that the file has the approved text
