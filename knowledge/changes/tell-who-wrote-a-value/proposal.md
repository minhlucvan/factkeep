# Each value says who wrote it, when and from what

## Why

A page has a yes, versions and sources as a whole. Whoever looks at one number cannot see who wrote it and from what, or what stood there before. The owner wants this as the difference to other tools, and approved the design on 29 December 2026.

## What Changes

- **Each line of the properties says who wrote the value and when,** read out of the versions of the page. Nothing new is stored for it.
- **`GET /v1/page/value`** tells the story of one value: from what it comes, what stood there before, what uses it, and what waits for a yes.
- **`page.set` takes `from`,** a few words such as "the count of 3 February". They are kept with that version.
- **`value.take`** says yes or no to one waiting value where it stands.

## Capabilities

### New Capabilities

- `value-stories`: who wrote a value, from what, what stood there, and taking a waiting one

### Modified Capabilities

None.

## Impact

- **Owner of the change:** `crates/core` reads the versions, `crates/server` has the addresses.
- Only the opened page is read with its versions, as today. Lists and tables do not tell who wrote a value.

## Not in this change

- Who changed a value, in tables of thousands of pages. `describe-properties` 15.4 asks for a plan with its cost.
