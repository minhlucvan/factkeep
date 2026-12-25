# work-reviews Specification

## Purpose

How comments, approvals and refusals of a work are kept as facts, so that agents find what a person asked for and nobody relies on an old approval.

## Requirements

### Requirement: A decision belongs to one version
A decision SHALL count only for the version it rests on. A work with no decision, or with a decision on another version, MUST be shown as waiting.

#### Scenario: A version is approved
- **WHEN** a trusted approval rests on the latest version of a work
- **THEN** the work stands as approved

#### Scenario: An approved work gets a new version
- **GIVEN** a work approved at version 1
- **WHEN** version 2 is written
- **THEN** it waits again, and says that version 1 was approved

#### Scenario: A source of an approved work moves
- **GIVEN** an approved work that rests on `spend`
- **WHEN** `spend` gets a new version
- **THEN** both the work and its approval are listed as stale

### Requirement: Only a trusted decision counts
A decision SHALL count only if the caller can confirm that a person made it. The newest decision that is confirmed MUST decide where a work stands, whatever was written after it.

#### Scenario: An agent writes its own approval
- **GIVEN** a work that a person refused
- **WHEN** an agent writes an approval that cannot be confirmed
- **THEN** the work still stands as refused

### Requirement: Agents find what to do
The review list SHALL name each open comment, each refusal and each lapsed approval. A settled comment MUST NOT be listed.

#### Scenario: A person refused with a comment
- **WHEN** a work has a refusal, an open comment and a settled comment
- **THEN** the refusal and the open comment are listed, and the settled one is not
