# Spec Delta

## ADDED Requirements

### Requirement: A link from the browser can be read
`get` SHALL take the address of a page of a server and give its text, under the name of whoever runs it. A key MUST go only to the server that it belongs to.

#### Scenario: A person gives an agent a link
- **GIVEN** an agent that is logged in to a server
- **WHEN** it runs `get` with the address of a report from the browser
- **THEN** it gets the text of that report

#### Scenario: The link leads elsewhere
- **WHEN** `get` gets the address of a server for which there is no login, also with a key in `FACTKEEP_KEY`
- **THEN** no request is sent, and the message says how to log in there

### Requirement: A fact says where its page is
On a server, `get` SHALL give the full address of the page of each fact that was asked for by its key. A view of the past MUST NOT have one, because a page shows what is there now.

#### Scenario: An agent passes on a page
- **GIVEN** an agent that found a report by its key on a server
- **WHEN** it runs `get` with that key, as text or as JSON
- **THEN** it reads the address of the page, and that address leads to this report

#### Scenario: There is no page to name
- **WHEN** `get` runs with a folder, with a date in the past, or over a store without a server
- **THEN** no address of a page is in the answer
