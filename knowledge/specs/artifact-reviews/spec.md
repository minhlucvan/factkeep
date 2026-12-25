# artifact-reviews Specification

## Purpose

How comments, approvals and refusals of an artifact are kept as facts, so that agents find what a person asked for and nobody relies on an old approval.

## Requirements

### Requirement: A decision belongs to one version
A decision SHALL count only for the version it rests on. An artifact with no decision, or with a decision on another version, MUST be shown as waiting.

#### Scenario: A version is approved
- **WHEN** a trusted approval rests on the latest version of an artifact
- **THEN** the artifact stands as approved

#### Scenario: An approved artifact gets a new version
- **GIVEN** an artifact approved at version 1
- **WHEN** version 2 is written
- **THEN** it waits again, and says that version 1 was approved

#### Scenario: A source of an approved artifact moves
- **GIVEN** an approved artifact that rests on `spend`
- **WHEN** `spend` gets a new version
- **THEN** both the artifact and its approval are listed as stale

### Requirement: Only a trusted decision counts
A decision SHALL count only if the caller can confirm that a person made it. The newest confirmed decision about a version MUST decide where that version stands, whatever was written after it. A decision about another version MUST NOT change it.

#### Scenario: An agent writes its own approval
- **GIVEN** an artifact that a person refused
- **WHEN** an agent writes an approval that cannot be confirmed
- **THEN** the artifact still stands as refused

#### Scenario: A decision about an older version comes later
- **GIVEN** an artifact whose newest version is approved
- **WHEN** a person then refuses an older version
- **THEN** the newest version is still approved

### Requirement: Agents find what to do
The review list SHALL name each open comment, each refusal and each lapsed approval. A settled comment MUST NOT be listed.

#### Scenario: A person refused with a comment
- **WHEN** an artifact has a refusal, an open comment and a settled comment
- **THEN** the refusal and the open comment are listed, and the settled one is not
