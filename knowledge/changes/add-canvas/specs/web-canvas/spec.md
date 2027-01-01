# Spec Delta

## Purpose

The browser surface of a canvas: what people draw and select, how frames are presented, how the work is used without a pointer, and the guards the app keeps around it.

## ADDED Requirements

### Requirement: The canvas has tools for thinking
The app SHALL offer text, sticky notes, shapes, connectors, ink, frames and page, fact and task cards. It SHALL let a person select, move and group elements, pan and zoom, and open a page or fact from its card. A reader who may not write MUST NOT be offered a tool that changes the canvas.

#### Scenario: A sketch is saved
- **WHEN** a person uses the tools to draw, write and place cards, and saves
- **THEN** every element is there when the canvas is opened again, with the same ID

#### Scenario: A selection moves together
- **WHEN** a person selects several elements and moves them
- **THEN** each selected element moves, and a connector that joins two of them still joins the same IDs

#### Scenario: A reader opens the canvas
- **WHEN** a person who may only read opens the canvas
- **THEN** the tools that change it are not offered, and a change is refused

#### Scenario: A card opens its page
- **WHEN** a person opens a page card or a fact card
- **THEN** the page or fact opens at the key the card names

### Requirement: Frames can be presented
A frame SHALL be a slide in present mode: next, previous and exit SHALL work from the keyboard, the editing surface is hidden while presenting, and no public link or guest access MUST be created.

#### Scenario: Presenting a frame
- **WHEN** a person starts presenting
- **THEN** the frames follow in their order with next and previous, and exit returns to the canvas

#### Scenario: No public link
- **WHEN** a person presents a frame
- **THEN** no public link and no guest access exist for it

#### Scenario: A reader presents
- **WHEN** a person who may only read presents the frames
- **THEN** presenting works, and nothing about the canvas is written

### Requirement: The canvas can be used without a pointer
A person SHALL be able to select an element, comment, hand over work, open a page, approve and present with the keyboard. A text or list outline beside the canvas MUST give every element a focusable entry, and the layout MUST work at 375 px for reading and approving, in light and dark, with reduced motion.

#### Scenario: Keyboard only
- **WHEN** a person uses only the keyboard
- **THEN** they can select an element, comment on it, hand over work, open a page, approve the page and present a frame

#### Scenario: The text outline
- **WHEN** a person opens the text or list outline
- **THEN** every element has a focusable entry with its words, and choosing one selects the element

#### Scenario: A narrow window
- **WHEN** the window is 375 px wide
- **THEN** the canvas can be read and a page approved without horizontal scrolling

#### Scenario: Reduced motion
- **WHEN** the system asks for reduced motion
- **THEN** transitions and automatic motion on the canvas are off

### Requirement: The canvas is native and runs no stored code
The app SHALL render a canvas with its own components, under its own Content Security Policy and Trusted Types. Stored canvas text MUST NOT run, no plugin code SHALL run in the app, and the engine's scripts and styles MUST come only from the app's own build.

#### Scenario: Stored text gives orders
- **WHEN** a sticky or a title holds a script, an event handler or a link that runs code
- **THEN** it is shown as text, and no code runs or host is loaded

#### Scenario: The app serves a canvas
- **WHEN** the app serves the canvas
- **THEN** the response carries the app's own policy and Trusted Types, and no inline handler or remote script runs

#### Scenario: A plugin is installed
- **WHEN** a bundle is installed
- **THEN** opening the canvas runs no code from it, and the app has no plugin UI runtime

### Requirement: The canvas stays usable at size and within budgets
The app SHALL keep a canvas usable with 2,000 elements, with no lost pointer events. Its first load and its later chunk MUST be measured against the app's load budgets; an exception MUST be named by the owner and MUST NOT become a precedent.

#### Scenario: A large canvas
- **WHEN** a canvas with 2,000 elements is opened and panned and zoomed on
- **THEN** pan, zoom and selection stay usable, no pointer event is lost, and the time is recorded

#### Scenario: The load is over budget
- **WHEN** a canvas build makes the first load or the chunk larger than its budget
- **THEN** the check fails unless the owner has signed a named pilot exception, and the production build is not accepted
