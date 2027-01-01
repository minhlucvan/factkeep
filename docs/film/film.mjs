// Plays the flows of story.mjs in the real program. For each it makes a GIF and a still beside it, or with --stills only
// pictures: 0 the first line, then each beat, and 9 the last line. Each flow has a new company, so none needs another.
//   node film.mjs --program FILE --work FOLDER [--web WORKTREE] [--flow main,process] [--dark] [--practice]
//                 [--stills] [--to FOLDER]
// SCRIPT.md has the stories. README.md says how to run it.
import { spawn, spawnSync, execFileSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { World, W, until } from './world.mjs';
import { flows } from './story.mjs';

const arg = n => { const i = process.argv.indexOf('--' + n); return i < 0 ? undefined : process.argv[i + 1]; }, is = n => process.argv.includes('--' + n);
const work = arg('work'), program = arg('program'), web = arg('web'), STILLS = is('stills'), DARK = is('dark');
if (!work || !program) { console.error('use: node film.mjs --program FILE --work FOLDER [--web WORKTREE] [--flow main,process] [--dark] [--practice] [--stills] [--to FOLDER]'); process.exit(2); }
// A flow with a real runner ends programs of this computer at Stop. So it never starts by itself, and only a person may allow it.
const asked = arg('flow')?.split(',') ?? flows.filter(({ boxed }) => !boxed).map(({ id }) => id), unknown = asked.filter(id => !flows.some(f => f.id === id));
if (unknown.length) { console.error(`no flow is called ${unknown.join(', ')}. There are ${flows.map(({ id }) => id).join(', ')}.`); process.exit(2); }
if (asked.length > 1) {
  const at = process.argv.indexOf('--flow'), rest = process.argv.slice(2).filter((_, i) => at < 0 || (i + 2 !== at && i + 1 !== at)); let bad = 0;
  for (const id of asked) if (spawnSync(process.execPath, [process.argv[1], ...rest, '--flow', id], { stdio: 'inherit' }).status) bad++;
  process.exit(bad ? 1 : 0);
}
const flow = flows.find(({ id }) => id === asked[0]), { id } = flow;
if (flow.boxed && !is('runner-allowed')) { console.error(`${id} starts a real runner, and its Stop ends programs on this computer. Ask the owner of the computer first, then add --runner-allowed.`); process.exit(2); }
const [SERVER, STAGE, DOOR, CDP] = [4721, 4722, 4723, 4724], WIDE = 1280, HIGH = 720;
const MOST = flow.most ?? 2e6, SIDE = { x: 24, y: 20, w: 268, h: 604 };
const lay = flow.side ? { x: 308, y: 20, w: 948, h: 604, scale: 1.08, cap: 96, size: 40 } : { x: 24, y: 20, w: 1232, h: 604, scale: flow.scale ?? 1.35, cap: 96, size: 40 };
const began = Date.now(), log = (...a) => console.log(((Date.now() - began) / 1000).toFixed(1).padStart(6), ...a);
const pace = STILLS ? .15 : 1, w = ms => W(ms * pace), J = JSON.stringify;
fs.mkdirSync(work, { recursive: true });

// ---- The company ----
const world = new World({ dir: path.join(work, 'run'), program: path.resolve(program), port: SERVER, team: flow.team });
let stage, door, chrome; const stop = () => { world.stop(); chrome?.kill(); stage?.close(); door?.close(); };
process.on('exit', stop); process.on('SIGINT', () => process.exit(130));
world.boxed = flow.boxed; await world.make(!flow.isBare); if (flow.me) await world.join(flow.me); log(id, 'the company is there');

// ---- The door: the server forbids to be framed, so this passes everything on and takes out that one rule, for the picture. With
// --web it also gives the screens of a worktree in the place of those in the program.
const app = web && path.resolve(web, 'target/web-app'), TYPE = { js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', woff2: 'font/woff2', json: 'application/json' };
door = http.createServer((q, a) => {
  const file = app && q.url.startsWith('/built/') && path.join(app, path.basename(q.url.split('?')[0]));
  if (file && fs.existsSync(file)) { a.writeHead(200, { 'content-type': TYPE[file.split('.').pop()] ?? 'application/octet-stream' }); return fs.createReadStream(file).pipe(a); }
  const headers = { ...q.headers, host: `127.0.0.1:${SERVER}` }; for (const n of ['origin', 'referer']) if (headers[n]) headers[n] = headers[n].replace(/127\.0\.0\.1:\d+/, `127.0.0.1:${SERVER}`);
  // A sandboxed trusted frame asks for its client script without the cookie of the app; the film gives that folder the key.
  if (q.url.startsWith('/built/')) headers.authorization = `Bearer ${world.keys[flow.me ?? world.me]}`;
  const into = q.url === '/film-in' && 'to=%2F&key=' + encodeURIComponent(world.keys[flow.me ?? world.me]);
  if (into) Object.assign(headers, { 'content-type': 'application/x-www-form-urlencoded', 'content-length': into.length, origin: `http://127.0.0.1:${SERVER}` });
  const page = (q.headers.accept ?? '').includes('text/html'); if (page) delete headers['accept-encoding'];
  const on = http.request({ host: '127.0.0.1', port: SERVER, method: into ? 'POST' : q.method, path: into ? '/sign-in' : q.url, headers }, r => {
    const own = { ...r.headers }; delete own['x-frame-options'];
    // A trusted frame is its own origin, so it asks for its client script without that origin. The film lets the built files in.
    if (q.url.startsWith('/built/')) delete own['cross-origin-resource-policy'];
    if (own['content-security-policy']) own['content-security-policy'] = own['content-security-policy'].replace("frame-ancestors 'none'", `frame-ancestors http://127.0.0.1:${STAGE}`).replace("frame-ancestors 'self'", `frame-ancestors 'self' http://127.0.0.1:${STAGE}`);
    if (own.location) own.location = own.location.replace(':' + SERVER, ':' + DOOR);
    if (!app || !(own['content-type'] ?? '').includes('text/html')) { a.writeHead(r.statusCode, own); return r.pipe(a); }
    let s = ''; r.setEncoding('utf8'); r.on('data', d => s += d); r.on('end', () => {
      const m = JSON.parse(fs.readFileSync(app + '/manifest.json', 'utf8'))['app/main.tsx']; delete own['content-length'];
      a.writeHead(r.statusCode, own); a.end(s.replace(/\/built\/main-[\w-]+\.js/g, '/built/' + m.file).replace(/\/built\/main-[\w-]+\.css/g, '/built/' + (m.css?.[0] ?? '')));
    });
  });
  on.on('error', () => a.destroy()); a.on('close', () => on.destroy()); if (into) on.end(into); else q.pipe(on);
}).listen(DOOR, '127.0.0.1');
stage = http.createServer((q, a) => { a.setHeader('content-type', 'text/html; charset=utf-8'); a.end(fs.readFileSync(import.meta.dirname + '/stage.html')); }).listen(STAGE, '127.0.0.1');

// ---- A Chrome of its own, with an empty profile. It reaches nothing but this computer. ----
chrome = spawn(process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ['--headless=new', '--remote-debugging-port=' + CDP, '--user-data-dir=' + path.join(work, 'run/profile'), '--hide-scrollbars', '--no-first-run', '--no-default-browser-check', '--use-mock-keychain', '--disable-sync', '--disable-extensions', '--disable-component-update', '--disable-background-networking', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', '--disable-site-isolation-trials', '--disable-features=IsolateOrigins,site-per-process,OriginKeyedProcessesByDefault', 'about:blank'], { stdio: 'ignore' });
async function tab(target) {
  const ws = new WebSocket(target.webSocketDebuggerUrl); await new Promise(go => ws.onopen = go);
  let n = 0; const waits = {}, on = {};
  ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id) { waits[m.id]?.(m); delete waits[m.id]; } else on[m.method]?.(m.params); };
  return { on, close: () => ws.close(), send: (method, params = {}) => new Promise((ok, no) => { waits[++n] = m => m.error ? no(Error(method + ': ' + m.error.message)) : ok(m.result); ws.send(J({ id: n, method, params })); }) };
}
const list = async () => (await fetch(`http://127.0.0.1:${CDP}/json`)).json();
const { on, send } = await tab(await until('a browser', async () => (await list()).find(x => x.type === 'page')));
const contexts = new Map(), wrong = [], frames = []; let frame;
on['Runtime.executionContextCreated'] = ({ context: c }) => { if (c.auxData.isDefault) contexts.set(c.auxData.frameId, c.id); };
on['Runtime.executionContextDestroyed'] = ({ executionContextId: n }) => { for (const [f, c] of contexts) if (c === n) contexts.delete(f); };
on['Runtime.exceptionThrown'] = p => wrong.push(p.exceptionDetails.exception?.description ?? p.exceptionDetails.text);
on['Page.screencastFrame'] = p => { const n = String(frames.length).padStart(5, '0') + '.jpg'; fs.writeFileSync(`${work}/run/f/${n}`, Buffer.from(p.data, 'base64')); frames.push([n, p.metadata.timestamp]); send('Page.screencastFrameAck', { sessionId: p.sessionId }); };
for (const d of ['Page', 'Runtime']) await send(d + '.enable');
await send('Emulation.setDeviceMetricsOverride', { width: WIDE, height: HIGH, deviceScaleFactor: 1.5, mobile: false });
await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: DARK ? 'dark' : 'light' }] });
await send('Emulation.setFocusEmulationEnabled', { enabled: true });
await send('Page.navigate', { url: `http://127.0.0.1:${STAGE}/` });
const tree = async () => (await send('Page.getFrameTree')).frameTree;
await until('the stage', async () => { frame = (await tree()).childFrames?.[0]?.frame.id; return frame; });
const top = (await tree()).frame.id;
async function ev(where, code) {
  const got = await send('Runtime.evaluate', { expression: code, contextId: contexts.get(where), returnByValue: true, awaitPromise: true });
  if (got.exceptionDetails) throw Error((got.exceptionDetails.exception?.description ?? got.exceptionDetails.text) + '\n' + code.slice(0, 200));
  return got.result.value;
}
await until('the script of the stage', () => ev(top, `typeof lay==='function'`));
const st = (fn, ...a) => ev(top, `${fn}(${a.map(x => J(x) ?? 'null').join(',')})`);
await st('lay', lay); await st('look', DARK); if (flow.noMouse) await st('keysLow');

