# Spec Delta

## ADDED Requirements

### Requirement: A person changes the names in Settings
**Settings → Space → Name** SHALL show the space's name with a small **Edit** control, and **Settings → You → Your account → Name** SHALL show the person's own name the same way. **Edit** SHALL show a small field with **Save** and **Cancel**, and a refusal beside it in plain words. A save SHALL refresh the side list, space menu, members, agents' owners and greeting without a new start of the page.

#### Scenario: The space is renamed in Settings
- **GIVEN** a person who may manage the space, in Settings → Space
- **WHEN** they press **Edit**, type another name and press **Save**
- **THEN** the action for the space's name is sent with the typed name, the questions that show a name are asked again, who this is is asked again, and the side list and the space menu show the new name without the page being loaded anew

#### Scenario: A person changes their own name in Settings
- **GIVEN** a person in Settings → You → Your account whose name is still “You”
- **WHEN** they press **Edit**, type their name and press **Save**
- **THEN** the action for their own name is sent with the typed name, the questions that show a name are asked again, who this is is asked again, and the name and the greeting show the new name without the page being loaded anew

#### Scenario: A name that is refused says why
- **GIVEN** a name that the server refuses, and the field of either name open
- **WHEN** they press **Save**
- **THEN** the words of the refusal stand beside the field in plain words, what they typed stays, and nothing is asked again
