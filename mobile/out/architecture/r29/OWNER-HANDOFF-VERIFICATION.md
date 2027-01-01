# R29 — owner hand-off verification sweep (1 Jan 2027)

Run by the lead on the R28 tree (no source changes in R29; docs only). Raw output:

```
=== R29 verification sweep (date 2027-01-01 00:47:02)
--- rust core
test effects::tests::a_failing_port_returns_the_error ... ok
test presenters::settings::tests::error_banner_and_busy_disable_live_rows ... ok
test presenters::today::tests::error_and_busy_states_disable_tools_and_rows ... ok
--- rust live
test result: ok. 113 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.32s
--- rust uniffi
test tests::an_invalid_fixture_is_a_typed_error ... ok
--- web built check
APPCHECK_EXIT:0
--- swift smoke + cookie smoke
{"checks":[{"name":"initState","ok":true},{"name":"selectedDay","ok":true},{"nam
{"ok":true,"loopback":"factkeep-4940","tls":"__Host-factkeep","mixed":"__Host-factkeep","none":true}
--- swift binary
ad82df21f8ee6b60193ad5ded85017bd88a844f06b9e1b83cf0d88113e7fa319
--- server binary + assets
2b490e18d5580324fc26e2c817ca5f058c9161abb3612063e644c9144e105174
4:pub const SCRIPT: &str = "main-DOUSsXe-.js";
--- android evidence hashes
a6332df917b5aa8bec44c9d9ec4d016b68c1516403dc31bbb37e8674df305bc8  mobile/out/and
bd103aec1f24aae4b193a41647e68216a0a7e1436876d8e26514d4f7b643b9be  mobile/out/and
52584c1be9ef59f54c513b5a820c191d163f55210002d3ad1faaeced249293da  mobile/out/and
1d6858f06977886cf4a44aced31f6880eea3a603d2b9c07e5fc1457b3b60704b  mobile/out/and
2a03fd22eee33947878f1e179710e6fd4aa2a3fdf0a9799b197f01c52fa5853a  mobile/out/and
--- rust core (test result lines)
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
--- rust uniffi (test result lines)
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.05s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
--- android JVM
GRADLE_EXIT:0
BUILD SUCCESSFUL in 21s
JVM XMLs 33 tests 197 fail 0 errors 0
--- gates
design-tokens: in sync (2 files)
design-system: PASS (7/7 checks; 24 building blocks; 94 gallery PNGs; 32 type roles)
SNAPSHOT GATE: PASS (97 entries within tolerance 8; baseline mobile/reference/native-baselines.json)
SPEC GATES: PASS (7 specs, 37 states, 238 anchors, 227 evidence files)
[mvp] MVP gates: PASS
[live-lab] PASS — live server transport slice (host-only; not iOS/Android)
XTASK_EXIT:0
14
--- end
```

Notes:
- Android instrumented tests: **12/12** measured in R28 on the same tree (4 FactkeepUiTest + 8 ShellRulesInstrumentedTest); not re-run here (emulator stopped).
- Android JVM: 197/197 in 33 classes (the XMLs in mobile/out/android/test-results/ + one newer run overwrote the same files).
- Rust: core 47 unit + 5 headless_golden = 52; live 113; uniffi 18.
- Swift: fixture smoke ok; web-cookie-smoke ok; binary sha ad82df21… (built R26; unchanged this round).
- Web built check: cargo xtask app --check exit 0 (last built R27: 153 files / 903 tests; asset main-DOUSsXe-.js; server binary 2b490e18…).
- Android artifacts: hashes match the R28 record (AAB a6332df9…, R8 bd103aec…, universal 52584c1b…, debug 1d6858f0…, R8 mapping 2a03fd22…).
- cargo xtask verify remains NOT COMPLETED (host limits: earlier runs failed with rustc-LLVM IO failure / disk); recorded, not claimed.
