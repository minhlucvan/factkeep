# Spec Delta

## Purpose

Talk about a canvas where the work stands: comments anchored to its elements, frames and regions, with people and agents in one thread.

## ADDED Requirements

### Requirement: A comment stays with its place on the canvas
A comment on a canvas SHALL anchor to an element, frame or region, or to the canvas as a whole, and its thread SHALL follow a chosen element's stable ID across versions. When the element is gone, the thread MUST fall back with the old content and MUST NOT move to a copied element.

#### Scenario: A comment on a sticky
- **WHEN** Ana comments on a sticky
- **THEN** the thread is anchored to that element, and Scout's reply stands in the same thread

#### Scenario: The element moves
- **WHEN** the sticky moves and a new version is saved
- **THEN** the thread opens on the same element ID

#### Scenario: The element is removed
- **WHEN** the sticky is removed in a new version
- **THEN** the thread falls back to its old place with the old words, and a copied element with the same words gets no thread

#### Scenario: A comment on a frame or region
- **WHEN** a person comments on a frame or a region
- **THEN** the thread is anchored to that frame or region and opens there

#### Scenario: A comment on the whole canvas
- **WHEN** a person comments on the canvas without choosing an element
- **THEN** the thread is anchored to the canvas, and no selection is required

### Requirement: A canvas thread names people and agents
A canvas thread SHALL accept replies from people who may work and from an agent named in it. Naming an agent MUST ask it a question and its answer MUST stand in the thread; only a person SHALL name an agent, resolve a thread or open it again.

#### Scenario: An agent is named
- **WHEN** Ana begins a thread and names an agent
- **THEN** the agent has a question with the words, and its answer stands in the thread with the facts it rests on

#### Scenario: A person is named
- **WHEN** Ana names Tom in a thread
- **THEN** the thread stands in the day of Tom until he replies or it is resolved

#### Scenario: An agent names an agent
- **WHEN** an agent replies and names another agent
- **THEN** it is refused, and the answer says that only a person asks an agent there

#### Scenario: A person who may not read is named
- **WHEN** Ana names someone to whom the canvas is closed
- **THEN** it is refused with that reason, and nothing is stored

#### Scenario: A reply opens the thread
- **GIVEN** a resolved thread
- **WHEN** a person replies to it
- **THEN** it is open; a reply of an agent stands there and leaves it resolved

### Requirement: A canvas thread is resolved and read by the right people
Whoever began a canvas thread, and whoever may approve, SHALL resolve it and open it again. A reader who may not work, an agent, and a key of another space MUST be refused, and a canvas closed to a reader MUST answer as a canvas that is not there.

#### Scenario: A thread is resolved and opened again
- **WHEN** Ana resolves their thread, and then opens it again
- **THEN** it leaves the open ones, and comes back with all that was said

#### Scenario: A reader or an agent resolves a thread
- **WHEN** a person who may only read, or an agent, resolves a thread or opens it again
- **THEN** it is refused, and the answer says who may

#### Scenario: A closed canvas is asked for
- **GIVEN** a thread on a canvas that is closed to Mai
- **WHEN** Mai asks for the threads of that canvas, or replies in one by its key
- **THEN** the answer is the same as for a canvas that does not exist

#### Scenario: A reply from a reader
- **WHEN** a person who may only read replies in a thread
- **THEN** it is refused, and nothing is stored
