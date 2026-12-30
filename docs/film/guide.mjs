// Takes the still pictures of the guide in the real program, all in the invented company of the films. One command makes all of them:
//   node docs/film/guide.mjs --program target/debug/factkeep --work target/guide --to docs/pictures
// `--only task,today` takes some. `--web WORKTREE` shows the screens built there, on this program, for a try before a release.
// README.md says how a picture is meant. Each scene has a new company, so none needs another.
import { spawn, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { World, W, until } from './world.mjs';
import { book } from './book.mjs';
import { page, files, costs } from './story.mjs';

const arg = n => { const i = process.argv.indexOf('--' + n); return i < 0 ? undefined : process.argv[i + 1]; }, J = JSON.stringify;
const work = arg('work'), program = arg('program'), web = arg('web') && path.resolve(arg('web'), 'target/web-app');
if (!work || !program) { console.error('use: node guide.mjs --program FILE --work FOLDER [--to FOLDER] [--only NAME,NAME] [--web WORKTREE]'); process.exit(2); }
const [SERVER, CDP, WIDE, HIGH] = [4831, 4834, 1200, 750], to = arg('to') ?? path.join(work, 'pictures');

const CELLS = 'notes/suppliers/ardent-cells', COST = 'notes/prices/what-a-sensor-costs-us', QUAY = 'notes/customers/north-quay-marina', RELEASE = 'notes/processes/how-we-release', BOOK = 'notes/prices/what-we-buy';
const MEETING = 'notes/meetings/2026-11-18-north-quay', OFFER = 'notes/offers/offer-for-north-quay', BACK = 'notes/processes/when-a-sensor-comes-back', SUPPLIER = 'types/supplier', SUPPLIERS = 'notes/suppliers';

// ---- What the company does before a picture ----
const HOW = `1. Look who bought it, and what we promised them.
2. If the promise still holds, they get a new sensor within two days.
3. Write them what we do now.

## Done when

- [ ] It says when the new sensor arrives
- [ ] It has fewer than 170 words
`;
const WENT_WELL = `Dear Dag,

your sensor is here, and we found the fault: the seal was missing. A new one is with you on Thursday. You pay nothing.

Tom
`;
const LETTER = `Dear Ruth,

sensor 0417 came back to us today, with salt in the plug. A new one is with you within two days. You pay nothing for it: we promised that until the end of June.

We are looking at the old one now. The seal was missing, and we want to know why. Please look at the plugs of the other sensors when you are at the boats. If one of them is white inside, send it to us, and you get a new one in the same way.

Kind regards
Ana
`;
const TASKS = [
  ['Order cases for February', 'ana'], ['Ask Lowfield for a better price', 'keeper'], ['Look for a second firm for batteries', 'keeper', 'claimed'],
  ['Try release 15 in the cold room', 'tester', 'claimed'], ['Put release 15 together', 'builder', 'done'], ['Write what is new in release 15', 'builder', 'done', 'yes'],
];

/** A person writes a page of work and hands it over. It answers with the task and its page. */
async function handsOver(world, title, text, follows) {
  const { task, page: { key } } = await world.does('ana', 'job.begin', { title, writing: true }), at = () => world.page(key), saw = async () => (await at()).work.task.version;
  const save = async words => world.does('ana', 'page.save', { key, saw: (await at()).version, text: words });
  await save(text); if (follows) await world.does('ana', 'task.change', { task, saw: await saw(), follows, add_boxes: true });
  await world.does('ana', 'task.give', { task, saw: (await at()).version }); return { task, key, saw };
}
/** The handbook page about a sensor that came back, with a page inside, and a yes to both. */
async function handbook(world) {
  for (const [key, title, text] of [[BACK, 'When a sensor comes back', HOW], [BACK + '/a-letter-that-went-well', 'A letter that went well', WENT_WELL]]) { await world.does('ana', 'page.save', { key, title, text }); await world.yes(key); }
}
/** A person changes what a kind has, one thing after the other. */
async function changes(world, at, what) { let saw = (await world.ask('ana', '/v1/kinds')).kinds.find(({ key }) => key === at)?.saw; for (const one of what) ({ saw } = await world.does('ana', 'collection.change', { in: at, saw, what: one })); }
/** Suppliers are a kind, with limits. */
async function kind(world) {
  await world.does('ana', 'kind.make', { name: 'Supplier', say: '' }); const change = (at, what) => changes(world, at, what);
  await change(SUPPLIER, [{ add: { name: 'Delivers', type: 'words' } }, { add: { name: 'Price', type: 'number' } }, { add: { name: 'Days', type: 'number' } }]);
  const has = async name => (await world.ask('ana', '/v1/kinds')).kinds.find(({ key }) => key === SUPPLIER).has.find(one => one.name === name).id;
  await change(SUPPLIER, [{ limits: { property: await has('Days'), min: 0, max: 90 } }, { unit: { property: await has('Days'), unit: 'days' } }, { unit: { property: await has('Price'), unit: 'EUR' } }]);
  await change(SUPPLIERS, [{ gives: { kind: SUPPLIER } }]);
}
const put = (world, name, files) => { const at = `${world.dir}/tmp/${name}`; fs.mkdirSync(at, { recursive: true }); for (const [file, text] of Object.entries(files)) fs.writeFileSync(`${at}/${file}`, text); return at; };
const inDays = n => new Date(Date.now() + n * 864e5).toISOString().slice(0, 10);

// ---- The pictures. `is` makes what is to be seen, and `shows` brings it on the screen, once for each name. ----
const scenes = [
  { is: async w => { await w.begin(); }, shows: { start: async o => { await o.open('/today'); await o.press({ css: 'main a', has: 'Set up this space' }); await o.see('Start admin'); } } },

  { is: async w => { await w.make(); await w.yes(CELLS); await w.does('ana', 'task.assign', { tasks: [{ name: 'inbox', title: 'Sort my inbox', goal: 'File the notes, and link them.', for: 'agents/keeper' }] }); await files(w);
    // Three things more wait: a result, a question, and a page that shall go into the trash.
    const task = (name, title, who, more) => w.does('ana', 'task.assign', { tasks: [{ name, title, goal: title, for: 'agents/' + who, ...more }] }), key = 'notes/releases/what-is-new/release-15', old = 'notes/releases/release-13';
    await task('news', 'Write what is new in release 15', 'builder', { needs_yes: true, gives: [{ key }] }); let { held } = await w.does('builder', 'task.claim', {}); await w.does('builder', 'task.hand_in', { held, done: true, note: 'One line for each change.', artifacts: [{ key, artifact: page('What is new in release 15', 'One list of all boats, dry or wet.\n') }] });
    await handsOver(w, 'Try release 15 in the cold room', 'For one night. Tell me how long the battery lasts.'); ({ held } = await w.does('tester', 'task.claim', {})); await w.does('tester', 'task.ask', { held, questions: [{ text: 'How cold shall the room be?', answers: ['Minus 10', 'Minus 20'] }] });
    await w.yes(old); await w.does('keeper', 'page.trash', { key: old, saw: (await w.newest(old)).version });
  },
    shows: {
      today: async o => { await o.open('/today'); await o.press({ css: 'main a', has: 'Ardent Cells' }); await o.see('13.20', 'main'); },
      history: async o => { await o.world.yes(CELLS); await o.world.does('ana', 'page.set', { key: CELLS, name: 'days', was: '14', now: '21' }); await o.world.yes(CELLS); await o.open('/pages/' + CELLS); await o.press({ css: 'button', is: 'Show or hide the panel' }); await o.press({ css: '[role=tab]', is: 'History' }); await o.see('Newest'); },
    } },

  { is: async w => {
    await w.make(); for (const [title, who, is, yes] of TASKS) {
      const name = title.toLowerCase().replaceAll(' ', '-'), key = 'notes/releases/' + name;
      const { tasks: [task] } = await w.does('ana', 'task.assign', { tasks: [{ name, title, goal: title, for: who === 'ana' ? 'people/ana' : 'agents/' + who, needs_yes: !!yes, ...(yes && { gives: [{ key }] }) }] });
      if (is) { const { held } = await w.does(who, 'task.claim', { task }); if (is === 'done') await w.does(who, 'task.hand_in', { held, done: true, note: title, artifacts: yes ? [{ key, artifact: page('What is new in release 15', 'One list of all boats, dry or wet.\n') }] : [] }); }
    }
  },
    shows: {
      task: async o => { await o.open('/tasks?view=board'); await o.see('In work'); },
      members: async o => { await o.world.join('tom'); await o.open('/people?view=table'); await o.see('Works on'); },
    } },

  { is: async w => { await w.make(); await handbook(w); },
    shows: {
      follow: async o => { await o.open('/pages/' + BACK); await o.see('fewer than 170 words'); await o.until('the page inside', () => o.isThere({ css: 'a', has: 'A letter that went well' })); },
      asks: async o => {
        const { world } = o; o.job = await handsOver(world, 'Sensor 0417 came back', 'North Quay sent it back, with salt in the plug. Write them what we do now.', BACK);
        const { held } = await world.does('keeper', 'task.claim', {}); await world.does('keeper', 'task.ask', { held, questions: [{ text: 'Do they get a new sensor before we have looked at the old one?', answers: ['Yes', 'No, we look first'] }] });
        await o.open('/pages/' + o.job.key); await o.see('before we have looked'); await o.press({ css: '.answering label', is: 'Yes' });
      },
      work: async o => {
        const { world } = o, question = 'Do they get a new sensor before we have looked at the old one?';
        await world.does('ana', 'task.answer', { task: o.job.task, saw: await o.job.saw(), text: '', answers: [{ question, answer: 'Yes' }], drop: false });
        const { held } = await world.does('keeper', 'task.claim', {}), key = o.job.key + '/letter-to-north-quay';
        await world.does('keeper', 'task.hand_in', { held, done: true, note: 'It is longer than the box says.', artifacts: [{ key, artifact: page('Letter to North Quay', LETTER) }], seen: [{ box: 'It says when the new sensor arrives', is: true, saw: 'Within two days' }, { box: 'It has fewer than 170 words', is: false, saw: '184 words' }] });
        await o.open('/pages/' + o.job.key); await o.see('Not true');
      },
    } },

  { is: async w => { await w.make(); await w.yes(QUAY); },
    shows: {
      pages: async o => { await o.open('/pages/' + QUAY); await o.see('Ruth Ellery'); },
      comment: async o => {
        const { world } = o, { version } = await world.page(QUAY); await world.does('ana', 'thread.begin', { key: QUAY, saw: version, text: '@keeper what did we promise them?', mentions: ['agents/keeper'] });
        const { held } = await world.does('keeper', 'task.claim', {}), of = async key => ({ key, version: (await world.newest(key)).version });
        await world.does('keeper', 'question.reply', { held, text: 'If a sensor fails, a new one within two days, free until the end of June. Tom comes for a day. All 60 are there before 15 February.', rests_on: [await of(MEETING), await of(OFFER)] });
        await o.open('/pages/' + QUAY); await o.see('within two days');
      },
      settings: async o => { await o.open('/today'); await o.press({ css: 'button', is: 'Settings' }); await o.press({ css: 'button,a,[role=tab]', is: 'Your computers' }); await o.see('Add a computer'); },
    } },

  { is: async w => {
    await w.make(); w.writeBytes('../what-we-buy.xlsx', book('Parts', [['Part', 'From', 'Price', 'For 60'], ['Battery pack', 'Ardent Cells', 11.4, 684], ['Water sensor', 'Lowfield Sensors', 18.5, 1110], ['Case', 'Kiteline Cases', 6.1, 366], ['Carton', 'Marlow Cartons', .9, 54]]));
    w.as('keeper', 'artifact', 'put', BOOK, '../what-we-buy.xlsx', '--title', 'What we buy'); await w.yes(BOOK);
    for (const [saw, cell, value] of [['1', 'Parts!C2', '13.20'], ['2', 'Parts!D2', '792']]) w.as('keeper', 'artifact', 'edit', BOOK, '--saw', saw, '--cell', cell, '--value', value);
  }, shows: { file: async o => { await o.open('/pages/' + BOOK); await o.see('792'); await o.see('Next change'); } } },

  { is: async w => { await w.make(); const key = 'notes/releases/release-13'; await w.yes(key); await w.does('keeper', 'page.trash', { key, saw: (await w.newest(key)).version }); },
    shows: { trash: async o => { await o.open('/pages/notes/releases/release-13'); await o.see('Yes, to the trash'); } } },

  { is: async w => { await w.make(); await kind(w); },
    shows: {
      kind: async o => { await o.open('/pages/' + CELLS); await o.press({ css: '.prop .value *', has: '14' }); await o.key('a', 'Meta'); await o.type('140'); await o.key('Enter'); await o.see('goes from 0 to 90'); },
      check: async o => { const { world } = o; await changes(world, SUPPLIER, [{ add: { name: 'First order', type: 'date' } }, { add: { name: 'Last order', type: 'date' } }]); const { saw } = (await world.ask('ana', '/v1/kinds')).kinds.find(({ key }) => key === SUPPLIER); await world.does('keeper', 'kind.change', { key: SUPPLIER, saw, what: { check: { words: 'The last order comes after the first.', holds: 'Last order > First order' } } }); await o.open('/pages/' + SUPPLIER); await o.see('Yes, check this'); },
    } },

  { is: async w => { await w.make(); await w.yes(CELLS); await costs(w, 'Add up what a sensor costs us', '11.40', '11.40', '36.90', '36.90'); await w.yes(COST); w.write('Suppliers/Ardent Cells.md', w.read('Suppliers/Ardent Cells.md').replace('price: 11.40', 'price: 13.20')); w.sync(); },
    shows: {
      stale: async o => { await o.open('/pages/' + COST); await o.see('Out of date'); },
      graph: async o => { await o.open('/graph'); await o.see(' things, '); await W(2500); },
    } },

  { is: async w => {
    await w.make(); await w.yes(RELEASE); await w.does('ana', 'steps.read', { key: RELEASE }); await w.does('ana', 'steps.decide', { key: RELEASE, saw: (await w.newest(RELEASE)).version, what: 'approve' });
    w.run_ = await w.does('ana', 'run.follow', { key: RELEASE, line: 'Release 15' });
    for (const [who, title, key, text] of [['builder', 'Release 15 put together', 'notes/releases/release-15', 'One list of all boats.\n'], ['tester', 'Release 15 tried', 'notes/releases/release-15-tried', 'All four checks pass.\n'], ['builder', 'What is new in release 15', 'notes/releases/what-is-new/release-15', 'One list of all boats, dry or wet.\n']]) {
      const { held } = await w.does(who, 'task.claim', {}); await w.does(who, 'task.hand_in', { held, done: true, note: title, artifacts: [{ key, artifact: page(title, text) }] });
    } },
    shows: { 'repeated-work': async o => { await o.open('/pages/' + (o.world.run_.page?.key ?? o.world.run_.scope)); await o.see('Yes, sign it'); } } },

  { is: async w => {
    await w.make(); w.run(['mandate', 'suggest', put(w, 'small-moves-of-a-price', { 'mandate.toml': `covers = { scope = "${SUPPLIERS}", from = ["agents/keeper"] }\nover_people = true\nper_day = 20\nuntil = ${inDays(180)}\n\n[[check]]\nrule = "moves-at-most"\npercent = 20\n`, 'README.md': '# Small moves of a price\n\nA part costs a little more or less each month, and nobody has to look at that. A large move is another thing: ask first.\n' })], undefined, { FACTKEEP_AGENT: 'agents/admin' });
    await w.yes('mandates/small-moves-of-a-price');
  }, shows: { mandates: async o => { await o.open('/pages/mandates/small-moves-of-a-price'); await o.see('Changes a day'); } } },

  { is: async w => { await w.make(); },
    shows: { brief: async o => {
      const { world } = o; await world.does('ana', 'brief.ask', { text: 'What do we tell a customer whose sensor is silent?', place: 'notes/processes' }); const { held } = await world.does('keeper', 'task.claim', {});
      await world.does('keeper', 'brief.suggest', { held, note: '', pages: [{ key: 'notes/processes/a-silent-sensor', title: 'A silent sensor', about: 'What to look at first, step by step' }, { key: 'notes/processes/what-we-replace', title: 'What we replace', about: 'What is free, and until when' }] });
      await o.open('/today'); await o.press({ css: 'main a,main button', has: 'silent' }); await o.see('Write these 2');
    } } },

  { is: async w => {
    await w.make(); const agent = 'agents/buyer', as = { FACTKEEP_AGENT: agent }, admin = { FACTKEEP_AGENT: 'agents/admin' }, bundle = 'plugins/dsh';
    w.run(['artifact', 'put', bundle, put(w, 'dsh', { 'plugin.toml': fs.readFileSync(import.meta.dirname + '/box/plugin.toml', 'utf8'), 'lock.json': '{}\n' })], undefined, admin); await w.yes(bundle);
    w.run(['artifact', 'put', agent, put(w, 'buyer', { 'AGENTS.md': '# buyer\n\n## Role\n\nI look after our suppliers: what each part costs, and how long it takes.\n', 'agent.toml': `runs = "${bundle}"\n` }), '--title', 'buyer'], undefined, admin); await w.yes(agent);
    // Its computer was there once and is silent now. No runner starts for a picture: one ends programs of this computer.
    w.run(['login', '--as', agent]); w.run(['find', 'battery'], undefined, as);
    await w.does('ana', 'message.write', { agent, says: { words: { text: 'Which of our parts takes the longest? Name the page of each number.' } } });
  }, shows: { deepagent: async o => { await o.open('/agents/buyer'); await o.see('Which of our parts'); } } },
];

// ---- What is asked ----
const names = scenes.flatMap(({ shows }) => Object.keys(shows)), only = arg('only')?.split(',') ?? names, unknown = only.filter(name => !names.includes(name));
if (unknown.length) { console.error(`no picture is called ${unknown.join(', ')}. There are ${names.join(', ')}.`); process.exit(2); }
for (const d of [work, to]) fs.mkdirSync(d, { recursive: true });

// ---- A Chrome of its own, with an empty profile. It reaches nothing but this computer. ----
let world; const profile = path.resolve(work, 'profile'); fs.rmSync(profile, { recursive: true, force: true });
const chrome = spawn(process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', ['--headless=new', '--remote-debugging-port=' + CDP, '--user-data-dir=' + profile, '--hide-scrollbars', '--no-first-run', '--no-default-browser-check', '--use-mock-keychain', '--disable-sync', '--disable-extensions', '--disable-component-update', '--disable-background-networking', '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1', 'about:blank'], { stdio: 'ignore' });
process.on('exit', () => { world?.stop(); chrome.kill(); }); process.on('SIGINT', () => process.exit(130));
const ws = new WebSocket((await until('a browser', async () => (await (await fetch(`http://127.0.0.1:${CDP}/json`)).json()).find(x => x.type === 'page'))).webSocketDebuggerUrl); await new Promise(go => ws.onopen = go);
let n = 0; const waits = {}, on = {}, wrong = [];
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id) { waits[m.id]?.(m); delete waits[m.id]; } else on[m.method]?.(m.params); };
const send = (method, params = {}) => new Promise((ok, no) => { const stop = setTimeout(() => no(Error(method + ': no answer')), 30000); waits[++n] = m => clearTimeout(stop) || m.error ? no(Error(method + ': ' + m.error.message)) : ok(m.result); ws.send(J({ id: n, method, params })); });
on['Runtime.exceptionThrown'] = p => wrong.push(p.exceptionDetails.exception?.description ?? p.exceptionDetails.text);
// A page with words that are not sent asks before it goes.
on['Page.javascriptDialogOpening'] = () => send('Page.handleJavaScriptDialog', { accept: true });
for (const d of ['Page', 'Runtime', 'Network']) await send(d + '.enable');
await send('Emulation.setDeviceMetricsOverride', { width: WIDE, height: HIGH, deviceScaleFactor: 1, mobile: false });
await send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }, { name: 'prefers-reduced-motion', value: 'reduce' }] });
await send('Emulation.setFocusEmulationEnabled', { enabled: true });
if (web) {
  // The screens of a worktree take the place of those in the program: each built file, and in a page the names of the first two.
  const TYPE = { js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml', woff2: 'font/woff2', json: 'application/json' }, first = JSON.parse(fs.readFileSync(web + '/manifest.json', 'utf8'))['app/main.tsx'];
  on['Fetch.requestPaused'] = async ({ requestId, request, responseStatusCode, responseHeaders }) => {
    const gives = (code, headers, body) => send('Fetch.fulfillRequest', { requestId, responseCode: code, responseHeaders: headers, body: Buffer.from(body).toString('base64') }), name = path.basename(new URL(request.url).pathname);
    if (!responseStatusCode) return fs.existsSync(path.join(web, name)) ? gives(200, [{ name: 'content-type', value: TYPE[name.split('.').pop()] ?? 'application/octet-stream' }], fs.readFileSync(path.join(web, name))) : send('Fetch.continueRequest', { requestId });
    if (responseStatusCode >= 300 && responseStatusCode < 400) return send('Fetch.continueRequest', { requestId });
    const { body, base64Encoded } = await send('Fetch.getResponseBody', { requestId }), html = Buffer.from(body, base64Encoded ? 'base64' : 'utf8').toString();
    await gives(responseStatusCode, responseHeaders.filter(h => !/^content-(length|encoding)$/i.test(h.name)), html.replace(/\/built\/main-[\w-]+\.js/g, '/built/' + first.file).replace(/\/built\/main-[\w-]+\.css/g, '/built/' + (first.css?.[0] ?? '')));
  };
  await send('Fetch.enable', { patterns: [{ urlPattern: '*/built/*', requestStage: 'Request' }, { urlPattern: '*', resourceType: 'Document', requestStage: 'Response' }] });
}

// ---- What a person does. A thing is found by its words: { css, is, has }. ----
const LIB = `const seen=e=>e.getClientRects().length>0,find=t=>[...document.querySelectorAll(t.css)].filter(seen).find(e=>(!t.is||e.textContent.trim()===t.is||e.getAttribute('aria-label')===t.is)&&(!t.has||e.textContent.includes(t.has)))||null;`;
async function fr(body) { const got = await send('Runtime.evaluate', { expression: `(async()=>{${LIB}${body}})()`, returnByValue: true, awaitPromise: true }); if (got.exceptionDetails) throw Error(got.exceptionDetails.exception?.description ?? got.exceptionDetails.text); return got.result.value; }
const isThere = t => fr(`return !!find(${J(t)})`), see = (words, css = 'body') => until('to read ' + words, () => fr(`return [...document.querySelectorAll(${J(css)})].some(e=>e.innerText.includes(${J(words)}))`), 9000);
async function press(t) {
  await until('to see ' + J(t), () => isThere(t), 9000); await W(200);
  const [x, y] = await fr(`const e=find(${J(t)}),r=e.getBoundingClientRect();if(r.top<0||r.bottom>innerHeight)e.scrollIntoView({block:'center'});const b=e.getBoundingClientRect();return [b.left+Math.min(b.width/2,80),b.top+Math.min(b.height/2,60)]`);
  for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', clickCount: type === 'mouseMoved' ? 0 : 1 }); await W(500);
}
async function type(words) { for (const c of words) await send('Input.dispatchKeyEvent', { type: 'char', text: c }); await W(100); }
async function key(k, held) { for (const type of ['keyDown', 'keyUp']) await send('Input.dispatchKeyEvent', { type, key: k, code: k.length === 1 ? 'Key' + k.toUpperCase() : k, windowsVirtualKeyCode: k === 'Enter' ? 13 : k === 'Escape' ? 27 : k.toUpperCase().charCodeAt(0), modifiers: held ? 4 : 0, ...(held && type === 'keyDown' && { commands: ['selectAll'] }), ...(type === 'keyDown' && k === 'Enter' && { text: '\r' }) }); await W(300); }
async function open(where) { await send('Page.navigate', { url: `http://127.0.0.1:${SERVER}${where}` }); await W(300); await until('the page', () => fr(`return document.readyState==='complete'&&document.body.innerText.trim().length>40`)); await W(600); }
async function signIn() {
  const answer = await fetch(`http://127.0.0.1:${SERVER}/sign-in`, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', origin: `http://127.0.0.1:${SERVER}` }, body: new URLSearchParams({ to: '/', key: world.keys.ana }), redirect: 'manual' });
  await send('Network.clearBrowserCookies'); for (const line of answer.headers.getSetCookie()) { const [pair] = line.split(';'), at = pair.indexOf('='); await send('Network.setCookie', { url: `http://127.0.0.1:${SERVER}/`, name: pair.slice(0, at), value: pair.slice(at + 1), httpOnly: true }); }
}
/** No mouse on a line, no small message over the text, and nothing that still comes. */
async function take(name) {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 }); await until('the small message to go', () => fr(`return !document.querySelector('.toast p')`), 15000); await W(700);
  fs.writeFileSync(path.join(work, name + '-whole.png'), Buffer.from((await send('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
  // Without a loss, only packed better.
  if (spawnSync('ffmpeg', ['-y', '-v', 'error', '-i', path.join(work, name + '-whole.png'), '-compression_level', '100', '-pred', 'mixed', '-pix_fmt', 'rgb24', path.join(to, name + '.png')]).status) fs.copyFileSync(path.join(work, name + '-whole.png'), path.join(to, name + '.png'));
}

let bad = 0;
for (const { is, shows } of scenes) {
  const mine = Object.keys(shows); if (!mine.some(name => only.includes(name))) continue;
  world = new World({ dir: path.resolve(work, 'run'), program: path.resolve(program), port: SERVER });
  const o = { world, open, see, press, type, key, isThere, until };
  try { await is(world); await signIn(); } catch (e) { bad++; console.log('FAILED before', mine.join(', '), e.message.slice(0, 600)); world.stop(); await W(300); continue; }
  // The pictures of one scene come one after the other, because each may need what the one before has done.
  for (const name of mine) try { await shows[name](o); if (only.includes(name)) { await take(name); console.log('made', name); } } catch (e) { bad++; console.log('FAILED', name, e.message.slice(0, 600)); await send('Page.captureScreenshot', { format: 'png' }).then(({ data }) => fs.writeFileSync(path.join(work, name + '-failed.png'), Buffer.from(data, 'base64'))); break; }
  world.stop(); await until('the server to end', () => world.ended);
}
if (wrong.length) console.log('errors in the page:', [...new Set(wrong)].slice(0, 5));
process.exit(bad ? 1 : 0);
