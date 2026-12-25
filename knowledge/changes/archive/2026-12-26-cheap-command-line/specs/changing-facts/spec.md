# Spec Delta

## ADDED Requirements

### Requirement: A batch understands the names of the options
A batch SHALL take `source`, `quote`, `public`, `valid_from` and `valid_until` as the options of the same names, and a source in `rests_on` as text. It MUST refuse two names for one thing, and any name it does not know.

#### Scenario: A batch uses the names of the options
- **WHEN** a batch gives a fact by the names of the options, and another gives the same by the names of the fields
- **THEN** both facts have the same content

#### Scenario: A batch says one thing twice
- **WHEN** a change gives both names of the evidence, the period or the public date
- **THEN** it is refused, nothing is written, and the message has both names

#### Scenario: A quote has no clear source
- **WHEN** a change gives a quote without a source, or with two
- **THEN** it is refused and told what to do
