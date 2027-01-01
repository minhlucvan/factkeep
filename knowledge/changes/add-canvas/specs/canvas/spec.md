# Spec Delta

## Purpose

A canvas is a versioned artifact of elements, frames and references, where people sketch and place notes and agents can read the same objects without a second store.

## ADDED Requirements

### Requirement: A canvas is an artifact with versions
A canvas SHALL be a fact kept as an artifact, with a key, versions and history like any other artifact. Each save MUST add a version, and no save MUST overwrite or remove a stored version.

#### Scenario: A canvas is saved twice
- **WHEN** a person creates a canvas and saves it twice
- **THEN** the canvas has three versions, each readable, and the older ones remain

#### Scenario: A canvas is closed to a reader
- **WHEN** a person who may not read the canvas asks for it or for its versions
- **THEN** the answer is the same as for a canvas that is not there

#### Scenario: A canvas in a past view
- **WHEN** a person reads a canvas as of an earlier day
- **THEN** they see the version that the view may show, and a write in that view is refused

### Requirement: A canvas keeps stable elements and frames
Each element of a canvas SHALL have an ID that stays with it across versions, and SHALL be text, a sticky, a shape, a connector, ink, a frame or a card. A card that names a fact or page MUST name its key and the version where truth matters, and MUST NOT copy the value as truth.

#### Scenario: A move keeps the ID
- **WHEN** a person moves and resizes an element and saves
- **THEN** the element has the same ID in the new version, and a connector attached to it still leads to that ID

#### Scenario: A card follows its fact
- **GIVEN** a card that names a fact at version 2
- **WHEN** the fact gets version 3
- **THEN** the card still names the fact and version 2, and the canvas is marked stale because that source moved

#### Scenario: Two elements have one ID
- **WHEN** a saved canvas has two elements with the same ID
- **THEN** reading it is refused and the answer names the ID

#### Scenario: Words in a sticky are data
- **WHEN** a sticky contains a script or markup
- **THEN** the canvas shows it as text, and no code runs

### Requirement: A save is a checkpoint, not every pointer move
A canvas SHALL create a version at a checkpoint (idle, leaving, Save, or an interval), and MUST NOT commit a version for every pointer move. A save against an older version MUST be refused with the newer version named, and a save that does not finish MUST NOT be reported as saved.

#### Scenario: A long move
- **WHEN** a person drags elements for several seconds and then pauses
- **THEN** one version is written after the pause, and the moves before it do not each make a version

#### Scenario: Someone else saved first
- **GIVEN** a canvas at version 3
- **WHEN** one person saves from version 3 and another then saves from version 3
- **THEN** the second save is refused, the answer names version 4, and version 4 is unchanged

#### Scenario: The save does not reach the store
- **WHEN** the connection fails before the checkpoint is written
- **THEN** the canvas is not shown as saved, and the person is told that it is not saved

#### Scenario: Leaving the canvas
- **WHEN** a person leaves the canvas after a change
- **THEN** a checkpoint is tried, and the canvas opens at that version next time

### Requirement: A canvas can be read as an outline
A canvas SHALL give an outline with each element's ID, type, text, frame and references, so an agent can read it without an image. The outline MUST NOT show a fact that the reader may not read, and a cut answer MUST say what it left and how to get the rest.

#### Scenario: An agent reads the canvas
- **WHEN** an agent reads a canvas at a version, with or without a selection
- **THEN** it gets the version, the elements with IDs and words, the frames, the references and the selection as data

#### Scenario: A linked fact is closed to the reader
- **GIVEN** a canvas with a card that names a fact that a reader may not read
- **WHEN** that reader asks for the outline
- **THEN** the fact and its value are left out, and the card is shown as not readable

#### Scenario: The outline is long
- **WHEN** a canvas has more elements than one answer shows
- **THEN** the answer says how many more there are and how to read the rest, and the parts together hold every element once

### Requirement: A canvas follows the rights of its space
A canvas SHALL follow the roles and space wall of its artifact: a reader may read it, a writer may change it, an agent key sees what its space allows, and a key of another space MUST be answered as for a canvas that is not there.

#### Scenario: A reader tries to change it
- **WHEN** a person who may only read changes the canvas or accepts a proposal
- **THEN** it is refused and nothing is stored

#### Scenario: Another space asks
- **WHEN** a key of another space reads or writes the canvas
- **THEN** it is told that there is no such canvas

#### Scenario: An agent key reads the space
- **WHEN** an agent with a key reads the canvas
- **THEN** what it reads follows its space's rights, and a selection does not change those rights

### Requirement: An unreadable canvas stays unreadable
A reader that does not know the canvas body or its format MUST treat the canvas as unreadable, MUST NOT show it as another kind of page, and MUST NOT overwrite it. A malformed canvas MUST be reported with the reason and the stored version left as it is.

#### Scenario: An older reader opens it
- **WHEN** a reader that does not know the canvas body opens a stored canvas
- **THEN** it says that the canvas cannot be shown, and the stored bytes and versions are unchanged

#### Scenario: The canvas is malformed
- **WHEN** a stored canvas has an unknown format or a field that cannot be read
- **THEN** reading is refused with the reason, and the stored version is not changed

#### Scenario: An unsupported reader is asked to change it
- **WHEN** a reader that cannot read the canvas is asked to change it
- **THEN** it refuses to write, and says that it cannot read this canvas
