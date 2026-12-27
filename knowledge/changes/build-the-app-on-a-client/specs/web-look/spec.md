# Spec Delta

## ADDED Requirements

### Requirement: A theme is three choices
A theme SHALL be data: its form number, a name, an accent, one of the known grays and a contrast. All other colors are worked out from these. It MUST hold no address, no style text and no script. What does not fit is refused with what is wrong.

#### Scenario: A theme tries more
- **WHEN** someone stores a theme with an address, a style or an unknown field
- **THEN** it is refused, the field is named, and the look stays as it was

#### Scenario: A color that nobody can read
- **WHEN** a team chooses a pale yellow as its accent
- **THEN** words on it and in it are still at least 4.5 to 1 against their ground, in light and in dark, and the app says that it changed the color

### Requirement: The needs of a person come first
What the system or the person asks for, such as dark, more contrast, larger text or less motion, SHALL win over the choice of the person's own theme, that over the theme of the team, and that over ours.

#### Scenario: A team has a theme with low contrast
- **GIVEN** a person whose system asks for more contrast and less motion
- **WHEN** they open a space with a soft theme
- **THEN** the contrast is high, nothing moves, and the accent of the team stays where it can be read

### Requirement: No theme can hide a decision
No theme SHALL change which words stand beside a yes, their order, or whether they are in sight. One address SHALL open the app without any theme, for a person who cannot use it otherwise.

#### Scenario: The strangest theme that is allowed
- **GIVEN** the lowest contrast, and an accent that is the color of the page
- **WHEN** a person opens a page that waits for their yes
- **THEN** what the yes covers, "Yes, this is right" and "No" can be seen and read

#### Scenario: A person opens the app without a theme
- **WHEN** they add `?plain` to an address
- **THEN** the app has our own look in this tab, and nothing stored has changed

### Requirement: Every part works for everyone
Each menu, search box, dialog and list SHALL work with keys alone, at 375 pixels, in light and dark, with text of 200 percent, and say its name and state to a screen reader. After it closes, the keyboard MUST be where it was before.

#### Scenario: A person chooses from a long list
- **GIVEN** a search box with 200 names
- **WHEN** a person types two letters, goes down with a key, chooses with Enter, opens it again and leaves with Escape
- **THEN** the choice stands there, the keyboard is on the box, and each step had words for a screen reader: how many were found, which one is meant, and that it closed
