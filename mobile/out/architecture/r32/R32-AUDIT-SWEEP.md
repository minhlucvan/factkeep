# Round 32 — independent audit of R31 + final consistency sweep (2027-01-01)

**Status: PASS (evidence/docs round; no source or mobile-artifact changes — the R28 build stands, with the R30-rebuilt dev server binary noted below). A read-only independent audit of the R31 deliverables found 4 errors, 1 overclaim, 3 omissions and 2 nits — all applied. The most material: R31's contrast count ignored CSS `opacity`, hiding the Tiptap empty-editor placeholder `.tiptap .is-empty::before` (`--soft` at `opacity:.75`) at 3.18:1 light / 4.05:1 dark — now **C-2**. The harness now models same-rule opacity → **20 pairs (18 opaque + 2 opacity), 18 pass AA, 2 below (C-1, C-2)**; 7 opacity-state selectors are listed and unassessed. The runbook, R31 record, `mobile/README`, store README, owner hand-off, roadmap, plan, decision and spec README were corrected. Final sweep: R28 artifacts/web asset unchanged, gates re-run green. Goal active 27/28; owner sign-off pending; 1.0 NOT claimed; `cargo xtask verify` remains environment-blocked here (run on a normal host).**

## A. Independent audit of R31 (`r32/AUDIT-REPORT.md`, mvp-reviewer, read-only)

Verdict: R31 deliverables substantively sound; tool reproduces exactly, ratios/pixel tokens check out, runbook commands/env names/paths/links correct, statuses consistent and honest; 4 errors, 1 overclaim, 3 omissions, 2 nits. **All applied:**

| Finding | Severity | Correction applied |
| --- | --- | --- |
| **E-01** opacity not modelled — Tiptap placeholder `--soft` at `opacity:.75` = 3.18/4.05, credited as passing `--soft on --bg`; other opacity states unmodelled | material | **C-2 added**; harness models same-rule opacity (`fg·a + bg·(1−a)`), now **20 pairs / 18 pass / 2 below**; `--ink @ 0.75` (`.review-answers kbd`) passes 7.00/8.39; **7 opacity-state selectors listed and not assessed** (with estimates); 6 disabled rules WCAG-exempt; 2 hidden `opacity:0`; audit + all summaries updated |
| **E-02** R31 record tool link resolved to `mobile/mobile/harness/…` | error | fixed to `../../../../mobile/harness/web-shell-contrast.mjs` |
| **E-03** three `mobile/README.md` links one `..` too many | error (pre-existing) | fixed to `../docs/…`, `../.agents/…` |
| **E-04** runbook said “`factkeep-__Host` cookies” | error | corrected to TLS `__Host-factkeep` and loopback `factkeep-<port>` |
| **V-01** “the rest of the audit is clean” | overclaim (low) | replaced: 20 pairs, 18 pass, 2 below; computed-from-CSS only — not a rendered-text or human audit |
| **O-01** “home paths 0” unqualified outside the hand-off | omission (low) | “user-home paths 0 (third-party toolchain registry paths remain)” carried into roadmap, plan, mobile README, R31 record, owner hand-off |
| **O-02** `mobile/README.md` intro still described the superseded native-views architecture | omission (low) | intro rewritten for the web-shell direction; old lab notes marked superseded |
| **O-03** R31 “Gates” row had no R31 run/log; script not wired into checks | omission (low) | gates re-run in R32 and saved in `r32/GATES.txt`; R31 record now says re-run at R31 close and R32 sweep |
| **N-01** “placeholder states not measured” contradicted C-1 | nit | wording fixed: placeholder CSS rules measured; disabled/opacity pixels not measured |
| **N-02** store README stale (“R27”, “R26 artifact”) | nit | updated to R28 build / R32 |

The auditor also verified: `contrast.txt`/`contrast.json` byte-identical to a fresh run; 243 colour rules / 1,751 rules / 32 tokens; skips; ratios recomputed; Pillow pixel tokens; runbook env vars/paths/flags vs `build.gradle.kts`, `RELEASE.md`, `args.rs`; 11/11 runbook links; cross-doc link checks (owner 31/31, roadmap 27/27, plan 9/9, decision 9/9, spec 12/12, store 10/10) — only E-02/E-03 were broken; no “1.0 complete” claim.

