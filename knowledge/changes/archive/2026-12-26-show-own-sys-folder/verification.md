# Verification

## Red

After the merge of both changes, `cargo xtask verify`:

```text
a_vault_with_a_folder_sys_can_be_used --- FAILED
  left: []
 right: ["sys/notes/a"]
```

## Green

The same test passes, unchanged, and so does `what_factkeep_keeps_for_itself_stays_out_of_the_way`. With the old rule put back, the first fails. With nothing left out, the second fails.

`cargo xtask verify`: passed, as part of `cargo xtask archive`.

## Not run

- Files made from facts without a scope still leave out everything below `sys/`, also a folder of someone's own. That rule and its test belong to another change and were not touched.
