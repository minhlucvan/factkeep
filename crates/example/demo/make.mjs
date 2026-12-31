// Makes the demo space: Larkmoor Seeds, an invented company, on a new server of this computer.
//
//   node crates/example/demo/make.mjs PROGRAM FOLDER [PORT]
//
// It goes through the same doors as everybody, and a script plays the agents: no model is asked. Afterwards it reads the
// space again and stops with an error if two pages are called the same, a page is empty, or something does not wait that
// should. FOLDER gets `server`, which `PROGRAM server run` takes, and `keys.json`, one key for each name.
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

import { AGENTS, HOW_WE_WORK, LETTER, NEW_AGENT, ORDER, PAGES, PEOPLE, PRICES, REPORT, SIGNS, SUPPLIERS, TASKS, VARIETIES } from './company.mjs';

const [program, folder, port = '4790'] = process.argv.slice(2);
if (!program || !folder) throw Error('node crates/example/demo/make.mjs PROGRAM FOLDER [PORT]');
if (fs.existsSync(folder)) throw Error(`${folder} is there already: name a new folder`);
fs.mkdirSync(folder, { recursive: true });
const at = `http://127.0.0.1:${port}`;
const keys = {};
const ME = 'people/ana';

const inDays = many => new Date(Date.now() + many * 86400e3).toISOString().slice(0, 10);
/** The week of the year as a calendar counts it. */
function week(more) {
  const day = new Date(Date.now() + more * 7 * 86400e3);
  day.setUTCDate(day.getUTCDate() + 4 - (day.getUTCDay() || 7));
  return Math.ceil(((day - Date.UTC(day.getUTCFullYear(), 0, 1)) / 86400e3 + 1) / 7);
}
const dated = text => text.replace(/\{(in|week|no) (-?\d+)\}/g, (_, what, many) => what === 'in' ? inDays(+many) : (what === 'week' ? 'week-' : '') + week(+many));
const slug = name => name.toLowerCase().replaceAll(' ', '-');
const page = (title, text) => ({ _artifact: { title, body: { markdown: dated(text) } } });

async function ask(who, where, body) {
  const headers = { authorization: `Bearer ${keys[who]}`, 'x-factkeep-instance': `demo-${slug(who.replace('/', '-'))}`, ...(body && { 'content-type': 'application/json' }) };
  const got = await fetch(at + where, { method: body ? 'POST' : 'GET', headers, ...(body && { body: JSON.stringify(body) }) });
  const said = await got.text();
  if (!got.ok) throw Error(`${who} ${where} ${JSON.stringify(body)?.slice(0, 300) ?? ''}: ${got.status} ${said.slice(0, 600)}`);
  return said ? JSON.parse(said) : null;
}
const act = (who, name, body) => ask(who, `/v1/do/${name}`, body);
const push = (who, artifacts, more = {}) => ask(who, '/v1/team/push', { artifacts, ...more });
const yes = (key, saw = 1, who = ME) => act(who, 'page.decide', { key, saw, act: 'approve' });

/** A page with files, such as the handbook of an agent or a mandate. */
async function files(who, title, texts) {
  const all = {};
  for (const [name, text] of Object.entries(texts)) {
    const sha256 = createHash('sha256').update(text).digest('hex');
    const got = await fetch(`${at}/v1/files/${sha256}`, { method: 'PUT', headers: { authorization: `Bearer ${keys[who]}` }, body: text });
    if (!got.ok) throw Error(`a file of ${title}: ${got.status}`);
    all[name] = { sha256, size: Buffer.byteLength(text) };
  }
  return { _artifact: { title, body: { folder: all } } };
}

