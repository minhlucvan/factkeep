# Verification

## Red

Before the code was there, 29 December 2026:

```text
pnpm test frame/open-tabs   Error: Cannot find module './open-tabs.ts'
pnpm test frame/doable      Error: Cannot find module './doable.ts'
pnpm test settings          Tests  3 failed (3)
                            expected 'factkeep login https://facts.example.…' to be 'factkeep login https://facts.example.…'
                            TypeError: pluginCard is not a function (twice)
```

For the tests of part 1 no red run was kept: they were written beside the code.

## Green

```text
pnpm types   nothing to say
pnpm test    Test Files 110 passed (110), Tests 649 passed (649)
```

## Not run

- `cargo xtask verify`, and the walks in the browser. They still expect the names of before.
- A plugin in the running app: the space that was looked at has none.
