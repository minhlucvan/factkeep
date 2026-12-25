# Tasks

The owner approved building without a further stop.

## 1. Server and seal

- [x] 1.1 Create the crate with its import rule and `start`; `cargo xtask check`
- [x] 1.2 Write a test over real HTTP for each scenario and see them fail; `cargo test -p factkeep-review`
- [x] 1.3 Implement who may ask, the seal and the files; the same command passes for those scenarios

## 2. Reading and deciding

- [x] 2.1 Implement home, an artifact, its places and its changes; the same command
- [x] 2.2 Implement comment, settle and decide; the same command passes

## 3. The page

- [x] 3.1 Build the page and look at it in a browser, light and dark, laptop and phone, and by keyboard; screenshots in `docs/review-app`
- [x] 3.2 Fix what is weak and look again

## 4. Proof

- [x] 4.1 Run journey 3 in a browser over the memory store, with a separate actor that reads only the store
- [x] 4.2 Open hostile and very large artifacts in the browser
- [x] 4.3 Have someone who did not write it look for ways in, and fix what they find
- [x] 4.4 Break the rules on purpose and list what caught them in `verification.md`
- [x] 4.5 Run everything; `cargo xtask verify`

## 5. Over the real stores

- [x] 5.1 Show what cannot be read, what was removed, and the store's days; `cargo test -p factkeep-review`
- [x] 5.2 Run journey 3 over a vault and an SQLite file, and break a note by hand
- [x] 5.3 Show who wrote each version as a claim, and write the person's name; `cargo test -p factkeep-review`

## 6. The command

- [x] 6.1 Start the app with `factkeep review`, at a terminal only; `cargo test -p factkeep --test review`
- [x] 6.2 Write `docs/review.md` and the options in `docs/commands.md`; `cargo test -p factkeep --test documents`

## 7. Second review

- [x] 7.1 Turn each finding into a test that fails; `cargo test -p factkeep-review --test second_look`
- [x] 7.2 Fix them, break the fixes on purpose, and look in the browser

## 7. Folders

- [x] 7.1 Write the three scenarios about folders as tests; see them fail with `cargo test -p factkeep-review --test folder`
- [x] 7.2 List, open and compare the files of a folder; the same command passes
- [x] 7.3 Open an agent's folder in the browser, at laptop and phone width
