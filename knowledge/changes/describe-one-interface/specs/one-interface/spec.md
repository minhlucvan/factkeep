# Spec Delta

## Purpose

The one described way in which the app, the command line, agents and other programs read a space and change it, so that nobody gets other rules and an old program is told when it no longer fits.

## ADDED Requirements

### Requirement: Everything that can be asked is described
The server SHALL give a description in OpenAPI 3.1 of every address below `/v1`, with what it takes, what it gives, the role it needs and its refusals. It MUST be made from the same types that read the requests and write the answers. An address that is not described MUST NOT exist.

#### Scenario: A program reads the description
- **WHEN** a program without a key asks for `/v1/openapi.json`
- **THEN** it gets the description, which names no space, no person and nothing that is stored

#### Scenario: Someone adds an address and does not describe it
- **WHEN** a route below `/v1` or `/api` is added beside the table of routes
- **THEN** a check fails and names it

#### Scenario: A shape changes
- **WHEN** a field of a request or an answer changes, and the stored description does not
- **THEN** a check fails, and says which field of which action it is and how to write the description anew

#### Scenario: Answers are what the description says
- **WHEN** the tests of the server get an answer from any address below `/v1`
- **THEN** it is checked against the description, and one that does not fit fails the test

### Requirement: Everyone uses the same actions
Whatever changes something in a space SHALL be one of the described actions. The app, the command line, the tools over MCP and other programs MUST get the same rules, the same refusals and the same result for the same action.

#### Scenario: Four ways, one result
- **WHEN** the same change comes from the app, the command line, a tool and a plain request, by people and agents with the same role
- **THEN** each gets the same result or the same code of refusal, and the store holds the same

#### Scenario: Someone may not do it
- **WHEN** a key without the right role sends an action
- **THEN** it is refused before anything else is looked at, and the refusal names the role that is needed

### Requirement: An action that is sent twice is done once
An action SHALL take a number that the sender chooses. For 24 hours the server MUST NOT do an action with the same number of the same name in the same space again. It gives the first answer once more. Only actions that were done are remembered. Without a number an action is done each time that it comes.

#### Scenario: The answer was lost
- **GIVEN** an action that was done, and whose answer never arrived
- **WHEN** the same action comes with the same number
- **THEN** nothing is written, and the answer is the first one, with a header that says so

#### Scenario: Both come at the same moment
- **WHEN** the same action comes twice with one number while the first is still at work
- **THEN** it is done once, and both get the same answer

#### Scenario: One number for two things
- **WHEN** a number comes back with another action or other content
- **THEN** it is refused as `other_action`, and nothing is written

#### Scenario: The server stops in between
- **GIVEN** a server that was killed after it began with an action, and before it noted the end
- **WHEN** the action comes again
- **THEN** it is not done again. It is refused as `unsure`, and the refusal names the commit after which to look

#### Scenario: A right ended meanwhile
- **GIVEN** an action that was done
- **WHEN** it comes again after the key has ended or may do less
- **THEN** it is refused like any other request, and the first answer is not shown

#### Scenario: The answer held a secret
- **WHEN** an action that made a key comes again with its number
- **THEN** no second key is made, and the answer says that the first one cannot be shown again and how to end it

#### Scenario: Two people choose the same number
- **WHEN** two names, or two spaces, use the same number
- **THEN** both actions are done, and nobody learns of the other

### Requirement: A read that brings nothing new is short
An answer to a read by address SHALL carry a mark of its content. If the same person asks again with that mark and nothing has changed, the server MUST answer that and send no content. The right to read MUST be checked first, each time. No answer may be kept on the disk of a browser.

#### Scenario: Nothing has changed
- **WHEN** someone reads a page again with the mark that they got
- **THEN** the answer is 304 without content

#### Scenario: A yes came in between
- **GIVEN** a page that someone has read
- **WHEN** a person approves it, and the reader asks again with the old mark
- **THEN** the whole answer comes, although the words of the page are the same

#### Scenario: Someone lost the right to read
- **WHEN** a person whose key has ended asks with a good mark
- **THEN** they are refused, and do not learn whether something changed

### Requirement: An answer says whether it is complete
Every list, and every text that can be cut, SHALL say whether all of it is there. If not, it MUST give a word with which the rest is asked for, or name what could not be read. A list SHALL say at which commit it stands.

#### Scenario: A list is longer than one answer
- **WHEN** someone asks for a list and goes on with `next` until it is complete
- **THEN** each entry that stood there all the time comes exactly once

#### Scenario: Something changes between two parts
- **GIVEN** a list of which someone has the first part
- **WHEN** an entry is added, moved or removed, and they ask for the next part
- **THEN** no other entry is lost, and `upto` says that the second part is from a later moment

#### Scenario: A page cannot be read
- **GIVEN** a list with one stored thing that nobody can read
- **WHEN** someone reads the list to its end
- **THEN** it is not complete, and names that thing and what is wrong with it

#### Scenario: The word belongs to another question
- **WHEN** someone gives `next` of one list with other filters, or a word that they made up
- **THEN** it is refused, and the refusal says to begin again without it

