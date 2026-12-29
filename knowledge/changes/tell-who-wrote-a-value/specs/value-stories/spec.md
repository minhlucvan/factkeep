# Spec Delta

## ADDED Requirements

### Requirement: A value says who wrote it
For each value of an opened page the server SHALL say who wrote it and when. A version that changed something else MUST NOT count as writing the value.

#### Scenario: Someone changes the text after that
- **GIVEN** a value that Ana wrote, and three later versions by an agent that changed only the text
- **WHEN** the page is opened
- **THEN** the value is from Ana, with the day of her version

#### Scenario: What stood there before
- **WHEN** someone asks for the story of a value that changed twice and came back once
- **THEN** each value is there with its author, its time and its version, the newest first

#### Scenario: A page of 200 versions
- **WHEN** a value of such a page is asked for
- **THEN** the last twenty changes are told, and that there are more

#### Scenario: A page with many versions
- **WHEN** such a page is opened
- **THEN** its versions are read back only to where each value began, and of each only the lines at the top

### Requirement: A value says from what it comes
The story SHALL name the task, the page, the folder or the words of the writer from which a value comes, if they are known. It MUST NOT guess.

#### Scenario: Each source
- **WHEN** values come from a task, with words of the writer, from a folder, and from a person in the app
- **THEN** each says so, and the last one names no source

### Requirement: A waiting value is taken where it stands
A person who may approve SHALL be able to take one waiting value, or refuse it. Nothing else of the proposal MUST be taken with it.

#### Scenario: A person takes it
- **GIVEN** a proposal of an agent that changes Germination and a sentence
- **WHEN** a person takes the value
- **THEN** the page has one new version with only this value changed, and the sentence still waits

#### Scenario: Its words are part of another change
- **GIVEN** a proposal in which another change needs the words of the value, or could not be found any more with it
- **WHEN** a person opens the page
- **THEN** the value is not offered alone, and the proposal waits as a whole

#### Scenario: It is not what the person saw
- **WHEN** the page or the proposal changed after the person opened it
- **THEN** nothing is taken, and the person sees what is there now

#### Scenario: Someone who may not
- **WHEN** an agent, a reader, someone without a login and someone from another space ask for a story and take a value
- **THEN** the reader and the agent can read the story and take nothing, and the others learn nothing, not even whether there is such a page