// ---- What a person does. A thing is found by its words: { css, is, has }. ----
const LIB = `const all=s=>[...document.querySelectorAll(s)],seen=e=>e.getClientRects().length>0,find=t=>{const l=all(t.css||'button,a,summary,[role=menuitem],[role=tab]').filter(seen);return l.find(e=>(!t.is||e.textContent.trim()===t.is||e.getAttribute('aria-label')===t.is)&&(!t.has||e.textContent.includes(t.has)))||null};`;
const fr = body => ev(frame, `(async()=>{${LIB}${body}})()`), q = t => J(typeof t === 'string' ? { is: t } : t);
let view = { k: 1, x: 0, y: 0 };
const point = (x, y) => [lay.x + view.x + x * lay.scale * view.k, lay.y + view.y + y * lay.scale * view.k];
const said = (css = 'body') => fr(`return document.querySelector(${J(css)})?.innerText??''`);
const see = (words, css = 'body', time = 9000) => until('to read ' + words, async () => (await said(css)).includes(words), time);
const isThere = t => fr(`return !!find(${q(t)})`);
async function rect(t) {
  await until('to see ' + q(t), () => isThere(t), 8000);
  const look = `const e=find(${q(t)});if(!e)return [false];const r=e.getBoundingClientRect(),o=document.elementFromPoint(r.left+Math.min(r.width/2,80),r.top+Math.min(r.height/2,60)),free=r.top>=0&&(r.bottom<=innerHeight||r.height>300)&&(e.contains(o)||!!o?.contains(e));`;
  await fr(look + `if(!free)e.scrollIntoView({block:'center'})`); let last;
  for (const end = Date.now() + 6000; ;) {
    await W(70); const [free, ...r] = await fr(look + 'return [free,r.left,r.top,r.width,r.height]'); if (free && J(r) === J(last)) return r; last = r;
    if (Date.now() > end) throw Error('something lies over ' + q(t));
  }
}
async function mouse(t, at = 80) { if (flow.noMouse) throw Error('this film has no mouse, and it asked for ' + q(t)); const [x, y, wide, high] = await rect(t), p = point(x + Math.min(wide / 2, at), y + Math.min(high / 2, 60)); await st('to', ...p, 550 * pace); await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p[0], y: p[1] }); return p; }
async function press(t, wait = 450) {
  const [x, y] = await mouse(t); await w(140); await st('rip');
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
  await w(wait); await W(60);
}
/** Chooses a whole line of a text, so that typing takes its place. */
async function choose(t) { const [x, y] = await mouse(t); for (const n of [1, 2, 3]) for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: n }); await w(300); }
async function type(words, ms = 34) { for (const c of words) { await send('Input.dispatchKeyEvent', { type: 'char', text: c }); await w(ms); } }
const KEYS = { Enter: 13, Escape: 27, Tab: 9, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, ' ': 32, '.': 190 };
const CAPS = { Escape: 'Esc', ArrowLeft: '←', ArrowUp: '↑', ArrowRight: '→', ArrowDown: '↓', ' ': 'Space' };
/** With `mod` it is held together with ⌘. */
async function key(k, shown, mod = false) {
  if (shown) await st('pressed', shown);
  const text = k === 'Enter' ? '\r' : k.length === 1 && flow.noMouse ? k : undefined;
  for (const t of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type: t, key: k, code: /^[a-z]$/.test(k) ? 'Key' + k.toUpperCase() : k, windowsVirtualKeyCode: KEYS[k] ?? k.toUpperCase().charCodeAt(0), modifiers: mod ? 4 : 0, ...(t === 'keyDown' && text && !mod && { text }) });
  await w(350);
}
/** Presses these one after the other, as in `g t`, and shows them as they come. */
async function keys(all, rest = 500) { const said = []; for (const k of all.split(' ')) { said.push(CAPS[k] ?? (k.length === 1 ? k.toUpperCase() : k)); await key(k, said.join('  ')); } await w(rest); }
/** Goes nearer to one thing, so that it can be read, and back with nothing. */
async function near(t, k = 1.35) {
  if (!t) view = { k: 1, x: 0, y: 0 };
  else { const [x, y, wide, high] = await rect(t), mid = (a, size) => Math.min(0, Math.max(size - size * k, size / 2 - a * lay.scale * k)); view = { k, x: mid(x + wide / 2, lay.w), y: mid(y + Math.min(high, 300) / 2, lay.h) }; }
  await st('near', view.k, view.x, view.y); await w(420);
}
async function open(where) { await ev(top, `$('app').src=${J(`http://127.0.0.1:${DOOR}${where}`)}`); await W(250); await until('the page', () => fr(`return document.readyState==='complete'&&document.body.innerText.trim().length>40`)); await W(500); if (flow.noMouse) await ev(top, `$('app').focus()`); }
const cuts = []; async function quiet(run) { const a = Date.now() / 1000, got = await run(); while (cuts.at(-1)?.[0] >= a) cuts.pop(); cuts.push([a, Date.now() / 1000 - .05]); if (now) now.end += Date.now() - a * 1000; return got; }
/** Presses `t`, or does it, and cuts the time in which the small message of the app would lie over the page. */
async function calm(t) { if (typeof t !== 'function') { await mouse(t); await w(250); } await quiet(async () => { await (typeof t === 'function' ? t() : press(t, 0)); const there = () => fr(`return !!document.querySelector('.toast p')`); for (const most = Date.now() + 2500; !await there() && Date.now() < most;) await W(40); await until('the small message to go', async () => !await there(), 12000); }); }
async function picture(to) { fs.writeFileSync(to, Buffer.from((await send('Page.captureScreenshot', { format: 'png' })).data, 'base64')); }

// ---- The flow ----
let now = null, face = null; const left = [], pictures = path.join(work, 'stills'), to = arg('to') ?? work, name = id + (DARK ? '-dark' : '') + (web ? '-try' : '');
/** Shows the folder as it is on the disk now. `lit` are names that just changed. Only the folders in `flow.side` are open. */
async function folder(...lit) {
  const rows = [], all = (dir, depth) => { for (const d of fs.readdirSync(dir, { withFileTypes: true }).filter(d => !d.name.startsWith('.')).sort((a, b) => b.isDirectory() - a.isDirectory() || a.name.localeCompare(b.name))) {
    const at = path.join(dir, d.name), name = d.name.replace(/\.md$/, ''), isOpen = flow.side.includes(name);
    rows.push({ depth, name, dir: d.isDirectory(), lit: lit.includes(name), more: d.isDirectory() && !isOpen ? String(fs.readdirSync(at).length) : '' }); if (d.isDirectory() && isOpen) all(at, depth + 1);
  } };
  all(world.company, 0); await st('side', SIDE, 'fernhill', rows);
}
const o = { folder, world, w, W, st, fr, see, said, isThere, press, choose, mouse, type, key, keys, near, open, quiet, calm, until, log };
fs.mkdirSync(work + '/run/f', { recursive: true }); for (const f of [pictures, to]) fs.mkdirSync(f, { recursive: true });
await open('/film-in');
const missing = []; for (const where of flow.needs ?? []) if (!await world.knows(where)) missing.push(where);
if (missing.length) { console.error(`${id} needs ${missing.join(', ')}, and this program does not have it.`); process.exit(is('practice') ? 0 : 1); }

const cardOf = last => last ? `<h1>${flow.last}</h1><p>${flow.end ?? 'Factkeep'}</p><small>${flow.note}</small>` : `<h1>${flow.first}</h1><p class="who">${flow.who}</p>`;
async function cardStill(last) { await st('card', cardOf(last), true, true); await st('says', true); await W(500); await picture(`${pictures}/${id}-${last ? 9 : 0}.png`); await st('card', null, false, true); }
let failed = false;
try {
  await flow.before(o);
  if (STILLS) { await cardStill(false); await cardStill(true); }
  else {
    await st('card', cardOf(false), true, true); await st('cap', flow.beats[0].words); await W(500);
    await send('Page.startScreencast', { format: 'jpeg', quality: 94, maxWidth: 1920, maxHeight: 1080, everyNthFrame: 1 });
    await W(200); await st('says', true); await W(1900); await st('says', false); await W(200); await st('card', null, false); await W(200);
  }
  for (const [n, beat] of flow.beats.entries()) {
    const file = `${pictures}/${id}-${n + 1}.png`; log(id, n + 1, beat.words);
    if (n) await st('near', 1, 0, 0); view = { k: 1, x: 0, y: 0 };
    if (beat.before) await quiet(() => beat.before(o));
    now = { end: Date.now() + beat.seconds * 1000 }; await st('cap', beat.words); let has = false;
    o.still = async () => { has = true; if (beat.face) face = Date.now() / 1000; if (STILLS) { await W(700); await picture(file); } };
    await beat.play(o); if (!has) await o.still();
    const rest = now.end - Date.now(); if (!STILLS) { if (rest > 0) await W(rest); else if (rest < -300) log(`  longer by ${(-rest / 1000).toFixed(1)} s`); }
    left.push([id, n + 1, 'program', '']); now = null;
  }
} catch (e) { failed = true; left.push([id, left.length + 1, 'failed', e.message.split('\n')[0]]); log('FAILED', id, e.message.slice(0, 500)); if (world.said.trim()) log('the server said:', world.said.trim().slice(-600)); await picture(`${pictures}/${id}-failed.png`).catch(() => { }); }
if (wrong.length) log('errors in the page:', [...new Set(wrong)].slice(0, 5));
if (STILLS || failed) { fs.writeFileSync(`${pictures}/${id}.json`, J(left)); process.exit(failed ? 1 : 0); }
await st('card', cardOf(true), true); await W(200); await st('says', true); await W(1700); await st('says', false); await W(300);
const end = Date.now() / 1000; await send('Page.stopScreencast');

const lost = t => cuts.reduce((sum, [a, b]) => sum + Math.max(0, Math.min(t, b) - a), 0), at = t => t - lost(t), start = at(frames[0][1]);
let text = ''; frames.forEach(([n, t], i) => { const long = at(frames[i + 1]?.[1] ?? end) - at(t); if (long > .0005) text += `file 'run/f/${n}'\nduration ${long.toFixed(4)}\n`; }); text += `file 'run/f/${frames.at(-1)[0]}'\n`;
fs.writeFileSync(work + '/list.txt', text);
const film = `${work}/${name}.mp4`, gif = `${to}/${name}.gif`, still = `${to}/${name}.png`, ff = (...a) => execFileSync('ffmpeg', ['-y', '-v', 'error', ...a]), size = f => fs.statSync(f).size;
ff('-f', 'concat', '-safe', '0', '-i', work + '/list.txt', '-vf', 'fps=30,scale=1920:1080:flags=lanczos,format=yuv444p', '-c:v', 'libx264', '-qp', '0', '-preset', 'veryfast', '-an', '-t', (at(end) - start).toFixed(2), film);
// Nothing is lost before this step: each picture that differs a little from the one before makes the GIF larger.
// As good as it can be below the limit: first fewer pictures a second, then fewer colours, because a thin line or a small dot loses its colour first.
// The green dot of "Approved" and the tints are a few points each, and would turn grey. So the palette sees each as a blinking square; the film does not.
const TINTS = DARK ? ['2f9e5b', 'f0b429', '264232', '4a4020', '1f4346', '263f5e', '4f2f3e', '523a22', '55302b', '7fb0f5'] : ['2f9e5b', 'b26a00', 'dcefdc', 'faefc3', 'd5eeee', 'dbe8f8', 'f8dfe9', 'fbe5d0', 'fbdfdb', '1f5fbf'];
const squares = TINTS.map((c, i) => `drawbox=x=${i * 60}:y=0:w=60:h=60:color=0x${c}:t=fill:enable='mod(n,2)'`).join(',');
for (const [fps, colours] of [[15, 128], [12, 128], [10, 128], [10, 112], [10, 80], [8, 48]]) {
  ff('-i', film, '-vf', `fps=${fps},scale=1200:-1:flags=lanczos,split[a][b];[a]${squares},palettegen=max_colors=${colours}:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle`, gif);
  log(id, `${fps} pictures a second, ${colours} colours: ${(size(gif) / 1e6).toFixed(2)} MB`); if (size(gif) <= MOST) break;
}
ff('-ss', (at(face) + .4 - start).toFixed(2), '-i', film, '-frames:v', '1', '-vf', 'scale=1200:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=200[p];[b][p]paletteuse=dither=none', still);
log(id, 'made', (at(end) - start).toFixed(1) + ' s', `still ${(size(still) / 1e3).toFixed(0)} KB`);
if (size(gif) > MOST) { console.error(`${gif} is larger than ${MOST / 1e6} MB. Make the story calmer: less movement, fewer near views.`); process.exit(1); }
process.exit(0);
