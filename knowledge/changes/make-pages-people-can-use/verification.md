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

## Green

### The window for a new page, from 1.1

```text
$ pnpm exec vitest run app/new-page app/page/new
Test Files  2 passed (2)
     Tests  9 passed (9)
```

## Not run

- The walks need a browser and a large build. They are changed with the words, and run at the join.
