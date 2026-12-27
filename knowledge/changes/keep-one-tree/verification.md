# Verification

The runs are in the order of the tasks. Step 1 was built on `5dbdbbe`, whose `contract` and `core` have the same base as `6c79191`.

## Red

**1.4, the shapes.** `cargo test -p factkeep-contract --test shapes`, with the new test and no shapes:

```text
error[E0432]: unresolved imports `factkeep_contract::Change`, `factkeep_contract::Entry`, `factkeep_contract::Pointer`, `factkeep_contract::Still`
error: could not compile `factkeep-contract` (test "shapes") due to 1 previous error
```

**1.2, the id.** The test and its value were written before the function. The value was worked out a second time in Python, apart from the code:

```text
error[E0599]: no associated function or constant named `begun` found for struct `address::FactId` in the current scope
error: could not compile `factkeep-contract` (lib test) due to 2 previous errors
```

## Broken on purpose

## Green

## Not run
