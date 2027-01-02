// Takes the six real pictures of the tour from the built program, in a fresh invented company of the films.
// Run after stages 2 and 3 are in and the app is built, and again after any screen it shows changes:
//   node docs/film/tour.mjs --program target/debug/factkeep --work target/tour --to web/app/tour/pictures
// Each picture is the viewport at 1200x750, a WebP of at most 80 KB, and all six are at most 400 KB.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { World, W, until } from './world.mjs';

const arg = n => { const i = process.argv.indexOf('--' + n); return i < 0 ? undefined : process.argv[i + 1]; }, J = JSON.stringify;
const work = arg('work'), program = arg('program'), to = path.resolve(arg('to') ?? 'web/app/tour/pictures');
if (!work || !program) { console.error('use: node docs/film/tour.mjs --program FILE --work FOLDER [--to FOLDER]'); process.exit(2); }
const [SERVER, CDP, WIDE, HIGH] = [4851, 4854, 1200, 750];
const MOST = 80 * 1024, ALL = 400 * 1024;
const only = arg('only')?.split(',');
const STEPS = [
  'tour-1-write-a-page.webp',
  'tour-2-find-anything.webp',
  'tour-3-look-back.webp',
  'tour-4-bring-in-notes.webp',
  'tour-5-ask-a-helper.webp',
  'tour-6-make-it-yours.webp',
];
if (only && !only.every(step => /^[1-6]$/.test(step))) { console.error('--only takes step numbers 1 to 6, such as 4,5'); process.exit(2); }

for (const d of [work, to]) fs.mkdirSync(d, { recursive: true });

// ---- What the pictures show: an invented seed list in the Fernhill space, its history, notes to bring in, a waiting suggestion, and the one form ----
const NOTE_FILES = {
  'Spring sowing.md': '# Spring sowing\n\nBroad beans and sweet peas go in first.\n',
  'Seed trays.md': '# Seed trays\n\nWash them well, and label each one.\n',
  'Tomato varieties.md': '# Tomato varieties\n\nGardeners Delight and Sungold.\n',
  'customer-list.md': '# People who ordered\n\nNot for sharing.\n',
  'cover.png': 'not a note',
};

// ---- A Chrome of its own, with an empty profile. It reaches nothing but this computer. ----
const profile = path.resolve(work, 'profile'); fs.rmSync(profile, { recursive: true, force: true });
const chrome = spawn(process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ['--headless=new', '--remote-debugging-port=' + CDP, '--user-data-dir=' + profile, '--hide-scrollbars', '--no-first-run', '--no-default-browser-check', '--use-mock-keychain', '--disable-sync', '--disable-extensions', '--disable-component-update', '--disable-background-networking', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', 'about:blank'], { stdio: 'ignore' });
let world; process.on('exit', () => { world?.stop(); chrome.kill(); }); process.on('SIGINT', () => process.exit(130));
const ws = new WebSocket((await until('a browser', async () => (await (await fetch(`http://127.0.0.1:${CDP}/json`)).json()).find(x => x.type === 'page'))).webSocketDebuggerUrl); await new Promise(go => ws.onopen = go);
let n = 0; const waits = {}, on = {}, wrong = [];
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id) { waits[m.id]?.(m); delete waits[m.id]; } else on[m.method]?.(m.params); };
const send = (method, params = {}) => new Promise((ok, no) => { const stop = setTimeout(() => no(Error(method + ': no answer')), 30000); waits[++n] = m => clearTimeout(stop) || m.error ? no(Error(method + ': ' + m.error.message)) : ok(m.result); ws.send(J({ id: n, method, params })); });
on['Runtime.exceptionThrown'] = p => wrong.push(p.exceptionDetails.exception?.description ?? p.exceptionDetails.text);
on['Page.javascriptDialogOpening'] = () => send('Page.handleJavaScriptDialog', { accept: true });
for (const d of ['Page', 'Runtime', 'Network', 'DOM']) await send(d + '.enable');
await send('Emulation.setDeviceMetricsOverride', { width: WIDE, height: HIGH, deviceScaleFactor: 1, mobile: false });
await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }, { name: 'prefers-reduced-motion', value: 'reduce' }] });
await send('Emulation.setFocusEmulationEnabled', { enabled: true });

