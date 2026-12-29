# Verification

## Red

29 December 2026, with the three routes taken out of the table:

```text
cargo test -p factkeep --test server -- places:: a_place_moves_only_where
test result: FAILED. 0 passed; 10 failed
{"code":"unknown_name","kind":"action","message":"there is no action `place.move`, and nothing here has a name like it: …
```

So this shows that each test needs the actions. It does not show that each of them fails without its own rule: the rules were
written before this run. A first run failed in its setup and proved nothing.

The first run with the routes had 3 of 10 red. Those tests were wrong and not the code: two read the mark of the trash where
it does not stand, and one expected that an agent can suggest to throw away a mandate. It cannot.

```text
pnpm test words   Tests  1 failed | 7 passed (8), a server without the action was told in words
```

The test of what a person hears after a move was written beside the code.

## Green

```text
cargo test -p factkeep --test server -- places:: folders:: after_a_move:: attacks::
test result: ok. 53 passed; 0 failed; 1 ignored
cargo test -p factkeep-app --test moving
test result: ok. 19 passed; 0 failed
pnpm types   nothing to say
pnpm test    Tests 704 passed (704)
```

## Not run, or not green

- `cargo test -p factkeep-server api::`: 11 pass, and `it_is_the_stored_one` fails, because `docs/openapi.json` does not have
  the three actions yet. It is built when the branches are joined.
- `cargo xtask verify`, and the walks in the browser.
- In the browser only this was tried, against a server with these actions and with pages made for it: a folder with two pages
  moved and came back with "Undo", and went to the trash and came back. The page that was read went along both times.
- A place that came from a folder outside was refused as it should be, but in words with addresses in them. A person needs
  simpler ones.
