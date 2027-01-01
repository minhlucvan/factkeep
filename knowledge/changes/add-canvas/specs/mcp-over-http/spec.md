# Spec Delta

## MODIFIED Requirements

### Requirement: An agent needs only its key
`/mcp` SHALL offer the tools for facts, for tasks and for canvases to a client that sends a key, without a session. A key that may not write SHALL not be offered a tool that writes.

#### Scenario: A client connects with a key
- **WHEN** clients of the last two generations connect with a key
- **THEN** each lists the same tools and gets an answer, also after the server was started again

#### Scenario: A key may only read
- **WHEN** a key with `read` lists the tools and calls `write` or a canvas write anyway
- **THEN** no writing tool is listed, and the call is refused

#### Scenario: The tools are few
- **WHEN** an agent lists the tools
- **THEN** all of them with their descriptions take less than 12,000 characters