async function begin() {
  const server = spawn(program, ['server', 'new', path.join(folder, 'server'), '--listen', `127.0.0.1:${port}`]);
  let said = '', ended = false;
  for (const out of [server.stdout, server.stderr]) out.on('data', data => said += data);
  server.on('exit', () => ended = true);
  let code;
  for (let tries = 0; !code; tries++) {
    if (ended || tries > 200) throw Error(`the server does not begin: ${said}`);
    await new Promise(go => setTimeout(go, 50));
    code = /\/begin#(\S+)/.exec(said)?.[1];
  }
  const made = await fetch(`${at}/begin`, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', origin: at }, body: new URLSearchParams({ code, name: PEOPLE[0].name, space: 'Larkmoor Seeds' }) });
  keys[ME] = /fk_[\w-]+/.exec(await made.text())?.[0];
  if (!keys[ME]) throw Error(`no space was made: ${made.status}`);
  return server;
}

async function team() {
  const key = async (name, role) => keys[name] = (/fk_[\w-]+/.exec(JSON.stringify(await act(ME, 'key.add', { name, role }))))[0];
  for (const { name, role } of PEOPLE.slice(1)) await key(`people/${slug(name)}`, role);
  const seat = 'place = "writes"\nwindow = true\n';
  for (const [name, text] of Object.entries(AGENTS)) {
    await push(ME, [{ key: `agents/${name}`, artifact: await files(ME, name, { 'AGENTS.md': text, 'agent.toml': seat }) }]);
    await yes(`agents/${name}`);
    await key(`agents/${name}`, 'work');
    await act(ME, 'member.place', { agent: `agents/${name}`, stands: 'team' });
  }
}

/** What a kind has, and the folder whose pages are of it. */
async function kinds() {
  const beside = (place, json) => ({ key: `${place}/collection.views`, artifact: { _artifact: { title: 'Views', body: { json: { format: 2, ...json } } } } });
  const choices = (...words) => words.map(word => ({ id: slug(word), word }));
  const variety = [
    { id: 'sort', name: 'Sort', field: 'sort', type: 'choice', choices: choices(...new Set(VARIETIES.map(one => one[1]))) },
    { id: 'state', name: 'State', field: 'state', type: 'status', choices: choices('Trial', 'For sale', 'Gone') },
    { id: 'stock', name: 'Grams left', field: 'stock', type: 'number', unit: 'g', min: 0 },
    { id: 'germination', name: 'Germination in %', field: 'germination', type: 'number', unit: '%', min: 0, max: 100 },
    { id: 'supplier', name: 'Supplier', field: 'supplier', type: 'page', to: { key: 'types/supplier' }, other_side: 'Varieties' },
    { id: 'sow', name: 'Sow', field: 'sow', type: 'words' },
  ];
  const supplier = [
    { id: 'town', name: 'Town', field: 'town', type: 'words' },
    { id: 'days', name: 'Days until it comes', field: 'days', type: 'number', min: 0 },
  ];
  await push(ME, [
    { key: 'types/variety', artifact: page('Variety', '---\nicon: leaf\ncolor: green\n---\n\nSomething that we sell or test.\n') },
    { key: 'types/supplier', artifact: page('Supplier', '---\nicon: truck\ncolor: orange\n---\n\nWhoever we buy seed from.\n') },
    beside('types/variety', { properties: variety }),
    beside('types/supplier', { properties: supplier }),
    { key: 'varieties', artifact: page('Varieties', '---\nicon: leaf\ncolor: green\n---\n\nWhat we sell or test, with what is left in the cold room.\n') },
    { key: 'suppliers', artifact: page('Suppliers', '---\nicon: truck\ncolor: orange\n---\n\nWho we buy seed from, and how long it takes.\n') },
    beside('varieties', { gives: { type: { key: 'types/variety' } }, views: [
      { id: 'all', name: 'All', layout: 'table' },
      { id: 'states', name: 'By state', layout: 'board', by: 'state' },
      { id: 'low', name: 'Less than 150 g', layout: 'table', only: { all: [{ property: 'stock', test: 'under', value: '150' }, { property: 'state', test: 'is', value: 'For sale' }] } },
    ] }),
    ...Object.entries({ suppliers: 'supplier', projects: 'project', decisions: 'decision', meetings: 'meeting' }).map(([place, kind]) => beside(place, { gives: { type: { key: `types/${kind}` } } })),
  ]);
}

async function pages() {
  await act(ME, 'page.save', { key: 'handbook/how-we-work', saw: 1, text: HOW_WE_WORK.replace(/^# .*\n+/, '') });
  await yes('handbook/how-we-work', 2);
  const suppliers = SUPPLIERS.map(([name, town, days, words]) => ({ key: `suppliers/${slug(name)}`, artifact: page(name, `---\nicon: truck\ncolor: orange\ntown: ${town}\ndays: ${days}\n---\n\n${words}\n`) }));
  const varieties = VARIETIES.map(([name, sort, state, stock, germination, supplier, sow, words]) => ({ key: `varieties/${slug(name)}`,
    artifact: page(name, `---\nicon: ${SIGNS[sort]}\nsort: ${sort}\nstate: ${state}\nstock: ${stock}\ngermination: ${germination}\nsupplier: "[[suppliers/${slug(supplier)}]]"\nsow: ${sow}\n---\n\n${words}\n`) }));
  const all = [...PAGES.map(([key, title, text]) => ({ key: dated(key), artifact: page(dated(title), text) })), ...suppliers, ...varieties];
  await push(ME, all);
  // They have been read long ago. So only what is new waits in Today.
  for (const { key } of [{ key: 'varieties' }, { key: 'suppliers' }, ...all]) await yes(key);
  // The first thing at the side is the page that says where one is.
  const { places } = await ask(ME, '/v1/pages?limit=200');
  await act(ME, 'collection.change', { what: { put: { page: places.find(one => one.key === 'welcome').page.id } } });
}

/** Two views: what is low, kept for Ana alone as well, and a seed map in HTML that Ana trusts. */
async function views() {
  const low = 'view = 1\ntitle = "What is low"\n\n' +
    '[read.low]\nkind = "variety"\nonly = [{ property = "Grams left", test = "under", value = "150" }]\nsort = { property = "Grams left" }\nfields = ["title", "Grams left", "State"]\n\n' +
    '[[show]]\nlook = "table"\nrows = "low"\n';
  await act(ME, 'view.save', { view: 'views/low-list', file: low, words: '# What is low\n\nThe varieties with less than 150 g left in the cold room.\n' });
  await act(ME, 'view.approve', { view: 'views/low-list', version: 1 });
  // Ana keeps a copy of the list on her own desk. Ines still sees the one for all.
  await act(ME, 'view.save', { view: 'views/low-list', file: low.replace('title = "What is low"', 'title = "My low list"'), words: '# My low list\n\nMy own shortlist.\n', only_for_me: true });

  const html = [
    '<!doctype html>',
    '<html lang="en">',
    '<head>',
    '  <meta charset="utf-8">',
    '  <meta name="viewport" content="width=device-width, initial-scale=1">',
    '  <title>Where our seeds grow</title>',
    '  <link rel="stylesheet" href="style.css">',
    '</head>',
    '<body>',
    '  <h1>Where our seeds grow</h1>',
    '  <p id="status" role="status">Reading the varieties…</p>',
    '  <ul id="seeds"></ul>',
    '  <script type="module" src="app.js"></script>',
    '</body>',
    '</html>',
    '',
  ].join('\n');
  const style = [
    'body { font: 16px/1.4 system-ui, sans-serif; margin: 1rem; color: #223; background: #fff; }',
    'h1 { font-size: 1.25rem; }',
    '#status { color: #555; }',
    'ul { list-style: none; padding: 0; display: grid; gap: .5rem; grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr)); }',
    'li { border: 1px solid #ccc; border-radius: .4rem; padding: .5rem .7rem; }',
    '',
  ].join('\n');
  const lib = [
    '/** Tiny local library: read the cells of a row and draw one item for each variety. */',
    'export const cellText = (cell) => {',
    '  const words = cell?.words ?? [];',
    '  return words.length ? words.join(", ") : (cell?.why ?? "");',
    '};',
    '',
    'export function seedItems(read) {',
    '  return (read.rows ?? []).map((row) => {',
    '    const li = document.createElement("li");',
    '    const label = (read.fields ?? [])',
    '      .map((field, at) => `${field.name}: ${cellText(row.cells?.[at] ?? {})}`)',
    '      .join(" · ");',
    '    li.textContent = label;',
    '    return li;',
    '  });',
    '}',
    '',
  ].join('\n');
  const app = [
    'import { seedItems } from "./lib.js";',
    '',
    'const list = document.querySelector("#seeds");',
    'const status = document.querySelector("#status");',
    '',
    'function draw(read) {',
    '  list.replaceChildren(...seedItems(read));',
    '  status.textContent = `${read.rows.length} varieties`;',
    '}',
    '',
    'async function refresh() {',
    '  try {',
    '    draw(await factkeep.read("varieties"));',
    '  } catch (error) {',
    '    status.textContent = "The varieties cannot be read now.";',
    '  }',
    '}',
    '',
    'await refresh();',
    'factkeep.on("varieties", refresh);',
    '',
  ].join('\n');
  const toml = [
    'view = 1',
    'title = "Where our seeds grow"',
    '',
    '[read.varieties]',
    'kind = "variety"',
    'fields = ["title", "Sort", "Grams left"]',
    'sort = { property = "Grams left" }',
    '',
    '[[show]]',
    'look = "html"',
    'file = "index.html"',
    '',
  ].join('\n');
  const readme = '# Where our seeds grow\n\nThe varieties in the cold room, drawn by the view\'s own library. It reads the title, sort and grams left of all varieties.\n';
  await push(ME, [{ key: 'views/seed-map', artifact: await files(ME, 'Where our seeds grow', { 'view.toml': toml, 'README.md': readme, 'index.html': html, 'style.css': style, 'lib.js': lib, 'app.js': app }) }]);
  await act(ME, 'view.approve', { view: 'views/seed-map', version: 1 });
  await act(ME, 'trust.set', { key: 'views/seed-map', version: 1, for: 'everybody', trusted: true });
}

/** Work that follows the page of the weekly report. It waits for the signature of Ana. */
async function report() {
  const key = 'handbook/weekly-report';
  await act(ME, 'steps.read', { key });
  await act(ME, 'steps.decide', { key, saw: 1, what: 'approve' });
  const { tasks } = await act(ME, 'run.follow', { key, line: `Week ${week(0)}`, list: 'reports/in-the-making' });
  const does = async (agent, task, artifacts, note) => push(agent, artifacts, { held: (await act(agent, 'task.claim', { task })).held, done: true, note });
  await does('agents/reporter', tasks['step-1'], [{ key: `reports/week-${week(0)}`, artifact: page(`Week ${week(0)}`, REPORT) }], 'All twelve tests are in it.');
  await does('agents/stock', tasks['step-2'], [], 'Each number is the one of its page.');
}

/** Small moves of a price count at once, and a large one waits. */
async function mandate() {
  const terms = `covers = { scope = "purchase-prices", from = ["agents/reporter"] }\nover_people = true\nuntil = ${inDays(90)}\n\n[[check]]\nrule = "moves-at-most"\npercent = 20\n`;
  const why = '# New prices from suppliers\n\nA kilo costs a little more or less each month, and nobody has to look at that. A large move is another thing: ask first.\n';
  const facts = (saw, which) => PRICES.map(one => ({ key: `purchase-prices/${slug(one[0])}`, ...(saw && { saw }), set: { value: one[which], text: `What a kilo of ${one[0]} costs us, in EUR`, kind: 'asserted' } }));
  await push('agents/reporter', [], { facts: facts(0, 1) });
  for (const { key } of facts(0, 1)) await yes(key);
  await push('agents/reporter', [{ key: 'mandates/purchase-prices', artifact: await files('agents/reporter', 'New prices from suppliers', { 'mandate.toml': terms, 'README.md': why }) }]);
  await yes('mandates/purchase-prices');
  await push('agents/reporter', [], { facts: facts(1, 2) });
}

async function project() {
  const project = 'projects/spring-catalogue';
  for (const [name, title, goal, whom, days, is] of TASKS) {
    const made = await act(ME, 'task.assign', { tasks: [{ name, title, goal, for: whom, until: inDays(days), page: project }] });
    const task = JSON.stringify(made).match(/sys\/tasks\/[^"]+/)[0];
    if (is === 'to_do') continue;
    await act(whom, 'task.move', { task, saw: 1, to: is, note: is === 'done' ? '0.94 EUR for each. The page of the meeting has the offer.' : '' });
  }
}

/** What waits for Ana in Today, each for another reason. */
async function today() {
  // A new agent, which nobody let in yet.
  const [name, text] = NEW_AGENT;
  await push('agents/stock', [{ key: `agents/${name}`, artifact: await files('agents/stock', name, { 'AGENTS.md': text, 'agent.toml': 'place = "writes"\nwindow = true\n' }) }]);

  // The draft of a letter.
  const letter = 'newsletter/seed-that-sleeps';
  await act('people/ruta', 'task.assign', { tasks: [{ name: 'letter', title: 'Write the next newsletter', goal: 'One story, one variety, one thing to do. No price.', for: 'agents/penna', gives: [{ key: letter }], needs_yes: true }] });
  const claimed = await act('agents/penna', 'task.claim', {});
  await push('agents/penna', [{ key: letter, artifact: page('Seed that sleeps', LETTER) }], { held: claimed.held, done: true, note: 'The story is the one from summer.' });

  // Other words for a page of the handbook.
  const test = 'handbook/germination-test';
  await act('agents/reporter', 'page.save', { key: test, saw: 1, edits: [{ old: '4. Count on day 7 and on day 14.', new: '4. Count on day 7 and on day 14. Carrots also on day 21.' }] });

  // A question of an agent about its work.
  await act(ME, 'task.assign', { tasks: [{ name: 'sowing', title: 'Say what is sown in March', goal: 'One list for the first page of the catalogue, out of the varieties.', for: 'agents/stock', page: 'projects/spring-catalogue' }] });
  const { held } = await act('agents/stock', 'task.claim', {});
  await act('agents/stock', 'task.ask', { held, question: 'Evening Ember is still on trial. Do I put it into the list, or leave it out?' });

  // A page whose ground moved after the yes.
  const [key, title, order] = ORDER, rests = ['little-gem', 'red-kuri', 'blue-lake'].map(one => ({ key: `varieties/${one}`, version: 1 }));
  const fact = { value: page(title, order), kind: 'asserted', status: 'supported', rests_on: rests };
  await ask('people/ruta', '/v1/store/commit', { expected: [{ key, version: null }], writes: [{ key, fact }] });
  await yes(key);
  await act('people/ines', 'page.set', { key: 'varieties/red-kuri', name: 'stock', was: '310', now: '140' });
}

async function comments() {
  const passage = quote => ({ passage: { quote, before: '', after: '' } });
  const krim = await act('people/ruta', 'thread.begin', { key: 'varieties/black-krim', saw: 1, mentions: ['agents/stock'], text: 'Is 340 g enough for the catalogue?' });
  const asked = await act('agents/stock', 'task.claim', {});
  await act('agents/stock', 'question.reply', { held: asked.held, text: 'Yes. Each variety needs 100 g, and we have 340 g.', rests_on: [{ key: 'varieties/black-krim', version: 1 }] });
  await act('people/ruta', 'thread.reply', { thread: krim.thread, text: 'Good, then it gets the first page.' });
  await act('people/ines', 'thread.begin', { key: 'projects/spring-catalogue', saw: 1, at: passage('32 pages'), mentions: [ME], text: 'Can we have two more pages for the squashes?' });
}

/** Reads the space again, and names what a person would trip over. */
async function check() {
  const wrong = [];
  const below = async place => {
    let all = [], cursor = '';
    do {
      const got = await ask(ME, `/v1/pages?limit=200${place && `&in=${place}`}${cursor && `&cursor=${encodeURIComponent(cursor)}`}`);
      all = all.concat(got.places); cursor = got.cursor ?? '';
    } while (cursor);
    const names = all.map(one => one.page?.title ?? one.key.split('/').at(-1));
    names.filter((name, nth) => names.indexOf(name) !== nth).forEach(name => wrong.push(`“${name}” stands twice in ${place || 'the space'}`));
    for (const one of all) {
      if (!one.page && !['agents', 'types', 'handbook', 'policies', 'mandates', 'views'].includes(one.key)) wrong.push(`${one.key} has no title of its own`);
      if (/\.\w{2,4}$|^[a-z0-9-]+$/.test(one.page?.title ?? '') && !one.key.startsWith('agents/')) wrong.push(`${one.key} is called like a file: ${one.page.title}`);
      // An agent and a mandate are files, and the app itself draws the page of a work.
      if (one.page && !/^(agents|mandates|reports\/in-the-making\/[^/]+|views)(\/|$)/.test(one.key)) {
        const text = (await ask(ME, `/v1/page?key=${one.key}`)).text?.markdown ?? '';
        if (!text.replace(/^---\n[^]*?\n---\n/, '').trim()) wrong.push(`${one.key} is empty`);
      }
      if (one.below) all = all.concat(await below(one.key));
    }
    return all;
  };
  const all = await below('');
  if (all.some(one => one.key.split('/')[0] === 'how-we-work')) wrong.push('a second handbook stands beside the one of the company');
  const day = await ask(ME, '/v1/today');
  const waits = day.yes.total + day.own.total + day.mine.total + day.stopped.total + day.questions.total + day.mentions_total;
  const reasons = [...day.stopped.list, ...day.yes.list].map(one => one.kind);
  for (const kind of ['stopped', 'agent', 'result', 'page']) if (!reasons.includes(kind)) wrong.push(`nothing of the kind “${kind}” waits in Today`);
  if (!day.mine.total || !day.questions.total || !day.mentions_total) wrong.push('no work, no question or no comment waits in Today');
  // The trusted view runs, and names no address. Ana's personal copy is hers alone.
  const trust = await ask(ME, '/v1/trust/script?key=views/seed-map&version=1');
  if (!trust.runs) wrong.push('the trusted view does not run for Ana');
  if ((trust.may_reach ?? []).length) wrong.push('the trusted view names an address');
  const map = await ask(ME, '/v1/ask/view', { view: 'views/seed-map' });
  if (!(map.show ?? []).some(one => one.look === 'html')) wrong.push('the seed map does not show as HTML');
  const mine = await ask(ME, '/v1/ask/view', { view: 'views/low-list' });
  if (mine.title !== 'My low list' || !mine.yours) wrong.push('Ana does not see her own low list');
  const theirs = await ask('people/ines', '/v1/ask/view', { view: 'views/low-list' });
  if (theirs.title !== 'What is low' || theirs.yours) wrong.push('Ines sees a low list that is not hers');
  if (wrong.length) throw Error(`the demo is not tidy:\n  ${wrong.join('\n  ')}`);
  return `Larkmoor Seeds is in ${folder}: ${all.length} pages, and ${waits} things wait for ${PEOPLE[0].name}. Now: ${program} server run ${path.join(folder, 'server')}`;
}

const server = await begin();
try {
  for (const part of [team, kinds, pages, views, report, mandate, project, today, comments]) await part();
  fs.writeFileSync(path.join(folder, 'keys.json'), JSON.stringify(keys, null, 2), { mode: 0o600 });
  console.log(await check());
} finally {
  const ended = new Promise(go => server.on('exit', go));
  server.kill();
  await ended;
}
