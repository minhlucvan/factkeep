# Round 24 — HTTPS/TLS loopback lab + on-emulator HTTPS walk (lead, task-78)

**Status: PASS at the loopback-lab level — the web shell was walked over HTTPS on the release artifact built from the R24 AAB (universal APK, sha `d3497a4b…`), with a locally trusted CA; host checks and the device walk both pass, 0 FATAL. NOT a public host or a publicly trusted certificate (owner-blocked), NOT a store build; the CA trust procedure is emulator-only (userdebug AVD, `-writable-system`, zygote-namespace bind mount, volatile across cold boots).**

The harness is real lab tooling in `mobile/live/` (README section **HTTPS loopback lab (round 24)**): a local CA + leaf for 127.0.0.1/localhost, a small TLS reverse proxy, and the lab server in its existing **`--behind-tls-proxy`** mode (so the origin check expects `https://` and the session cookie is `__Host-factkeep` with `Secure`).

## Harness files

- `mobile/live/serve-tls.sh` — generates the local CA + leaf (RSA 2048, SHA-256, 30 days, SAN `IP:127.0.0.1, DNS:localhost`) in `DIR/tls` (keys stay out of the repo), starts `serve.sh --behind-tls-proxy` on a loopback HTTP port and `tls-proxy.py` on the TLS port, prints the https origin, CA path + sha256, Android system-store name. Ctrl-C stops both.
- `mobile/live/tls-proxy.py` — HTTP/1.1 TLS reverse proxy (stdlib; loopback only; forwards method/path/headers/bodies, preserves multiple `Set-Cookie`; access-log lines `method path status bytes`, never headers/cookies/bodies).
- `mobile/live/trust-ca.sh` — installs a lab CA into a **userdebug emulator's** system CA store (`adb root` + `adb remount`, push to `/system/etc/security/cacerts/<hash>.0`, chmod 644, restorecon). **On Android 14+ this alone is not enough** — see the finding below.
- `mobile/live/serve.sh` — new optional `--behind-tls-proxy` pass-through (default unchanged); used by `serve-tls.sh`.

## Host checks (`host-check.txt`, `certificates.txt`)

- `openssl verify -CAfile ca.pem leaf.pem` → OK; `curl --cacert ca.pem https://127.0.0.1:4930/healthz` → 200 (`ssl_verify_result=0`); `curl` without the CA → `unable to get local issuer certificate`; `https://localhost:4930/healthz` (DNS SAN) → 200.
- `POST /sign-in` with `Origin: https://127.0.0.1:4930` → **303 `/today`** + `Set-Cookie: __Host-factkeep=<redacted>; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800; Secure`; `/today` → 200 (756 B SPA); `/built/main-nvOg8AOR.js` → 200 (241,207 B); `/new?text=hello%20tls` → 200.
- The server's `check_origin` is what rejects a TLS proxy that is not declared: before `--behind-tls-proxy`, `POST /sign-in` over TLS was **403** (`a proxy in front must pass on Host`); with the flag it passes. This is the production deployment shape.

## Android 14+ system CA trust — finding and emulator procedure (`trust-store.txt`)

1. Pushing the CA into `/system/etc/security/cacerts` (and rebooting) was **not** trusted: Android 14+ reads the CA store from the read-only **Conscrypt APEX** `/apex/com.android.conscrypt/cacerts` (149 certs); the system dir is not read for trust. WebView logged `Trust anchor for certification path not found` (Chromium `net_error -202`).
2. A bind mount over the APEX dir done from `adb shell` is **not** visible to app processes: root shell saw 150 certs, the app/WebView process saw 149 (different mount namespaces: shell/init `mnt:[4026532299]`, zygote `mnt:[4026532952]`; apps inherit zygote).
3. Doing the bind mount **inside zygote's namespace** (`nsenter -t <zygote64> -m -- mount --bind /data/local/tmp/cacerts-r24 /apex/com.android.conscrypt/cacerts`) makes new app processes see 150; force-stop + relaunch the app. (Emulator-only; never a real device or store build.)
4. Having the CA in **both** `/system/etc/security/cacerts` and the APEX dir made Chromium fail with `net_error -210` (non-unique name); removing the `/system` copy fixed it. The WebView Browser Tester then loaded `https://127.0.0.1:4930/healthz` → `{"ok":true,"protocol":1}` (`tls-healthz-webview.png`).
5. The trust is volatile: the CA lives in the `/data` scratch overlay + a zygote-namespace bind mount, lost on a cold boot; redo steps 2–3 after each boot. The CA/keys are never in the repo and the app is not modified.

