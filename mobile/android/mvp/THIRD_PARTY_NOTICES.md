# Third-party notices — Factkeep mobile

**Status: draft for the owner / legal pass (R27).** **Bundled in the app (R28):** the Android build ships a plain-text version at `app/src/main/assets/third_party_notices.txt`, opened from Settings → About → Third-party notices. This file lists the third-party software that ships in the Android app (and is shared by the Swift host through the same Rust static library), with the licences read from the dependency manifests at R27. It is not legal advice; the owner should have counsel confirm the notices and the LGPL/MPL choices before a store release. The owner-blocked store items (upload key, Play account, privacy policy URL) remain.

## What ships where

- **Android app (`dev.factkeep.mobile.mvp`, AAB/APK):** Kotlin/Compose app code + `libfactkeep_mobile_uniffi.so` (Rust static library built from `mobile/uniffi` → `mobile/core`, `mobile/live`, `factkeep-contract`, `factkeep-core`, `factkeep-store-remote`) + JNA (`jnidispatch.so`).
- **Swift host (`factkeep-mvp`, macOS, iOS not built):** hand-written SwiftUI/AppKit + the same Rust staticlib (`libfactkeep_mobile_uniffi.a`) and generated UniFFI Swift bindings; no third-party Swift packages; links only Apple system frameworks.
- **Web app:** served by the Factkeep server, **not embedded in the mobile app**; its own dependency notices belong to the server distribution.
- Android's Gradle packaging excludes `META-INF/AL2.0` and `META-INF/LGPL2.1` from the APK (`packaging.resources.excludes`). This file records that attribution; it is recommended to also bundle it in the APK assets and link it from the app's About screen in a later build (see the R25 security review, L-06).

## Android / Kotlin dependencies

| Dependency | Version | Licence | Notes |
| --- | --- | --- | --- |
| Kotlin standard library (Gradle plugin `2.3.10`) | 2.3.10 | Apache-2.0 | shipped |
| AndroidX Core KTX | 1.16.0 | Apache-2.0 | shipped |
| AndroidX Activity Compose | 1.10.1 | Apache-2.0 | shipped |
| AndroidX Lifecycle (runtime-compose, viewmodel-compose, viewmodel-ktx) | 2.9.1 | Apache-2.0 | shipped |
| AndroidX Compose BOM (ui, ui-graphics, foundation, material3, ui-tooling-preview) | 2025.12.01 | Apache-2.0 | shipped |
| JNA (`net.java.dev.jna:jna`, `@aar` + test) | 5.17.0 | **LGPL-2.1-or-later OR Apache-2.0** (dual) | ships `libjnidispatch.so`; Factkeep uses JNA under **Apache-2.0** — confirm with counsel |
| AndroidX Compose ui-tooling / ui-test-junit4 / ui-test-manifest | BOM 2025.12.01 | Apache-2.0 | debug / test only, not in release |
| JUnit | 4.13.2 | EPL-1.0 | test only |
| org.json | (test dependency) | JSON licence | test only |
| AndroidX test ext:junit 1.2.1, test:runner 1.6.2 | 1.2.1 / 1.6.2 | Apache-2.0 | test only |
| Android Gradle Plugin 8.13.2, Kotlin Gradle plugin 2.3.10 | — | Apache-2.0 | build tooling, not shipped |

## Rust dependencies (shipped in the native library)

91 crates in the Android-target normal dependency graph (91 incl. the 6 `factkeep-*` workspace crates, which are `MIT OR Apache-2.0` like this repository). Grouped by the licence string as written in each crate's `Cargo.toml`:

| Licence as declared | Crates |
| --- | --- |
| MIT OR Apache-2.0 | 54 + 6 workspace |
| MIT | 7 |
| MPL-2.0 (UniFFI 0.32.2: `uniffi`, `uniffi_core`, `uniffi_internal_macros`, `uniffi_macros`, `uniffi_meta`, `uniffi_pipeline`) | 6 |
| Apache-2.0 OR MIT | 5 |
| Unlicense OR MIT | 3 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2 |
| ISC | 2 |
| ISC AND (Apache-2.0 OR ISC) (aws-lc-rs) | 1 |
| ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) (aws-lc-sys) | 1 |
| Apache-2.0 OR ISC OR MIT (rustls) | 1 |
| Apache-2.0 (similar) | 1 |
| BSD-3-Clause (subtle) | 1 |
| (MIT OR Apache-2.0) AND Unicode-3.0 (unicode-ident) | 1 |

