## ADDED Requirements

### Requirement: One command changes a line
`factkeep artifact edit` SHALL change a page with old words and new words, from its options or as JSON, on a server and in a store of one's own.

#### Scenario: An agent changes two lines
- **WHEN** an agent runs `factkeep artifact edit reports/may --saw 3` with two pairs of `--old` and `--new`, or with the same edits as JSON on standard input
- **THEN** it prints version 4 and one line for each change, and not the page

#### Scenario: A pair is not whole
- **WHEN** someone gives `--old` twice and `--new` once, or both options and JSON
- **THEN** nothing is sent, and the message shows a line that works
