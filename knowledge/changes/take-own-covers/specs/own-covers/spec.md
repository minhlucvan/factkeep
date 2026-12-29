# Spec Delta

## ADDED Requirements

### Requirement: An image of the space can be a cover
A person SHALL be able to choose an image of the space as the cover of a page. An address outside of the space, and what is no image, MUST be refused.

#### Scenario: A person chooses their picture
- **WHEN** a person chooses an image of the space as the cover, and then one that comes with Factkeep
- **THEN** the page has the first one and then the second one, and nothing else of the page changed

#### Scenario: What cannot be a cover
- **WHEN** someone names an address on the web, a page of text, an SVG, and an image of another space
- **THEN** each is refused, and none is loaded

#### Scenario: The image stands in a closed place
- **WHEN** someone opens the page who may not see the image, or tries to choose it
- **THEN** they learn no more of it than its address on the page, and choosing it is refused as if nothing stood there

#### Scenario: The image goes away
- **WHEN** the image goes to the trash and comes back
- **THEN** the page has no cover meanwhile, and has it again after that
