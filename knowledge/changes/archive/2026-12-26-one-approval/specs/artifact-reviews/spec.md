# Spec Delta

## MODIFIED Requirements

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
