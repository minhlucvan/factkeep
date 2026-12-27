# Spec Delta

## ADDED Requirements

### Requirement: Only what a person touched is sent
The editor SHALL know for each part of a page whether the person changed it, and send the others by their number only. A part that it cannot draw SHALL stand there as it is written, and MUST never be changed by drawing, by the cursor or by undoing.

#### Scenario: A person types and takes it back
- **GIVEN** a page with tables, code, notes, front matter and parts that the editor does not know
- **WHEN** a person types into each part that can be written in, and undoes all of it
- **THEN** every part is sent as unchanged, and no version is written

#### Scenario: A part is moved
- **WHEN** a person moves a list above a heading with the keyboard
- **THEN** both parts keep every byte, and only their order is new

### Requirement: Every way of typing works
The editor SHALL take letters that are put together from several keys, by the keyboard of a phone, by dictation or by an input method. Nothing MUST be saved or drawn anew in the middle of such a letter.

#### Scenario: Letters with several signs
- **WHEN** a person writes "đường" and "Zoë" with an input method, while news arrives and a save runs
- **THEN** exactly these words stand in the page and in the stored text

### Requirement: Pasting brings words and no code
What a person pastes or drops SHALL become words. A part that was copied in the app keeps its form. The app MUST not hand foreign HTML to the browser to read, and MUST not weaken the rules of the server for it. If form was lost, the app SHALL say so.

#### Scenario: Something from another website
- **GIVEN** a clipboard with formatted text, a picture from elsewhere and an event attribute
- **WHEN** a person pastes it
- **THEN** the words stand there in their paragraphs, nothing runs, nothing is asked from another address, and one line says that the form was left out

#### Scenario: A table from a page of ours
- **WHEN** a person copies a table in one page and pastes it into another
- **THEN** it is a table there with the same cells

### Requirement: Comments are possible only on the text
A person SHALL be able to comment on words of the stored text and nowhere else. Whether a place can carry a comment SHALL be a value of that part, and MUST not depend on how it is drawn or on a class.

#### Scenario: Words that the app says itself
- **GIVEN** a page with the line that asks for a new look, properties, a mark that says the old value, and hidden notes
- **WHEN** a person selects words in each of these, and then words of the text
- **THEN** only the last one offers a comment, and it carries the version and the exact words. This stays so when every class has another name

### Requirement: The editor can be left
A person with keys only SHALL reach the text, write, open the menu of a part and leave again. A screen reader SHALL hear that it can be written in, what each part is, and whether it is saved.

#### Scenario: In and out with keys
- **WHEN** a person goes with Tab from the title into the text, writes, and wants to go on to the questions
- **THEN** Escape and then Tab leads there, and a line says so when the text gets the keyboard

### Requirement: Without the editor the page can still be read
If the part of the app that edits cannot be loaded, the page SHALL still show its text, what a yes covers and the yes itself, and say that writing is not possible now.

#### Scenario: The editor does not come
- **GIVEN** a server that does not give the file of the editor
- **WHEN** a person opens a page that waits for their yes
- **THEN** they read all of it, see what the yes covers, and can say yes. One line says that they cannot write now
