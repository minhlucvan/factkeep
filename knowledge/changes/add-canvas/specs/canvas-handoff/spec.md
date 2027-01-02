# Spec Delta

## Purpose

Taking a canvas to a page or tasks without turning the canvas into a funnel: an ordinary page, one Plan page view, a pinned canvas version, approval and tasks on the page, and work that returns to the canvas.

## ADDED Requirements

### Requirement: New page opens an ordinary page
New page SHALL open an ordinary Factkeep page at its normal address and tab, with its history, comments, links, search and permissions. A plan page is one example; other page types, tasks and a session that stays on the canvas are valid. The canvas MUST NOT make a page by itself or require a plan.

#### Scenario: New page from the canvas
- **WHEN** a person chooses New page and a plan page
- **THEN** an ordinary page opens at its normal address and tab with page chrome and features, and the plan view renders it

#### Scenario: Another output
- **WHEN** a person chooses a summary, decision, brief or free page, or tasks
- **THEN** they get an ordinary page or task, and no plan is made

#### Scenario: No page is made
- **WHEN** a person only sketches and comments
- **THEN** no page is created and no plan is required, and the session is valid

#### Scenario: A reader opens the page
- **WHEN** a person who may only read opens the page
- **THEN** they see it with its page features; when they try to create one, it is refused

#### Scenario: The canvas and the page link
- **WHEN** the page is made
- **THEN** the page names the canvas, the canvas links to the page, and both links resolve

### Requirement: The plan page is a page view, not a new body
The plan page SHALL be an ordinary page whose content is shown by a plan view or template: goal, what is known, the approach, open questions, sources, tasks and the human check. It MUST NOT be a new fact kind, artifact body, canvas overlay or canvas-to-plan funnel.

#### Scenario: The plan page shows the plan
- **WHEN** the plan page opens
- **THEN** the goal, what is known, the approach, open questions, sources, tasks and the human check are shown as page content

#### Scenario: The plan page is edited as a page
- **WHEN** a person changes the page's text or tasks and saves
- **THEN** the page gets a new version like any page, and the plan view shows that version

#### Scenario: No plan overlay
- **WHEN** the plan page is open
- **THEN** it is at the page's own route and tab, and the canvas is not shown as an overlay behind it

#### Scenario: Another page is not a plan
- **WHEN** a person opens a summary, decision, brief or free page
- **THEN** it is an ordinary page and does not become a plan by default

### Requirement: A page pins the canvas version and lists its elements
A page made from a canvas SHALL pin the canvas at the version it used and list the element IDs it came from. A newer canvas version MUST mark the page stale until a person reviews or updates it; updating SHALL make a new page version; the page MUST NOT claim element-level citation through the existing citation fields.

#### Scenario: The page pins the canvas
- **WHEN** a page is made from canvas version 7
- **THEN** it names the canvas key and version 7 and lists the element IDs it used, and the canvas link opens that version

#### Scenario: The canvas changes
- **WHEN** the canvas gets version 8
- **THEN** the page is stale and asks for review, and its sources still name version 7

#### Scenario: The page is updated
- **WHEN** a person updates the page to canvas version 8
- **THEN** a new page version names version 8, the old page version stays, and the page is no longer stale from that change

#### Scenario: A passage claims a canvas element
- **WHEN** a page passage uses the existing citation place to name a canvas element
- **THEN** it is reported as not a place in the page and does not count as element-level provenance

#### Scenario: The page says where it came from
- **WHEN** the page is read
- **THEN** it says that it comes from the canvas at that version and names the element IDs, and it does not claim per-passage citations

### Requirement: A person approves the page and creates tasks from it
Only a person who may approve SHALL be able to approve a page made from a canvas; only a person who may work or approve SHALL be able to create tasks from an approved page. No task MUST be created from an unapproved page, no agent SHALL approve the page or create its tasks, and every task SHALL be an ordinary task that names the page and canvas at pinned versions.

#### Scenario: A person approves the page
- **WHEN** a person who may approve approves the page at version 1
- **THEN** version 1 is approved, and the approval names the person

#### Scenario: An agent tries to approve
- **WHEN** an agent approves the page
- **THEN** it is refused, and the page still waits

#### Scenario: Tasks wait for approval
- **WHEN** a person tries to create tasks from a page that is not approved
- **THEN** it is refused; when the page is approved, the tasks can be created

#### Scenario: Tasks are ordinary and pinned
- **WHEN** a person creates three tasks from the approved page
- **THEN** each is an ordinary task with an owner and inputs that name the page and the canvas at their versions, and they show in the task board and on the page, with no second tracker

#### Scenario: A reader creates tasks
- **WHEN** a person who may only read tries to create tasks
- **THEN** it is refused

### Requirement: Task state returns to the page and the canvas
A task created from a page made from a canvas SHALL show its state on that page and on the canvas. A change to the task's state MUST show where the page or canvas is shown, the link to the task MUST keep working, and the task MUST NOT be copied into a second tracker.

#### Scenario: A task moves
- **WHEN** a task's state changes
- **THEN** the page's task part and the canvas card or frame show the new state, and the link to the task resolves to it

#### Scenario: A task is done
- **WHEN** the task is done
- **THEN** it shows done where the page or canvas is shown

#### Scenario: A task waits for a person
- **WHEN** the task waits for a person, or has failed
- **THEN** the page and the canvas say so, and nothing is marked done

#### Scenario: The page is stale and tasks exist
- **WHEN** the canvas moves after tasks exist
- **THEN** the page says stale, the tasks and their links remain, and a person can update the page
