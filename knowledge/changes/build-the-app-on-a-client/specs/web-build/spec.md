# Spec Delta

## ADDED Requirements

### Requirement: The program builds without Node
The files of the app SHALL be in the repository and inside the program. `cargo build`, `cargo test` and installing the program MUST need no Node and no network for them.

#### Scenario: Only Rust is there
- **GIVEN** a copy of the repository on a computer without Node
- **WHEN** a person builds the program and opens the app
- **THEN** it works, and nothing was asked from another address

### Requirement: The built files belong to their source
The gate SHALL build the app again from the locked packages and compare it with the files in the repository, byte by byte. A difference SHALL fail and name the file and the command that mends it.

#### Scenario: Someone forgot to build
- **GIVEN** a change below `web/` without new built files
- **WHEN** the gate runs
- **THEN** it fails, and says to run `cargo xtask app`

#### Scenario: Someone changed a built file by hand
- **WHEN** one byte of a built file is changed
- **THEN** the gate fails and names that file

### Requirement: The folders have one direction
`client` SHALL use no other folder and no package. `views` SHALL use only the shapes of `client`. `design` SHALL use none of the others. A feature of `app` MUST use another feature only through its front file. Only one file of `client` SHALL ask the server.

#### Scenario: A wrong import
- **WHEN** `client` uses React, `views` uses the store, a part asks the server, or a page reaches into another feature
- **THEN** `cargo xtask check` fails for each, without Node, and names the file, the rule and what to do

#### Scenario: Someone makes markup from text
- **WHEN** a file below `web/` sets HTML from text, asks for an element by its class, or stores something in the browser outside the one place for it
- **THEN** the same check fails and names the line

### Requirement: Packages are chosen and never come by themselves
Every package SHALL have an exact version in the lock, be at least seven days old when it is taken, and run no script when it is installed. A new one MUST be on the list in the repository with its licence and its reason. The app SHALL carry the licences of what is in it.

#### Scenario: A package that nobody chose
- **WHEN** the lock gets a package that is not on the list, or one with an unknown licence
- **THEN** the check fails and names it, and what brought it

#### Scenario: A person looks for the licences
- **WHEN** a person opens the licences from the app, or in the archive of a release
- **THEN** each package that is inside the app stands there with its licence text

### Requirement: Loading has a budget
The files that a page needs before it can be read SHALL stay below a budget that is written in the repository, and the gate SHALL compare. The editor comes in a file of its own. The browser SHALL keep the files of the app until they change, and never ask for them again before that.

#### Scenario: A package makes the app heavy
- **WHEN** a change puts the first load above the budget
- **THEN** the gate fails, and says by how much and which packages grew

#### Scenario: A person comes back
- **GIVEN** a person who opened the app yesterday
- **WHEN** they open it again with the same version of the program
- **THEN** the browser asks for the page and its data, and for no script or style

### Requirement: Old and new pages stand side by side
While pages are replaced, each address SHALL be answered by exactly one of the two apps, for everybody. A link from one to the other SHALL work, with the same rights, names and side. A new page MUST only take an address when every walk for it passes.

#### Scenario: From a new page to an old one and back
- **WHEN** a person goes from a new page to an old one, and back with the browser
- **THEN** both open, they are still signed in to the same space, and unsaved words were saved or asked about before they left

#### Scenario: A new page has a fault
- **WHEN** a new page is taken back by its one line in the server
- **THEN** the old page answers there again, and nothing that was written with the new one is lost