**Not verified by the auditor:** current Google Play policy details against live rules; `cargo xtask check` (read-only); builds/emulator/devices; legal/Data-safety drafts. Still the owner's work.

## B. Final consistency sweep

- **R28 artifacts unchanged** (hashed 1 Jan 2027): AAB 10,414,905 B `a6332df9…`; R8 APK 17,855,440 B `bd103aec…`; universal-from-AAB 17,864,317 B `52584c1b…`; debug 29,064,278 B `1d6858f0…`; R8 mapping 33,422,543 B `2a03fd22…`; Swift binary 39,669,616 B `ad82df21…`; web asset `main-DOUSsXe-.js` (241,474 B). **Deviation noted:** the R30 workspace-test compile rebuilt `target/debug/factkeep` in place (263,660,424 B, same size, now `c6870cee…`; R28 record `2b490e18…`); builds are not bit-reproducible and this dev binary is not a release artifact. Note added to the owner hand-off (artifacts line, H table).
- **Gates re-run (`r32/GATES.txt`):** `cargo xtask check` **14/14** (15 `ok` lines incl. token sync); design **7/7**; `check-snapshots` **97/97** (97 entries, round-18 note); `spec-gates` **7 specs / 37 states / 238 anchors / 244 checks / 227 evidence files**; design tokens in sync; `cargo xtask app --check` exit 0; contrast report reproduces `contrast.txt` and `contrast.json` exactly (20 pairs); `--check` exits 1 while C-1/C-2 are open.
- **Docs corrected for R32:** owner hand-off (header rounds 19–32 / goal round 27/28; revision; B R31 row revised + R32 row; B/I ranges; H heading + R31/R32 rows + web-build/dev-server note + gates note; C bar E; D item 5; E checklist; F5; G; I evidence; J; all `26/28` → `27/28`); roadmap (row, current status, still-open, R31 log amended, Round 32 log); plan (line 5 progress, R31 numbers, R32 sentence, still-open block; sections 1–9 intact — 142 lines); mobile README (status, intro, links, rows 15/19); decision status; spec README Round 32 note; store README; runbook; R31 record (revised); R32 audit report + this record.
- **Checks:** link walk `r32/LINKS.txt`: **196 links, 0 broken** (current docs + R31/R32/R30 evidence); `xtask check` links/private ok; home-path scan clean on R32/R31 files and current docs; plan line count 142 / headings 6,13,21,51,84,99,110,118,132,138; baseline 97 entries / round-18 note.

## C. State / honest limits

- No source or mobile-artifact changes; **R28 build stands**; no commit/push. Goal **active 27/28** (rev 6); 1.0 **NOT complete** — owner sign-off + real device/store evidence do not exist.
- **Still open:** **C-1** (`#title::placeholder` `--line` 1.25/1.37) and **C-2** (Tiptap empty-editor placeholder `--soft` at `.75` 3.18/4.05) web-CSS fixes; **7 opacity-state selectors** unassessed (`.graph-key .off` ≈1.74/2.05; hover `.change` `--soft`@.7 ≈2.91/3.71; dimmed `.alike`/`.would` rows; `.pk` possibly legacy; `.kind-lock` icon); **sub-48 dp web hit areas**; **TalkBack/VoiceOver** walk; rendered/anti-aliased text contrast; owner sign-off + waivers; **L-06 legal pass**; **L-08 sign-out cache check manual**; **L-04 accepted residual**; **`cargo xtask verify` on a normal host** (R30: only 50 host-sandbox tests fail); CI on GitHub; owner-blocked: upload key/Play account/listing/Data safety, public HTTPS host/cert, iOS/Xcode, Keychain proof, physical devices, push credentials.
- The runbook is a draft for the owner and was not executed; Play policy details were not re-verified against live rules.

## D. Next

R33 (goal round 28/28): final consistency pass over the hand-off/records/runbook and re-run the checks; keep the goal **active**; the goal cannot be completed without the owner's real device/store evidence and sign-off. 1.0 NOT complete.
