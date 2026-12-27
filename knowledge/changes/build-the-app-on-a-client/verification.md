# Verification

Only tasks 1.2 and the server of 0.2 so far. Nothing was downloaded.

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

## Not run

- Everything with packages: the menu, the search box, the editor, the build, the sizes. The download waits for the owner.
- The trial ran only in Chrome on a Mac. Safari and Firefox have rules of their own.
- The check read the real lock of this repository, but no lock with `web` in it, because there is none yet.
- The check reads words. It does not notice a forbidden word that is put together from two parts. The rules of the server still stop that in the browser.