## Walk on the release artifact from the AAB (universal APK `d3497a4b…`, debug-key dry run; emulator-5554, fresh lab 4930 → 4931 behind TLS)

- Connect form: server address `https://127.0.0.1:4930` + person key → **`web sign-in: signed in, opening https://127.0.0.1:4930/today`** → web Today rendered (`tls-today.png`); `POST /sign-in 303` reached the lab through the TLS proxy.
- **Share capture over HTTPS** (explicit SEND intent; see the `am` note below): `share: pending capture (27 chars)` → `share: loading https://127.0.0.1:4930/new?text=…` → new page **`share-mybqydku-9dhk`**, title “TLS walk: shared over https”, server truth v1 (`truth-share-v1.json`, `truth-pages-list.json`) → opened in the Tiptap editor (`tls-share-created.png`). (An earlier 3-char share “TLS” from device-shell quoting created `share-mybqy1qr-ld2a` — recorded, not hidden.)
- **Tiptap edit + save over HTTPS**: typed `saved over tls` into the body; autosave fired on blur (tap outside) → server truth `/api/page` **v1 → v2**, doc text `TLS walk: shared over htsaved over tlstps` (`truth-share-v2.json`; `tls-tiptap-saved.png`). The web editor's save is pause/blur-driven; while the keyboard stayed open with the caret in the editor no save had been sent.
- **Session expiry + auto re-auth over HTTPS**: restarted the lab server (in-memory sessions lost) → deep link `factkeep://pages/notes/chioggia` → `deep link: loading https://127.0.0.1:4930/pages/notes/chioggia` → `session expired: sign-in page at /pages/notes/chioggia; re-signing in once` → `session re-auth ok; reloading https://127.0.0.1:4930/pages/notes/chioggia` → Chioggia over HTTPS (`tls-reauth.png`). One attempt, no loop.
- **Keystore auto sign-in over HTTPS**: force-stop → launch → `web sign-in: signed in, opening https://127.0.0.1:4930/today` (no form) (`tls-auto-signin.png`); a second `POST /sign-in 303` in the lab log.
- Proxy access log shows the TLS requests (`proxy-access.log`): `POST /sign-in 303`, pages, `/api/page`, `/v1/ask/news` etc.; `server-requests.txt` has the lab's own request lines.
- `logcat-tls.txt`: app + system lines from the walk, **0 FATAL**; no key or home path in evidence (scanned).

## Notes and limits

- **`am start` ordering matters:** `am start -W -a android.intent.action.SEND -t text/plain --es ... <pkg>` put the package after the extra and resolved to the chooser; `-n dev.factkeep.mobile.mvp/.MainActivity` **before** `-a/--es` is delivered to the running activity (`Warning: Activity not started, intent has been delivered…`). Android's SEND chooser UI was not exercised (explicit intents only), same as R23.
- **Not proven:** a public host/domain, a publicly trusted certificate, DNS, HSTS, a production reverse proxy; Play-delivered split APKs; physical devices; production user-build DevTools; 200%/dark/TalkBack/contrast; release performance; iOS; `cargo xtask verify`. **R24 findings still open:** rotation/Activity recreation replays the retained share/deep-link intent (R24 release-walk finding — R23's rotation check was masked by a blank last intent); WebView DevTools reachable on the userdebug image; Rust `.so` panic paths put 15 home-path strings in the extracted AAB/APK (raw AAB 0; inherited from R22/R23). The CA-trust procedure above is emulator-only lab plumbing and must never be used on a real device or a store build.
- **Next:** fix the rotation/intent replay + regression walk (rebuild AAB/R8); then the owner-blocked public HTTPS staging host, physical devices/a11y/perf, push, file upload/download, CI on GitHub, owner sign-off.
