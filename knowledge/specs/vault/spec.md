# vault Specification

## Purpose

The keys and values a server keeps for agents and their tools: known providers, general secrets and values, sealed storage, and who may change them.

## Requirements

### Requirement: Known services and general secrets
The vault SHALL keep entries of four kinds: a model provider, a known service, a general secret and a plain value. A known provider SHALL come from a preset that knows its name, environment name and hosts; a general secret or value has a name and a value. An entry SHALL say whether it is saved and which agents use it: through their model for a provider, or as a grant.

#### Scenario: A known service is added
- **GIVEN** a space whose manager is in Settings → Vault
- **WHEN** the manager adds GitHub with a token
- **THEN** the vault lists GitHub as a saved service with GITHUB_TOKEN as its environment name and api.github.com among its hosts

#### Scenario: A general secret and a value are added
- **GIVEN** a manager in Settings → Vault
- **WHEN** they add the secret SHOP_DB and the value SHOP_BASE_URL with shop.example
- **THEN** both are listed, SHOP_DB as a secret with no readable value and SHOP_BASE_URL with its value shown

#### Scenario: A key is replaced
- **GIVEN** a saved DeepSeek provider
- **WHEN** the manager replaces its key
- **THEN** the new key is sealed, the old one is gone, and every agent whose model uses a route with it uses the new one at its next start

### Requirement: Values are sealed and never returned
A secret value SHALL be sealed at rest and MUST NOT appear in an answer after it is saved, a log, a refusal, an error message, or a backup made by the server without its master key. A plain value is returned only to a manager.

#### Scenario: A secret is never returned
- **GIVEN** a saved GitHub token
- **WHEN** any read or action of the vault is answered, or the server log is read
- **THEN** the token is in none of them, only its name, kind, environment name and users

#### Scenario: A read-only person sees no value
- **GIVEN** a person who may read but not manage the space
- **WHEN** they read the vault
- **THEN** they see the entries and their grants, and no value of any entry

#### Scenario: A value is shown only to a manager
- **GIVEN** a plain value SHOP_BASE_URL
- **WHEN** a manager reads the vault
- **THEN** its value is shown; a person who may only read or write does not see it

#### Scenario: A missing master key refuses with a clear message
- **GIVEN** a vault whose master key is missing or unreadable
- **WHEN** the vault is read or a secret is added
- **THEN** the answer names the missing key and says what to do, no secret is returned, and the rest of the server still answers

### Requirement: The vault is sealed at rest
Secrets in the vault database SHALL be ciphertext under a 32-byte master key. On a Mac the master key SHALL be in the login Keychain where available, and on a server in a key file outside the server folder or an environment variable. Backup SHALL copy the vault and its metadata and MUST NOT copy the master key.

#### Scenario: The vault is sealed at rest
- **GIVEN** a saved secret and a vault with its master key
- **WHEN** the database file is read without the key
- **THEN** the secret is not in it in clear text, and with the key it can be used again

#### Scenario: A wrong key is reported, not hidden
- **GIVEN** a sealed vault opened with another master key
- **WHEN** the secret is used
- **THEN** the refusal says that the vault key is not the one that sealed it

### Requirement: Only a manager changes the vault, and agents never read it
A person who may manage the space SHALL be the only one who adds, replaces or removes an entry. A browser session or the manager's own key is enough; a computer or agent key is refused. An agent login SHALL NOT read the vault, its entries or its values, nor the models or any agent's access through the API.

#### Scenario: A writer cannot change the vault
- **GIVEN** a person who may write but not manage
- **WHEN** they try to add or replace an entry
- **THEN** the answer is forbidden and nothing changes

#### Scenario: An agent cannot read the vault
- **GIVEN** an agent login of the space
- **WHEN** it asks for the vault, the models or an agent's access
- **THEN** the answer is forbidden

#### Scenario: A manager changes a value
- **GIVEN** a manager's browser session
- **WHEN** they add a secret with a missing or wrong field
- **THEN** the answer names the field and does not echo the value

### Requirement: A used entry is not removed
Removing a vault entry SHALL be refused while a route or an agent's grant uses it, and the answer SHALL name the users: the agents by name for a grant, and the route or the default model for a provider. Removing an entry that nobody uses SHALL remove its secret and metadata.

#### Scenario: A used entry is not removed
- **GIVEN** a GitHub entry granted to the agent builder
- **WHEN** the manager tries to remove it
- **THEN** the removal is refused and the answer names builder

#### Scenario: An unused entry is removed
- **GIVEN** a general secret no agent is granted
- **WHEN** the manager removes it
- **THEN** it is gone from the vault and its secret with it
