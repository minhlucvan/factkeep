# Spec Delta

## ADDED Requirements

### Requirement: A decision does not change what is stale
A new version SHALL make what rests on an earlier one stale as soon as it is written, also while it waits for a person. A yes or a no to it MUST NOT change that.

#### Scenario: The new version waits for a yes
- **GIVEN** `order` rests on `plan`, and `plan` on the approved version 1 of `germination`
- **WHEN** an agent writes version 2 of `germination`
- **THEN** `plan` and `order` are stale at once, and stay so after a yes and after a no
