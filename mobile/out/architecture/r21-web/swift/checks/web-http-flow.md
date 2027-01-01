# Web HTTP sign-in flow (curl recon, 2026-12-31 20:53, fresh 4880 lab)

The headers below are the server responses saved with the session cookie value redacted
(`factkeep-4880=REDACTED`). The native `fkWebSignIn` repeats step 2 with URLSession and reads
the same `Location` + `Set-Cookie`.

## 1. GET / (Accept: text/html)

`200 OK`, `content-type: text/html; charset=utf-8`; the page is `web-http-signin-page.html`
(title `Sign in to Factkeep`, `<form method="post" action="/sign-in">`, hidden `to`,
`<input id="key" name="key" type="password" placeholder="fk_…" autocomplete="current-password"
autofocus required>`). Headers: `web-http-root-headers.txt`.

## 2. POST /sign-in

Request headers: `Origin: http://127.0.0.1:4880`, `Accept: text/html`,
`Content-Type: application/x-www-form-urlencoded`; body `key=<person key>`.

Response: `web-http-signin-headers.txt` — `HTTP/1.1 303 See Other`, `location: /today`,
`set-cookie: factkeep-4880=REDACTED; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800`.

## 3. GET /today (Cookie: factkeep-4880=…)

`200 OK`, SPA HTML in `web-http-today-page.html` (viewport `width=device-width,
initial-scale=1`, `color-scheme` light dark, `<div id="app">`, `/built/main-*.js`,
`/built/*.css`); headers in `web-http-today-headers.txt`.