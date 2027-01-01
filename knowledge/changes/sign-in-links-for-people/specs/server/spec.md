# Spec Delta

## MODIFIED Requirements

### Requirement: People sign in with their key
A person SHALL sign in once with the own key of a person, sent as a sign-in link or posted to the sign-in page, and get a cookie that scripts cannot read. The sign-in page MUST NOT show a field for a key: it SHALL tell a browser that is not signed in to open or ask for the sign-in link that the space's owner sent. A request with a cookie that could change something MUST have the origin of the server itself.

#### Scenario: A person signs in
- **GIVEN** a person's key and a browser with no session
- **WHEN** the person opens the sign-in link that carries that key behind `#`, uses the page, and signs out
- **THEN** the sign-in page has no field for a key and names no key, requests with the cookie work as with the key until then, and not after

#### Scenario: A signed-in person goes away
- **WHEN** a person signs in without TLS and sends nothing for more than 8 hours
- **THEN** they must sign in again, and in any case after 7 days

#### Scenario: Two servers run on one computer
- **WHEN** a person signs in to two servers on different ports of one computer with one browser
- **THEN** both stay signed in, and the cookie of one does not open the other

#### Scenario: Another page uses the cookie
- **WHEN** a page of another origin, or one that hides its origin, sends a write with the cookie
- **THEN** it is refused, and nothing changes

#### Scenario: The key of a signed-in person is ended
- **WHEN** the key is ended
- **THEN** the next request with the cookie is refused

### Requirement: Only people sign in to the page
The page for signing in SHALL take only the own key of a person. It MUST NOT show a field for a key: a browser that is not signed in is told to open or ask for the sign-in link that the space's owner sent.

#### Scenario: An agent tries the page
- **WHEN** the key of an agent or the login of a computer is sent to the page for signing in
- **THEN** it gets no cookie, and the page says how an agent logs in
