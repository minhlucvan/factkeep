# Round 29 — owner hand-off refresh + verification sweep + independent audit (1 Jan 2027)

**Status: PASS (documentation/hand-off round; no source changes — the R28 build stands). The [owner sign-off package](../../../../docs/research/mobile/owner-signoff-package.md) now leads with the current Hand-off A–J (direction; delivered R19–R28; status against the plan's completion bars — A scope/owner and H docs/sign-off **NOT MET**, B–G **PARTIAL** with exact gaps; what the owner must provide/decide; owner sign-off checklist; accepted residuals/waivers; what remains; verification; evidence index; not claimed), with the round-16 native sections preserved below as historical. The R29 verification sweep is green on the R28 tree (Rust 52/113/18; Android JVM 197/197; instrumented 12/12 measured R28; Swift smokes; web built check; gates 14/14; hashes match R28). An independent audit by mvp-reviewer found **accurate with corrections — 1 error, 4 omissions, 7 nits, 0 material overclaims**; every correction is applied. Goal active 24/28; owner sign-off pending; 1.0 NOT claimed; `cargo xtask verify` not completed.**

## A. Owner hand-off (lead; `docs/research/mobile/owner-signoff-package.md`)

The leading sections were replaced with a full current hand-off (the old update block was folded into it):

- **Hand-off A — Direction / what the product is now:** the current web app in a native shell (Android WebView + macOS Swift `--web`; iOS not built); native layer supplies sign-in, Keystore key, shell menu, deep links, share target, session re-auth; **no JS bridge/native island**; native screens/design system/Rust UI retained as fallback.
- **Hand-off B — Delivered and verified R19–R28:** a table by round with record links; current artifacts (R28, debug-key dry run): AAB **10,414,905 B** `a6332df9…`, R8 **17,855,440 B** `bd103aec…`, universal-from-AAB **17,864,317 B** `52584c1b…`, debug 29,064,278 B `1d6858f0…`, R8 mapping archived, user-home paths 0, Swift binary 39,669,616 B `ad82df21…`, web 153 files / 903 tests, server binary 263,660,424 B `2b490e18…`.
- **Hand-off C — Status against the plan's completion bars (§3 A–H):** **A scope & owner NOT MET; H documentation & sign-off NOT MET; B builds & stores, C transport & security, D functional & device evidence, E accessibility, F performance & reliability, G release engineering & operations all PARTIAL**, each with the exact gaps (owner key/Play upload/closed testing; public HTTPS host/cert; Keychain; third-party audit; physical devices; iOS; push not built; sub-48 dp web hit areas/TalkBack/contrast; emulator-only perf; CI on GitHub; etc.).
- **Hand-off D — What the owner must provide or decide:** Apple/iOS + 4.2; Google Play key/App Signing/listing/Data safety/content rating/closed testing; public HTTPS host + demo server/reviewer key + push credentials; physical devices; product decisions (push/offline/upload scope, a11y, remaining R25 findings, store drafts, design acceptance/waivers/sign-off); secrets; legal pass; CI; **operations** (release owner + native reviewer, crash-reporting decision, support contact, rollback/staged rollout, compatibility matrix, R8 mapping upload).
- **Hand-off E — Owner sign-off checklist** (10 lines incl. local-only sign-out/data-deletion expectation and operations).
- **Hand-off F — Accepted residuals / suggested waivers** (8 items: web-shell architecture; no push/file upload/offline; iOS; physical devices; a11y gaps; security residuals incl. L-04/L-08/local-only/no pinning/build reproducibility; legal; environment/verify/CI).
- **Hand-off G — What remains before the goal can be called complete** (owner vs buildable), **H — Verification for this hand-off**, **I — Evidence index (R19–R29 records, evidence dirs, docs, artifacts)**, **J — Not claimed / how to read the rest**, then a divider: *Historical section — round-16 native-app package (kept for the record; superseded)* with the old §§1–11 intact.

## B. Independent audit (mvp-reviewer, task-84, read-only) and corrections applied

`mobile/out/architecture/r29/OWNER-HANDOFF-REVIEW.md` — **verdict: accurate with corrections**; every spot-checked number/hash/count held (artifacts, evidence counts 70/15/68/56/17/86/15/61/58/37, Rust 52/113/18, JVM 197/197, instrumented 12/12 labelled R28, web 153/903, spec 7/37/238/244 (227 unique), gates, 25 links); Hand-off C statuses honest; R25 §9 statuses correctly reflected; **1 error, 4 omissions, 7 nits, 0 material overclaims**. All corrections were applied to the package (revision line added):

| Audit ID | Fix applied |
| --- | --- |
| **E-01** stale goal round | header → “Rounds 19–29 (goal round 24/28)”; G/J → 24/28 |
| **O-01** local-only sign-out omitted | C/F/E/D now state sign-out forgets the device key and clears local data only — the device key and 7-day server session stay valid until ended in the web app's Devices & keys; new “Data deletion expectation” checklist line |
| **O-02** checklist gaps | D item 9 + E line for operations: release owner + native reviewer, crash-reporting decision/waiver, support contact, rollback/staged rollout, server compatibility matrix, R8 mapping upload |
| **O-03** Swift cookie caveat | C/B now note Swift `--web` accepts `__Host-factkeep` but `HTTPCookie` cannot carry `SameSite=Strict` (server Origin check mitigates; `--web` over HTTPS on macOS/iOS unverified) |
| **O-04** “home paths 0” scope | B/H now say **user-home paths 0; third-party toolchain registry paths remain** (not a user home) |
| **N-01** fragment wording | F6: fragment never appears in a URL/request line; briefly in WebView URL/history in memory before the entry is replaced; words sent only as page content in the capture POST |
| **N-02** cache residue | C/F6: calls `clearCache(true)`/`clearHistory()`/`clearFormData()`; measured HTTP cache 1992→112 KB; 112 KB cache/code-cache index remains; L-08 manual check |
| **N-03** walk range | B: release-from-AAB walks R24–R27; R28 built the AAB/R8 and walked About/notices in fixture mode |
| **N-04** offline/409 wording | D: not covered on the web shell; some evidence for the retained native screens |
| **N-05** “sweep green” wording | H: R29 sweep (tests/gates) green; `cargo xtask verify` not completed |
| **N-06** perf attribution | F: numbers measured on the R25 release artifact (`7fe7fda4…`), emulator + SwiftShader; not re-measured on R26–R28 builds |
| **N-07** documented code/JVM-only limits | F: identical-signature new intent through recreation treated as handled (warm same-text re-share works); pure no-saved-key fallback not separately walked |

## C. R29 verification sweep (`mobile/out/architecture/r29/OWNER-HANDOFF-VERIFICATION.md`; R28 tree, no source changes)

| Check | Result |
| --- | --- |
| `cargo test --locked` mobile/core | **52** (47 unit + 5 headless_golden) pass |
| `cargo test --locked` mobile/live | **113** pass |
| `cargo test --locked` mobile/uniffi | **18** pass |
| Android JVM (`:app:testDebugUnitTest`) | **197/197** in 33 classes; BUILD SUCCESSFUL |
| Android instrumented (`connectedDebugAndroidTest`) | **12/12** (4 `FactkeepUiTest` + 8 `ShellRulesInstrumentedTest`) — measured R28, same tree, not re-run |
| Swift host | fixture `--smoke` ok; `web-cookie-smoke` ok (`__Host-factkeep`/`factkeep-4940`); binary `ad82df21…` |
| Web built check | `cargo xtask app --check` exit 0 (asset `main-DOUSsXe-.js`; server binary `2b490e18…`; 153 files / 903 tests at R27 build) |
| Gates | tokens sync; design **7/7**; snapshot **97/97** (baseline untouched, 97 entries); spec **7/37/238/244** (227 unique); smoke **20/0/4/1**; lab 12/12; `cargo xtask check` **14/14** |
| Artifacts | hashes match R28 (AAB `a6332df9…`, R8 `bd103aec…`, universal `52584c1b…`, debug `1d6858f0…`, mapping `2a03fd22…`) |

## Honest limits / still open

- No source change this round; R28 artifacts stand (debug-key dry-run signed; R29 HTTPS walk not applicable; R27/R26 HTTPS walks stand; R28 fixture notices walk).
- **`cargo xtask verify` remains NOT COMPLETED** (earlier attempts hit rustc-LLVM IO failure / disk); CI workflow not run on GitHub; instrumented 12/12 is R28 evidence on the same tree; perf numbers are R25-artifact emulator numbers.
- **Owner-blocked:** sign-off + waivers; Apple/Xcode/iOS; Play upload key + App Signing + account + closed testing + listing/Data safety; public HTTPS host/cert + demo server/reviewer key; physical devices; push credentials + server work; legal pass; final version/listing/screenshots; release owner/native reviewer; crash-reporting decision; support contact; rollback plan; compatibility matrix; R8 mapping upload.
- **Buildable remaining:** push; file upload/download; Tiptap conflict banner; sub-48 dp web hit areas; rendered-contrast audit; TalkBack walk; CI on GitHub; production user-build DevTools check; L-08 sign-out automation; L-06 legal pass; iOS when Xcode exists.
- **Accepted residuals (owner to confirm):** L-04 (hashed fingerprints; fragment in memory only), L-08 manual sign-out cache check, no pinning, builds not bit-reproducible, userdebug DevTools, web-shell architecture (owner direction), emulator-only evidence.

## Next

R30–R33 (goal rounds 25–28): keep the goal active; re-verify links/gates and refresh numbers/evidence if anything changes; optionally small buildable leftovers only if they do not disturb the frozen R28 build; **the goal cannot be completed without the owner's device/store evidence and sign-off** — it must not be marked complete on this evidence. 1.0 NOT complete.
