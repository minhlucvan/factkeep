# Spec Delta

## MODIFIED Requirements

### Requirement: The page belongs to one person and one workspace
The server SHALL show the app only to a browser that signed in, with the facts, tasks, artifacts, agents and keys of that key's workspace. No address or request MUST reach another workspace. A browser that is not signed in SHALL get a page with no fields that asks for the sign-in link the space's owner sent, and no field for a key.

#### Scenario: Someone is not signed in
- **WHEN** a browser without a good cookie asks for a page or for any of its data
- **THEN** it gets the page with no fields that asks for a sign-in link, or a refusal, and nothing from a workspace

#### Scenario: Someone asks for another workspace
- **GIVEN** two workspaces with an artifact, a task and a key each
- **WHEN** a person of one uses the names from the other in every address and act of the app
- **THEN** each says that there is no such thing, and nothing changes

#### Scenario: The key ends while the page is open
- **WHEN** a key is ended while its person looks at the app
- **THEN** the next act is refused, and the page asks them to sign in again

## ADDED Requirements

### Requirement: A person gets a sign-in link, not a key
The app SHALL give a person a sign-in link to get in, and MUST NOT show a person a Factkeep key to type, keep or hand over. A sign-in link SHALL be the space's address followed by `/sign-in#` and the person's secret, with a copy action; opening it SHALL sign that browser in. Inviting a person SHALL show the link once, sent privately, and MUST NOT show the raw key.

#### Scenario: Inviting a person shows a sign-in link
- **GIVEN** a person who may manage the space, and the window for Invite a person
- **WHEN** the manager names a person and the person is made
- **THEN** the window shows the sign-in link for them with a copy action, says it is sent privately and signs them in, and shows no key to type or copy

#### Scenario: A person's key from Logins and keys is a sign-in link
- **GIVEN** a person who may manage, in Logins and keys, with the window for Make a key
- **WHEN** the manager writes a name below `people/` into the form
- **THEN** the window shows that person's sign-in link with a copy action and not the raw key, and the link never appears again after the window closes

### Requirement: A key for a machine stays a key
A key for an agent or a computer SHALL stay a machine key: shown once, with a copy action, because a program types it. A sign-in link MUST NOT be offered for a name below `agents/`.

#### Scenario: A key for an agent stays a key
- **GIVEN** a person who may manage, in Logins and keys, with the window for Make a key
- **WHEN** the manager writes a name below `agents/` into the form
- **THEN** the window shows the key once with a copy action and no sign-in link

### Requirement: The space menu has no key for a person
The space menu SHALL offer a manager Invite a person and New space, and MUST NOT offer “Add one with a key” or any key to sign a person in. A person who may only read SHALL see neither Invite a person nor New space, and no key entry.

#### Scenario: The space menu has no key for a person
- **GIVEN** a person who may manage the space, and a person who may only read
- **WHEN** each opens the space menu
- **THEN** the manager sees Invite a person and New space, neither sees “Add one with a key” or an address to sign in with a key
