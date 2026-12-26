# Spec Delta

## ADDED Requirements

### Requirement: The app shows what agents learned
The app SHALL have a page with the playbooks of the workspace, or of one scope and all below it. For each it SHALL show what it says, who gets it and why, how often it helped, and who worked on tasks that used it, with the owner of each agent. A person who may approve SHALL decide there, about exactly the version whose words are shown.

#### Scenario: A person looks at the playbooks of one scope
- **GIVEN** playbooks in `prices`, in `prices-old` and for the whole workspace
- **WHEN** a person chooses `prices`
- **THEN** only those of `prices` and below are there, each with all its words, and the address can be shared

#### Scenario: A person sees who used a playbook
- **GIVEN** a playbook that an agent used in a task whose result a person approved
- **WHEN** a person opens the page
- **THEN** it says that the playbook helped in 1 of 1 judged tasks, and names the agent and its owner

#### Scenario: A better playbook waits
- **GIVEN** an approved playbook, and a newer version that its writer proposed
- **WHEN** a person opens the page and refuses the newer one with a reason
- **THEN** they saw the words of both, and every agent still gets the approved version

#### Scenario: A person ends a playbook
- **WHEN** a person refuses the only approved version of a playbook
- **THEN** the page says that nobody gets it and why, and the person can approve it again

### Requirement: A result in doubt comes back to a person
If a playbook was refused, the board SHALL show each result of a task that used it to a person who may approve, until someone decides about that result again. The page of the result SHALL say why it is in doubt, and let the person say that this version still holds or refuse it, also if there is a newer version.

#### Scenario: A result in doubt still holds
- **GIVEN** an approved result of a task that used a playbook, and the playbook was refused since
- **WHEN** a person opens the result from the board and says that it still holds
- **THEN** it is approved again and gone from what waits

#### Scenario: An older result is in doubt
- **GIVEN** a result in doubt that has a newer version
- **WHEN** a person refuses the version in doubt with a reason
- **THEN** it is gone from what waits, and the newer version is as it was