// ---- What a person does. A thing is found by its words: { css, is, has }. ----
const LIB = `const seen=e=>e.getClientRects().length>0,find=t=>[...document.querySelectorAll(t.css)].filter(seen).find(e=>(!t.is||e.textContent.trim()===t.is||e.getAttribute('aria-label')===t.is)&&(!t.has||e.textContent.includes(t.has)))||null;`;
async function fr(body) { const got = await send('Runtime.evaluate', { expression: `(async()=>{${LIB}${body}})()`, returnByValue: true, awaitPromise: true }); if (got.exceptionDetails) throw Error(got.exceptionDetails.exception?.description ?? got.exceptionDetails.text); return got.result.value; }
const isThere = t => fr(`return !!find(${J(t)})`), see = (words, css = 'body') => until('to read ' + words, () => fr(`return [...document.querySelectorAll(${J(css)})].some(e=>e.innerText.includes(${J(words)}))`), 15000);
async function press(t) {
  await until('to see ' + J(t), () => isThere(t), 15000); await W(200);
  const [x, y] = await fr(`const e=find(${J(t)}),r=e.getBoundingClientRect();if(r.top<0||r.bottom>innerHeight)e.scrollIntoView({block:'center'});const b=e.getBoundingClientRect();return [b.left+Math.min(b.width/2,80),b.top+Math.min(b.height/2,60)]`);
  for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', clickCount: type === 'mouseMoved' ? 0 : 1 }); await W(500);
}
async function type(words) {
  for (const c of words) {
    const [code, text] = c === ' ' ? [32, ' '] : [c.toUpperCase().charCodeAt(0), c];
    const base = { key: c, code: c === ' ' ? 'Space' : c, windowsVirtualKeyCode: code, text, modifiers: 0 };
    await send('Input.dispatchKeyEvent', { type: 'keyDown', ...base });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: c, code: c === ' ' ? 'Space' : c, windowsVirtualKeyCode: code, modifiers: 0 });
    await W(10);
  }
  await W(150);
}
async function pressEnter() {
  const base = { key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 };
  await send('Input.dispatchKeyEvent', { type: 'keyDown', ...base, text: '\r' });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...base });
  await W(200);
}
async function insertText(words) { await send('Input.insertText', { text: words }); await W(250); }
async function open(where) { await send('Page.navigate', { url: `http://127.0.0.1:${SERVER}${where}` }); await W(300); await until('the page', () => fr(`return document.readyState==='complete'&&document.body.innerText.trim().length>40`)); await W(600); if (process.env.TOUR_DEBUG) console.log('opened', where, await fr(`return location.href`), await fr(`return document.querySelector('#pan') ? 'pan' : 'no-pan'`)); }
async function signIn() {
  const answer = await fetch(`http://127.0.0.1:${SERVER}/sign-in`, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', origin: `http://127.0.0.1:${SERVER}` }, body: new URLSearchParams({ to: '/', key: world.keys.ana }), redirect: 'manual' });
  await send('Network.clearBrowserCookies'); for (const line of answer.headers.getSetCookie()) { const [pair] = line.split(';'), at = pair.indexOf('='); await send('Network.setCookie', { url: `http://127.0.0.1:${SERVER}/`, name: pair.slice(0, at), value: pair.slice(at + 1), httpOnly: true }); }
}

// ---- The size of the WebP in its header, so a wrong crop or a wrong format fails here ----
function webpSize(bytes) {
  if (bytes.length < 30 || bytes.toString('latin1', 0, 4) !== 'RIFF' || bytes.toString('latin1', 8, 12) !== 'WEBP') throw Error('not a WebP picture');
  const chunk = bytes.toString('latin1', 12, 16);
  if (chunk === 'VP8X') return [1 + bytes.readUIntLE(24, 3), 1 + bytes.readUIntLE(27, 3)];
  if (chunk === 'VP8 ') return [bytes.readUInt16LE(26) & 0x3fff, bytes.readUInt16LE(28) & 0x3fff];
  if (chunk === 'VP8L') { const bits = bytes.readUInt32LE(21); return [(bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1]; }
  throw Error('unknown WebP chunk ' + chunk);
}

const shots = [];
/** Captures the viewport as a WebP at 1200x750, lowering the quality only if a picture would be over 80 KB. */
async function capture(name) {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 }); await until('the small message to go', () => fr(`return !document.querySelector('.toast p')`), 15000); await W(700);
  for (const quality of [80, 76, 72, 68]) {
    const { data } = await send('Page.captureScreenshot', { format: 'webp', quality });
    const bytes = Buffer.from(data, 'base64'), [w, h] = webpSize(bytes);
    if (w !== WIDE || h !== HIGH) throw Error(`${name}: ${w}x${h}, not ${WIDE}x${HIGH}`);
    if (bytes.length <= MOST) { shots.push({ name, bytes, quality }); fs.writeFileSync(path.join(work, name), bytes); console.log('made', name, bytes.length, 'bytes at quality', quality); return; }
  }
  throw Error(`${name} is over 80 KB even at quality 68`);
}

