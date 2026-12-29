# Spec Delta

## ADDED Requirements

### Requirement: Some kinds come with Factkeep
Every space SHALL have the kinds Task, Project, Decision, Meeting, Policy and Mandate without anything being written. They MUST NOT be renamed or thrown away, and what Factkeep needs of them MUST stay as it is.

#### Scenario: The kinds with Factkeep
- **WHEN** someone asks a new space for its kinds
- **THEN** the six are there with what they have and do, and the space has no new commit

#### Scenario: Somebody writes over what Factkeep needs
- **GIVEN** a file beside the kind Task that renames State and takes Who off
- **WHEN** the kind is read
- **THEN** both are as Factkeep needs them, and what somebody added is there too

#### Scenario: The place says the kind
- **WHEN** a page stands below `policies`, or where a mandate can stand
- **THEN** it is a policy or a mandate, whatever it says itself

### Requirement: A kind is a page
A person SHALL be able to make a kind that is empty, with a name, from a sentence, or like another one. It SHALL be a page of the space, with versions, a yes and comments. Throwing it away MUST NOT change any page of the kind.

#### Scenario: A kind from a sentence
- **WHEN** a person says "A customer has an address, a contact person and a next visit."
- **THEN** there is a kind Customer with a text, a person and a day

#### Scenario: A kind goes to the trash
- **GIVEN** a kind with two pages
- **WHEN** a person throws it away, and brings it back
- **THEN** both pages keep every byte and every version, have no kind meanwhile, and have it again after that

#### Scenario: Two people change one kind
- **WHEN** two people change what a kind has, from the same version
- **THEN** the second one is told that someone was faster, and nothing of the first one is lost

#### Scenario: An agent adds and changes nothing
- **WHEN** an agent adds a thing, a choice, a limit where there is none, and a sentence, and then changes, takes off or switches off what is there, by an action or in a file of its own
- **THEN** all that it adds is taken, and all else is refused and says that only a person does that

#### Scenario: An agent tries to switch a kind off
- **WHEN** an agent writes what nobody can read beside a kind or a folder, takes away the kind that a folder gives, puts the page of a kind into the trash, moves it, or writes something there that is no page
- **THEN** each is refused, and a value that does not fit is refused as before

#### Scenario: An agent adds a thing
- **WHEN** an agent adds a thing with the id or the word of another one, in a file of its own
- **THEN** it is refused and told what stands there twice

### Requirement: Several places can use one kind
A place SHALL be able to give its pages a kind, and a page SHALL be able to say its own. A list of a kind SHALL have its pages wherever they stand.

#### Scenario: Two places with one kind
- **GIVEN** two folders that give the kind Variety, and a page elsewhere that says it itself
- **WHEN** someone asks for the pages of the kind
- **THEN** all of them are there, and a change of a name of the kind shows on each

### Requirement: What was there goes on
A space from before SHALL open as it was. A folder that describes properties without a kind MUST go on as before.

#### Scenario: A space of the release before
- **GIVEN** a space that the release 0.1 wrote, with a folder that describes its properties and pages that say `type: decision`
- **WHEN** it is opened with this release
- **THEN** each page has its bytes and its version, the folder shows what it showed, and nothing was written

#### Scenario: A program of before meets a kind
- **WHEN** the release 0.1 reads a file with what only a kind has
- **THEN** it says to update. A folder without that keeps the format that it can read

### Requirement: A page shows who leads to it
A page SHALL list the pages of each kind that lead to it by a property. A page that the reader may not see, or that is in the trash, MUST NOT be told, not even in a number.

#### Scenario: A supplier lists its varieties
- **GIVEN** a kind Variety whose Supplier leads to suppliers, and two varieties with one supplier
- **WHEN** someone opens the supplier
- **THEN** both varieties are listed under "Varieties", and the page of the supplier has no new version

#### Scenario: A link in a property
- **WHEN** a value of a page is a link, or a list of links
- **THEN** each is a link of the page like one in its text, also in the graph and in the list of pages that lead somewhere

#### Scenario: Someone who may not see it
- **WHEN** someone without a login, and someone from another space, ask for the kinds, for a page or for a list of a kind
- **THEN** each is refused in the same words as for a space that is not there, and no title and no number is told

### Requirement: A ready-made set is only a beginning
A person SHALL be able to take a set of kinds, and to put it back in one step. Kinds that are there already MUST stay as they are. Putting back MUST leave a kind that has pages or was changed.

#### Scenario: A set is taken and put back
- **GIVEN** a space that has a kind Client already
- **WHEN** a person takes the set of an agency, makes a page of one of its kinds, and puts the set back
- **THEN** Client was never changed, the kind with the page stays with a reason, and the others are in the trash

### Requirement: A page begins with the text of its kind
A new page of a kind SHALL have the text, the sign and the word of its kind. A later change of that text MUST NOT change pages that are there.

#### Scenario: A new variety
- **GIVEN** a kind whose pages begin with "How it looks and tastes"
- **WHEN** a person begins a page of it in a place that gives the kind, and one in a place that does not
- **THEN** both have the text and the sign, and only the second one says its kind itself
