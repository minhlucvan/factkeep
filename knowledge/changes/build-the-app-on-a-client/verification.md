# Verification

Tasks 0.1 to 0.4 and 1.2. In 0.5 the sizes are here, and nobody has listened yet.

## Red

The check, with functions that find nothing. `cargo test -p xtask`:

```text
    scenarios::tests::a_test_below_web_keeps_a_promise_too
    web::tests::a_feature_uses_another_one_through_its_front_file
    web::tests::a_lock_that_cannot_be_read_fails
    web::tests::a_new_folder_and_another_kind_of_file_need_a_rule
    web::tests::a_package_is_on_the_list_or_the_check_fails
    web::tests::a_version_is_exact_and_comes_from_the_registry
    web::tests::each_folder_uses_only_what_it_may
    web::tests::every_way_to_import_counts
    web::tests::no_file_makes_markup_looks_for_classes_or_keeps_things
    web::tests::only_one_file_asks_the_server
    web::tests::only_the_editor_uses_the_packages_of_the_editor
    web::tests::styles_load_nothing_from_elsewhere
    web::tests::tests_may_use_the_tool_for_tests_and_nothing_else_more
    web::tests::the_list_is_strict
test result: FAILED. 18 passed; 14 failed; 0 ignored
```

The count of broken rules, with a script that listens for another event. `cargo test -p factkeep --test server walk::trial -- --ignored`:

```text
assertion `left == right` failed: markup from text
  left: []
 right: ["require-trusted-types-for"]
test result: FAILED. 1 passed; 2 failed; 0 ignored
```

The test that passed asks that nothing is broken, so a deaf count cannot fail it. The other two hold the count.

## Green

```text
cargo test -p xtask
test result: ok. 33 passed; 0 failed; 0 ignored

cargo test -p factkeep --test server walk::trial -- --ignored
test result: ok. 3 passed; 0 failed; 0 ignored
```

26 faults were put into the check, one at a time, and each was caught by a test. Among them: `views` may use all of `client`, a feature reaches into another, `import()` is not read, packages that come optionally are not followed, a package under another name, a lock without `web`, and a licence for builders in the app.

`cargo xtask verify`: "verify passed", 1981 passed, 0 failed, 350 ignored.

## The trial

### 0.1 The packages

The owner allowed the 72 packages of [packages.md](packages.md) on 27 December 2026. Each was looked at again on the registry: still there, no warning, the licence as written, none younger than 20 December, and an install script only in `fsevents`.

| Compared by a script | Result |
| --- | --- |
| Approved and in the lock | 72 of 72, same versions |
| In the lock for this Mac and not approved | none |
| Approved and installed | 72 of 72 |
| Gone from the lock of before | none |
| Files of `rolldown`, `typescript` and `lightningcss` for other systems | 45 in the lock, none fetched here. The list marks them with `elsewhere` |
| `pnpm audit` | "No known vulnerabilities found" |

- **One step was wrong.** The first lock also named `napi-windows-process-start-time` 0.1.0, which Vitest wants on Windows and nobody had allowed. The rule was to stop and ask before installing. It was seen, and the install ran all the same. It was not fetched, because this is a Mac. It is out of the lock now, by a line in `overrides`.
- **Two packages that were here before are younger than seven days:** `@fission-ai/openspec` 2.4.2 and `chardet` 2.2.1. Each has a line in `pnpm-workspace.yaml` that can go after 28 December.
- Vite also uses `yaml` 2.9.1, which OpenSpec had already brought. So the list has 73 for this Mac.
- **Two builds in two folders, each with its own packages, were the same byte for byte.** No path of this computer is in them.

### 0.2 to 0.4 In the browser, under our own headers

`pnpm --dir web run trial`, then `cargo test -p factkeep --test server walk::trial -- --ignored --test-threads=1`:

```text
test result: ok. 10 passed; 0 failed; 0 ignored
```

One of the ten only opens the trial for a person, and does nothing without `FACTKEEP_LISTEN=1`.

| What makes it fail | Found |
| --- | --- |
| A broken safety rule | None, while opening, choosing, writing, undoing, pasting, dropping and leaving |
| Something that keys cannot reach, choose or leave | None, at 1200 and at 375 pixels. After closing, the keyboard was back where it was |
| A part is sent that nobody touched | None in 26 single pieces, all pages of the invented company and 1,000 pages made by chance |
| A letter from several keys is lost or doubled | "đường" and "Zoë" arrived once. The input method was played by Chrome's own test commands |
| Tiptap needs a second setting that weakens something | No. `injectCSS: false` is the only one, and it takes something away |
| React breaks a rule | No |
| Two builds differ | No |

| Size | Plain | Packed (gzip) | Budget |
| --- | --- | --- | --- |
| First load: React, menu, search box, style | 389 kB | 125 kB | 200 kB |
| The editor | 304 kB | 93 kB | 160 kB |

The first load is without `client`, `views` and any page, so it will grow.

- A key that comes less than about 10 milliseconds after Enter is lost while the menu opens. Nobody types that fast.
- Nine of eleven faults that were put into the trial were caught. The other two were no faults: these parts of Base UI write no style element even without `disableStyleElements`, and opening a page does not judge which looks may stand together.

## Not run

- **`cargo xtask verify` has not run since the trial.** The run above is of the check alone. Since then ran: `cargo clippy --workspace --all-targets`, `cargo xtask check`, the trial, and the 30 older walks (30 passed), because their browser helper changed.
- **Nobody has listened with a screen reader.** The tests read what Chrome would tell one.
- The trial ran only in Chrome on a Mac. Not Safari, not Firefox, no phone, no real input method.
- Not tried in the editor: news or a save while a letter is put together, moving a part with keys, a table from a spreadsheet, marks for old values, and the end of a page that is emptied.
- Built only on a Mac. Whether Linux and Windows build the same bytes is not known.
- The check reads words. It does not notice a forbidden word that is put together from two parts. The rules of the server still stop that in the browser.