// ---- The six screens, in the order the tour teaches them ----
/** A fresh invented space named Fernhill, with Ana as its person and the admin's login for the helper's suggestion. */
async function freshSpace() {
  const dir = world.dir; fs.rmSync(dir, { recursive: true, force: true });
  for (const d of ['home', 'tmp', 'fernhill']) fs.mkdirSync(`${dir}/${d}`, { recursive: true });
  world.run(['server', 'init', dir + '/team']);
  world.run(['server', 'workspace', 'add', 'fernhill', '--dir', dir + '/team']);
  const made = JSON.parse(world.run(['server', 'key', 'add', '--workspace', 'fernhill', '--name', 'people/ana', '--role', 'manage', '--dir', dir + '/team', '--json']));
  world.keys.ana = made.secret; world.people = ['ana']; world.at = `http://127.0.0.1:${world.port}`;
  world.start('run', dir + '/team');
  await until('the server', async () => { try { return await world.ask('ana', '/v1/me'); } catch { return null; } });
  // The person's own key in the new space; the workspace key only makes the space.
  const space = await world.ask('ana', '/v1/spaces', { name: 'Fernhill' });
  world.keys.ana = space.secret;
  const admin = await world.does('ana', 'key.add', { name: 'agents/admin', role: 'work' });
  world.keys.admin = /fk_[\w-]+/.exec(JSON.stringify(admin))[0];
}