### Requirement: A line about a changed page says what changed
A line of Today or of the journal about one page that changed SHALL say which properties changed, each with its name, what it held before and what it holds now. It names at most three, and says how many more there are. It SHALL say whether the title or the text changed too. It gives data and no sentence.

#### Scenario: Many values changed, or only the text
- **WHEN** five properties of one page change at once
- **THEN** the line names three of them, and says that there are two more
- **AND** if only the text changed, it names none and says that the text did

#### Scenario: A line that is no change
- **WHEN** someone makes a page, says yes to it, comments on it or moves it to the trash
- **THEN** the line says nothing of changed values

### Requirement: Tasks can be asked for by what they wait for
The list of tasks SHALL be able to give only those that are done and gave something that a person has yet to say yes to. A part of this list SHALL say how many there are in all.

#### Scenario: Someone looks for what waits for a yes
- **GIVEN** four tasks that are done and whose pages wait for a yes, a task that comes after one of them, one that is done and needs no yes, and one that needs a yes and is not done
- **WHEN** a person asks for the tasks that wait for a yes, in parts, and then says yes to one
- **THEN** exactly the four come, the newest first, and afterwards three

### Requirement: What changed is told against the right version
Today MUST compare with the version that this person saw last, and the journal with the version before the act. A version that the person wrote, or whose values they have seen, counts as seen. If there is no such version, or it cannot be read, the line stays and says nothing of this. No line may tell something that is later than the version it is about.

#### Scenario: A price changed twice since someone looked
- **GIVEN** a page with a price of 1.20 that a person has seen
- **WHEN** it becomes 1.30 and then 1.50, and they ask for Today
- **THEN** the line says that the price is 1.50 and was 1.20
- **AND** someone who saw it at 1.30 reads that it was 1.30

#### Scenario: The journal tells of each act
- **GIVEN** the same page
- **WHEN** someone reads the journal
- **THEN** one line says 1.50, was 1.30, and the older one says 1.30, was 1.20
- **AND** the older one says nothing of 1.50

#### Scenario: A task wrote a page several times
- **GIVEN** a task that saved one page twice before it ended
- **WHEN** someone reads the line of the task in the journal
- **THEN** it compares with the version before the first of the two

#### Scenario: An older version cannot be read
- **GIVEN** a page with an older version that nobody can read
- **WHEN** someone reads Today or the journal
- **THEN** every other line is there with its values

### Requirement: An unknown name gets the nearest right one
If a request names an action, a field, a page, a property, a view, a choice or a tool that is not there, the answer SHALL say which name it was, of what kind, and up to three that are nearest. It MUST take them only from what the asker may see. If nothing is near, it says so.

#### Scenario: A letter is wrong
- **GIVEN** a collection with the property `status`
- **WHEN** an agent asks for the rows with `staus`
- **THEN** it is refused with the name `staus`, the kind property, and `status` as the nearest

#### Scenario: Accents and capitals
- **GIVEN** a collection with the property `Größe`
- **WHEN** someone asks for the rows with `grosse`
- **THEN** the refusal names `Größe`

#### Scenario: An address that no page can have
- **GIVEN** a page at `reports/cafe`
- **WHEN** someone asks for `reports/café` or `Reports/Cafe`
- **THEN** the refusal says that no page can have such an address, and names `reports/cafe` if the asker may see it. If they may not, the answer is the same as for a name that exists nowhere

#### Scenario: A name of another space
- **WHEN** someone misspells a name that exists only in another space
- **THEN** the answer is the same as for a name that exists nowhere

### Requirement: A program that no longer fits is told
Each answer SHALL carry the number of the protocol, and a program SHALL send the one it was made for. The server MUST serve a program without a number like the newest one. If it no longer speaks a number it SHALL refuse with what to do, before it does anything. A change that breaks a program MUST raise the number.

#### Scenario: An old program comes
- **GIVEN** a server that speaks the protocols 2 and 3
- **WHEN** a program sends 1
- **THEN** it is refused as `old_client`. The refusal names 2 and 3, and says to update the program

#### Scenario: The server is older than the program
- **WHEN** a command is made for 3, and the server speaks only 2
- **THEN** the command changes nothing, and says that the server is older and who can update it

#### Scenario: Something was only added
- **GIVEN** a program that was made before an answer got a new field
- **WHEN** it reads this answer
- **THEN** it goes on as before, and the number is the same

#### Scenario: Someone breaks the protocol without noticing
- **WHEN** a described field, action or word goes away or a request needs one more field, and the number stays
- **THEN** a check fails and names what an old program would miss

### Requirement: Names for pages are the same everywhere
Wherever an answer names a page it SHALL give its identity as `id` beside its address `key`. A request may name either. If both come and lead to two pages, it MUST be refused. A read by an older address SHALL give the page where it is now, and say so. A change by an older address MUST be refused and name the new one.

#### Scenario: Someone uses the older address
- **GIVEN** a page that was moved
- **WHEN** a program reads it by its older address
- **THEN** the answer has the new `key`, the same `id`, and the older address in `moved_from`
- **AND** a change by the older address is refused and names the new one, and a change by the `id` is done

#### Scenario: The two do not fit
- **WHEN** a request gives the `id` of one page and the `key` of another
- **THEN** nothing is done, and the refusal names the address of each