**Copyleft notes:** the UniFFI crates are **MPL-2.0** (file-level copyleft; used unmodified, source available upstream); JNA is dual LGPL-2.1-or-later / Apache-2.0 (see above). `aws-lc-sys` bundles OpenSSL-derived code under the licences listed. No GPL/AGPL code was identified in the shipped graph. The exact per-crate list follows in Appendix A; license texts are available from crates.io/Maven and must be included/attributed per the owner's legal review.

## Notices and attributions to keep

- Keep the Apache-2.0 `NOTICE`/licence text for AndroidX/Kotlin/Compose (the packaging excludes `META-INF/AL2.0`; a bundled notices file restores the attribution).
- Keep the JNA licence/notice (LGPL-2.1-or-later / Apache-2.0) with any redistributed `libjnidispatch.so`.
- Keep the UniFFI MPL-2.0 source offer (upstream repository / crates) if distributing binaries.
- The AAB/APK contain the Rust static library; its Rust sources are this repository's `mobile/` crates plus the crates in Appendix A.

## Follow-up (owner / next round)

1. Legal pass: confirm the JNA LGPL-vs-Apache election, the MPL-2.0 source-offer wording, and whether the Play listing needs a licence/notice link.
2. Bundle this file (or a generated plain-text version) into the APK assets and show it from the About screen; the next Android build can include `app/src/main/assets/third_party_notices.txt`.
3. A full SBOM (e.g. CycloneDX) and a resolved-artifact licence scan remain to do (the R25 review only spot-checked).

## Appendix A — Rust crates in the shipped Android native library (aarch64-linux-android normal dependencies)

