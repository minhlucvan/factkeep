# Verification

Each task adds its own `###` below these headings.

## Red

### The window for a new page, from 1.1

```text
$ pnpm exec vitest run app/new-page
Error: Cannot find module './new-page-window.tsx' imported from web/app/new-page.test.tsx
Test Files  1 failed (1)
     Tests  no tests
```

### The line of state and the box, from 2.1

```text
$ pnpm exec vitest run app/page/state
Error: Cannot find module './state.tsx' imported from web/app/page/state.test.tsx
Test Files  1 failed (1)
     Tests  no tests

$ pnpm exec vitest run app/page/above
× a value that has no property says too what it was and what it is
Received: "Out of date. Milk, which it rests on, has changed. Still rightNo, something is wrong"
     Tests  1 failed | 13 passed (14)

× the answers are there as long as nobody writes a note
AssertionError: expected undefined to be defined
     Tests  1 failed | 14 passed (15)
```

The picture of a page that waits showed the last one before any test did: the box had no buttons.

## Green

### The window for a new page, from 1.1

```text
$ pnpm exec vitest run app/new-page app/page/new
Test Files  2 passed (2)
     Tests  9 passed (9)
```

### The line of state and the box, from 2.1

```text
$ pnpm exec vitest run app/page/state app/page/above
Test Files  2 passed (2)
     Tests  20 passed (20)
```

## Not run

- The walks need a browser and a large build. They are changed with the words, and run at the join.
