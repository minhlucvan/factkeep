# Store & release drafts — Factkeep mobile (R28 build; R32)

**Status: DRAFTS for the owner / legal pass; not filed anywhere.** These documents collect what the owner needs to fill the Play Console / App Store Connect forms from the evidence already recorded. Nothing here is a submission, and the numeric facts come from the R28 release artifact unless stated (each draft says which round its facts are from).

| File | Use |
| --- | --- |
| [PRIVACY-POLICY-DRAFT.md](PRIVACY-POLICY-DRAFT.md) | Draft privacy policy to host at the owner's public URL (the URL is still a Play/App Store requirement). Fill the bracketed placeholders: legal entity, contact, host, jurisdiction. |
| [PLAY-DATA-SAFETY-DRAFT.md](PLAY-DATA-SAFETY-DRAFT.md) | Suggested answers for Google Play's Data safety form, mapped to what the app actually does (no analytics/ads/crash SDK; the data goes to the customer's own server). The self-hosted-server question needs the owner/legal reading — see the notes. |
| [STORE-LISTING-DRAFT.md](STORE-LISTING-DRAFT.md) | App name, short/full description, category, content-rating notes, screenshot list, review-access plan (reviewers need a live HTTPS server + demo key). |
| [RELEASE-NOTES-0.2.0-web.md](RELEASE-NOTES-0.2.0-web.md) | Release notes for the current build (`versionCode 2` / `0.2.0-web`), what is verified, and the known limits. The owner sets the final 1.0.0 version. |
| [OWNER-RELEASE-RUNBOOK.md](OWNER-RELEASE-RUNBOOK.md) | **Ordered runbook** from the R28 build to a signed 1.0.0 submission: verify on a normal host → owner upload key/signing → Play submission → HTTPS host/push → iOS → physical-device walks → known items → sign-off. |

**Owner-blocked inputs that these drafts cannot supply:** public HTTPS staging/production host + certificate + privacy-policy URL; Android upload key / Play Console account / Play App Signing / closed testing; Apple Developer + Xcode + iOS build + TestFlight; demo workspace + reviewer key for store review; final version, listing copy, screenshots from a store-signed build on physical devices, and the legal pass.

**Related evidence:** [R26 record](../out/architecture/r26/R26-HARDENING-SWIFT.md) · [R25 security review](../out/architecture/r25/SECURITY-REVIEW.md) · [RELEASE.md](../android/mvp/RELEASE.md) · [THIRD_PARTY_NOTICES.md](../android/mvp/THIRD_PARTY_NOTICES.md) · [owner sign-off package](../../docs/research/mobile/owner-signoff-package.md).
