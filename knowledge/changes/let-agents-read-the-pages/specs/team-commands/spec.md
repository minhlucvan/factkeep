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