Generated from `cargo tree --target aarch64-linux-android -e normal` on `mobile/uniffi/Cargo.toml` at R27 (91 crates incl. the 6 `factkeep-*` workspace crates; licences read from each crate's `Cargo.toml`).

| Crate | Version | Licence |
| --- | --- | --- |
| `android_system_properties` | 0.1.7 | MIT OR Apache-2.0 |
| `anyhow` | 1.0.105 | MIT OR Apache-2.0 |
| `aws-lc-rs` | 1.20.0 | ISC AND (Apache-2.0 OR ISC) |
| `aws-lc-sys` | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) |
| `base64` | 0.23.1 | MIT OR Apache-2.0 |
| `bitflags` | 2.13.3 | MIT OR Apache-2.0 |
| `bytes` | 1.12.2 | MIT |
| `camino` | 1.2.6 | MIT OR Apache-2.0 |
| `cargo-platform` | 0.3.5 | MIT OR Apache-2.0 |
| `cargo_metadata` | 0.23.1 | MIT |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 |
| `dyn-clone` | 1.0.20 | MIT OR Apache-2.0 |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT |
| `errno` | 0.3.15 | MIT OR Apache-2.0 |
| `factkeep-contract` | 0.2.0 | MIT OR Apache-2.0 (this repository) |
| `factkeep-core` | 0.2.0 | MIT OR Apache-2.0 (this repository) |
| `factkeep-mobile-core` | 0.0.0 | MIT OR Apache-2.0 (this repository) |
| `factkeep-mobile-live` | 0.0.0 | MIT OR Apache-2.0 (this repository) |
| `factkeep-mobile-uniffi` | 0.0.0 | MIT OR Apache-2.0 (this repository) |
| `factkeep-store-remote` | 0.2.0 | MIT OR Apache-2.0 (this repository) |
| `fastrand` | 2.5.0 | Apache-2.0 OR MIT |
| `fs-err` | 3.3.3 | MIT OR Apache-2.0 |
| `getrandom` | 0.4.4 | MIT OR Apache-2.0 |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 |
| `heck` | 0.5.0 | MIT OR Apache-2.0 |
| `http` | 1.6.0 | MIT OR Apache-2.0 |
| `httparse` | 1.10.1 | MIT OR Apache-2.0 |
| `indexmap` | 2.15.0 | Apache-2.0 OR MIT |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 |
| `jiff` | 0.2.46 | Unlicense OR MIT |
| `jiff-core` | 0.1.8 | Unlicense OR MIT |
| `jni` | 0.22.5 | MIT OR Apache-2.0 |
| `jni-macros` | 0.22.5 | MIT OR Apache-2.0 |
| `jni-sys` | 0.4.1 | MIT OR Apache-2.0 |
| `jni-sys-macros` | 0.4.1 | MIT OR Apache-2.0 |
| `libc` | 0.2.192 | MIT OR Apache-2.0 |
| `linux-raw-sys` | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `log` | 0.4.35 | MIT OR Apache-2.0 |
| `memchr` | 2.8.4 | Unlicense OR MIT |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 |
| `percent-encoding` | 2.3.2 | MIT OR Apache-2.0 |
| `proc-macro2` | 1.0.113 | MIT OR Apache-2.0 |
| `pulldown-cmark` | 0.13.6 | MIT |
| `quote` | 1.0.47 | MIT OR Apache-2.0 |
| `ref-cast` | 1.0.27 | MIT OR Apache-2.0 |
| `ref-cast-impl` | 1.0.27 | MIT OR Apache-2.0 |
| `rustix` | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `rustls` | 0.23.49 | Apache-2.0 OR ISC OR MIT |
| `rustls-pki-types` | 1.16.0 | MIT OR Apache-2.0 |
| `rustls-platform-verifier` | 0.7.1 | MIT OR Apache-2.0 |
| `rustls-platform-verifier-android` | 0.2.0 | MIT OR Apache-2.0 |
| `rustls-webpki` | 0.103.17 | ISC |
| `schemars` | 1.2.3 | MIT |
| `schemars_derive` | 1.2.3 | MIT |
| `semver` | 1.0.28 | MIT OR Apache-2.0 |
| `serde` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_core` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_derive` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_derive_internals` | 0.30.0 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 |
| `serde_spanned` | 1.1.3 | MIT OR Apache-2.0 |
| `simd_cesu8` | 1.2.1 | Apache-2.0 OR MIT |
| `simdutf8` | 0.1.5 | MIT OR Apache-2.0 |
| `similar` | 3.3.0 | Apache-2.0 |
| `siphasher` | 1.0.6 | MIT OR Apache-2.0 |
| `static_assertions` | 1.1.0 | MIT OR Apache-2.0 |
| `subtle` | 2.6.1 | BSD-3-Clause |
| `syn` | 2.0.119 | MIT OR Apache-2.0 |
| `syn` | 3.0.14 | MIT OR Apache-2.0 |
| `tempfile` | 3.27.0 | MIT OR Apache-2.0 |
| `thiserror` | 2.0.27 | MIT OR Apache-2.0 |
| `thiserror-impl` | 2.0.27 | MIT OR Apache-2.0 |
| `toml` | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_datetime` | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_parser` | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_writer` | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| `unicase` | 2.10.0 | MIT OR Apache-2.0 |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `uniffi` | 0.32.2 | MPL-2.0 |
| `uniffi_core` | 0.32.2 | MPL-2.0 |
| `uniffi_internal_macros` | 0.32.2 | MPL-2.0 |
| `uniffi_macros` | 0.32.2 | MPL-2.0 |
| `uniffi_meta` | 0.32.2 | MPL-2.0 |
| `uniffi_pipeline` | 0.32.2 | MPL-2.0 |
| `untrusted` | 0.9.0 | ISC |
| `ureq` | 3.6.1 | MIT OR Apache-2.0 |
| `ureq-proto` | 0.7.3 | MIT OR Apache-2.0 |
| `utf8-zero` | 0.8.1 | MIT OR Apache-2.0 |
| `winnow` | 1.0.5 | MIT |
| `zeroize` | 1.9.2 | Apache-2.0 OR MIT |
| `zmij` | 1.0.23 | MIT |

The three ABIs (arm64-v8a, armeabi-v7a, x86_64) link the same crate set, compiled from the same `Cargo.lock`.