async function writeSpringPage() {
  await open('/home');
  await press({ css: 'button', is: 'Write a page' });
  await until('the title box', () => isThere({ css: 'textarea#title' }), 15000);
  await W(600);
  await fr(`const t=document.querySelector('textarea#title'); t.focus(); t.select(); return true;`);
  await type('Spring seed list');
  await until('the title saved', () => fr(`return document.querySelector('textarea#title')?.value === 'Spring seed list'`), 10000);
  await pressEnter();
  await until('the text box', () => isThere({ css: '#doc [contenteditable=true]' }), 15000);
  await W(400);
  await insertText('Broad beans and sweet peas arrive in March. The first boxes go to the market on Saturday.');
  await until('Saved', () => fr(`return document.querySelector('#saved')?.innerText === 'Saved'`), 20000);
  await W(1200);
}
async function searchSpring() {
  await press({ css: '#side [data-command="find"]' });
  await until('the search box', () => fr(`return document.activeElement?.matches('input[type=search]')`), 10000);
  await type('spring');
  await until('the page found', () => fr(`return document.body.innerText.includes('Spring seed list')`), 15000);
  await W(900);
}
async function historyOfStartHere() {
  const newest = async () => { const page = await world.page('start-here'); return page.version ?? page.now?.version; };
  // A second person's edit gives History two lines: the app groups one person's saves within ten minutes.
  const bo = await world.does('ana', 'key.add', { name: 'people/bo', role: 'work' });
  world.keys.bo = /fk_[\w-]+/.exec(JSON.stringify(bo))[0];
  const before = await world.page('start-here');
  const first = '# Start here\n\nThis page is yours. Write what you want to keep, plan or share.\n\n## This spring\n\nWe are trying four kinds of tomato, and a new pea.\n';
  await world.does('ana', 'page.save', { key: 'start-here', saw: before.version ?? before.now?.version, text: first });
  await world.does('bo', 'page.save', { key: 'start-here', saw: await newest(), text: first.replace('and a new pea.\n', 'and a new pea.\n\nWe bought seed trays from the market on Saturday.\n') });
  await world.yes('start-here');
  await open('/pages/start-here?panel=history');
  await until('the History panel', () => fr(`return !!document.querySelector('#pan') && document.body.innerText.includes('Nothing is lost')`), 15000);
  await W(900);
}
async function bringInReview() {
  const dir = path.resolve(work, 'Seed notes'); fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir, { recursive: true });
  for (const [name, text] of Object.entries(NOTE_FILES)) fs.writeFileSync(path.join(dir, name), text);
  await open('/bring-in');
  await until('the folder button', () => isThere({ css: 'button', is: 'Choose a folder…' }), 15000);
  const { root } = await send('DOM.getDocument', { depth: 1 });
  const { nodeId } = await send('DOM.querySelector', { nodeId: root.nodeId, selector: 'input[type=file]' });
  // A folder of notes: the folder itself first, and its notes if the browser takes only files.
  await send('DOM.setFileInputFiles', { files: [dir], nodeId });
  let shown = false;
  for (const end = Date.now() + 2500; Date.now() < end && !shown;) { shown = await isThere({ css: '[data-bring-review]' }); if (!shown) await W(150); }
  if (!shown) { await send('DOM.setFileInputFiles', { files: Object.keys(NOTE_FILES).map(name => path.join(dir, name)), nodeId }); }
  await until('the review', () => isThere({ css: '[data-bring-review]' }), 12000);
  await see('notes found');
  await see('customer-list');
  await W(900);
}
async function todayWithSuggestion() {
  const brief = await world.does('ana', 'brief.ask', { text: 'Which seeds should we order first?' });
  const { held } = await world.does('admin', 'task.claim', {});
  await world.does('admin', 'brief.suggest', { held, note: '', pages: [{ key: `${brief.place}/spring-sowing`, title: 'Spring sowing', about: 'What to sow first, and when' }, { key: `${brief.place}/seed-trays`, title: 'Seed trays', about: 'How to wash and fill them' }] });
  await open('/today');
  await see('Which seeds should we order first?');
  await see('would make 2 pages');
  await W(900);
}
async function createSpaceForm() {
  await open('/home?create-space');
  await until('the Create a space form', () => fr(`const d=document.querySelector('[data-create-space]'); return !!d && !!d.querySelector('input, textarea') && d.innerText.includes('How to make it?')`), 20000);
  await W(900);
}

let bad = 0;
try {
  world = new World({ dir: path.resolve(work, 'run'), program: path.resolve(program), port: SERVER });
  await freshSpace();
  await signIn();
  const screens = [[writeSpringPage, STEPS[0]], [searchSpring, STEPS[1]], [historyOfStartHere, STEPS[2]], [bringInReview, STEPS[3]], [todayWithSuggestion, STEPS[4]], [createSpaceForm, STEPS[5]]];
  for (const [screen, name] of screens) {
    if (only && !only.includes(name.match(/^tour-(\d)/)[1])) continue;
    try { await screen(); await capture(name); }
    catch (e) { bad++; console.log('FAILED', name, e.message.slice(0, 800)); await send('Page.captureScreenshot', { format: 'png' }).then(({ data }) => fs.writeFileSync(path.join(work, name + '-failed.png'), Buffer.from(data, 'base64'))).catch(() => undefined); break; }
  }
} catch (e) { bad++; console.log('FAILED before the pictures:', e.message.slice(0, 800)); } finally { world?.stop(); }
if (!bad) {
  const total = shots.reduce((sum, { bytes }) => sum + bytes.length, 0);
  if (total > ALL) { bad++; console.log(`FAILED the six pictures are ${total} bytes, over 400 KB`); }
  else {
    for (const { name, bytes } of shots) fs.writeFileSync(path.join(to, name), bytes);
    console.log('made', shots.length === 6 ? 'all six' : shots.length, 'in', to, '—', shots.map(({ name, bytes }) => `${name} ${bytes.length}`).join(', '), `— total ${total} bytes`);
  }
}
if (wrong.length) console.log('errors in the page:', [...new Set(wrong)].slice(0, 5));
await W(300);
process.exit(bad ? 1 : 0);
