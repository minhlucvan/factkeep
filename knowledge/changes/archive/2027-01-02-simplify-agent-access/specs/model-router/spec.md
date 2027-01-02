# Spec Delta

## MODIFIED Requirements

### Requirement: Providers and routes
A model provider SHALL be a vault entry whose preset knows its protocol and base address. A route SHALL have a name, one door (Anthropic or OpenAI) and an ordered list of one to eight models, each a provider and a model name. Every provider in a route SHALL speak the route's door. A route SHALL refuse a missing provider or a model name that is empty or too long.

#### Scenario: A route is added
- **GIVEN** a saved DeepSeek provider
- **WHEN** a manager adds the route Fast with the Anthropic door and DeepSeek deepseek-flash
- **THEN** the route is listed with its model and door and the provider is named

#### Scenario: A route mixes only its protocol
- **GIVEN** a saved OpenAI provider and an Anthropic door
- **WHEN** a manager adds a route with both in one door
- **THEN** it is refused and the answer names the provider whose protocol does not match

#### Scenario: A route change needs a yes for a new provider
- **GIVEN** a route Smart used by the agent builder
- **WHEN** a manager changes Smart to add another provider without saying yes
- **THEN** the change is refused as needs_yes and names the providers and the agents; the same change with the yes is accepted

#### Scenario: A provider route key
- **GIVEN** a provider without a saved key
- **WHEN** a manager adds a route that uses it
- **THEN** the route may be stored, and resolving it for a run or a launch is refused with a message that names the missing key

### Requirement: The router chooses the model and falls back before a stream begins
The router SHALL set the model from the agent's route and ignore the model the client names. It SHALL try the route's models in order when a call fails before a response begins (transport error, timeout, 401, 402, 403, 408, 409, 425, 429, 5xx), MUST NOT fall back on 400, 413 or 422, and MUST NOT fall back once a 2xx response has begun. The provider key SHALL be added by the router and MUST NOT be logged or returned to the client.

#### Scenario: The router adds the provider key
- **GIVEN** a route to a stand-in Anthropic provider
- **WHEN** an agent token calls the Anthropic door
- **THEN** the provider receives the request with its own key and the route's model, and the agent's own token is not forwarded

#### Scenario: The first model fails and the next answers
- **GIVEN** a route with two models and a first provider that answers 500
- **WHEN** the call is made
- **THEN** the second provider is called and its answer is returned

#### Scenario: A 400 does not fall back
- **GIVEN** a route with two models and a first provider that answers 400
- **WHEN** the call is made
- **THEN** the client receives the 400 and the second provider is not called

#### Scenario: A stream is not fallen back after it begins
- **GIVEN** a route with two models and a first provider that starts a 200 stream and then breaks
- **WHEN** the call is made
- **THEN** the client gets the broken stream and the second provider is not called

#### Scenario: A stream is passed as it arrives
- **GIVEN** a stand-in provider that sends chunks slowly
- **WHEN** a client calls the door
- **THEN** the first chunk reaches the client before the provider has sent the last

#### Scenario: An error does not echo a key
- **GIVEN** a provider that answers 401 with the key in its body
- **WHEN** the router answers the client
- **THEN** the client's error does not contain the provider key or the prompt

## REMOVED Requirements

### Requirement: Usage is counted
**Reason**: Usage is kept per route and agent now; the profile column is gone.
**Migration**: Nothing to do; usage is today's count only.

### Requirement: Two model doors and profile tokens
**Reason**: Profile tokens are gone. The two doors stay, and a token names the workspace and the agent, whose current model the router resolves on every call.
**Migration**: Every profile token (`fkp_`) stops opening the router because the token key label and the prefix changed (`fka_`). A runner or window gets a new agent token at its next start.

## ADDED Requirements

### Requirement: Two model doors and agent tokens
The server SHALL answer POST /router/anthropic/v1/messages, POST /router/openai/v1/chat/completions and GET /router/openai/v1/models. A call SHALL be authenticated by an agent token, never by an fk_ access key, and the token SHALL name the workspace and the agent. The router SHALL resolve the agent's current model on each call, so a change applies at the next call. A door SHALL refuse an agent whose model uses the other door.

#### Scenario: An agent token opens its door
- **GIVEN** the agent builder with an Anthropic model route and its token
- **WHEN** the token calls the Anthropic door
- **THEN** the call is answered from the agent's route

#### Scenario: A wrong door is refused
- **GIVEN** an Anthropic agent token
- **WHEN** it calls the OpenAI door
- **THEN** the error is protocol-shaped and says the agent has no OpenAI model

#### Scenario: An fk_ key cannot open the router
- **GIVEN** a person's access key
- **WHEN** it calls either door
- **THEN** the call is refused and no provider is called

#### Scenario: A removed model stops its token
- **GIVEN** an agent token that worked
- **WHEN** the agent's model is removed, or the route it uses is gone
- **THEN** the next call is refused and no provider is called

#### Scenario: A tampered token is refused
- **GIVEN** an agent token with any byte changed or past its expiry
- **WHEN** it calls a door
- **THEN** the call is refused with a protocol-shaped error and no provider is called
### Requirement: Usage is counted by route and agent
The router SHALL count the tokens and calls of each answered model call, and SHALL keep them per UTC day, route and agent. The Models screen SHALL show today's tokens and calls.

#### Scenario: Usage is counted per route and agent
- **GIVEN** an agent and route and a stand-in provider that reports its usage
- **WHEN** the call is answered
- **THEN** the Models answer shows the tokens and calls under that route and agent

#### Scenario: A stream counts its tokens
- **GIVEN** a stand-in provider whose stream reports usage at its end
- **WHEN** the stream is answered
- **THEN** its tokens are added to that route's usage
