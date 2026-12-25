# Spec Delta

## ADDED Requirements

### Requirement: Factkeep's own names are not taken
A change that uses a name of Factkeep's own that this version does not know MUST be refused, also when it is only tried. Moving a fact into or out of `sys` MUST be refused.

#### Scenario: A reserved name is only tried
- **WHEN** someone tries to add, set or move to a name that is reserved and not known, without writing
- **THEN** each is refused as the real change is

#### Scenario: A fact would cross the border of sys
- **WHEN** someone moves a fact to `sys/reviews/a` or to `sys`, or a review to `team/a`
- **THEN** both are refused, the error says that `sys` is reserved, and nothing changes
