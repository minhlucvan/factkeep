// The films of the README, one job each, as in SCRIPT.md. All of them happen in the invented vault in companies/fernhill.mjs. What an
// agent does is written here, because no model is there to find the words, and it goes to the server with the login of that agent.
import fs from 'node:fs';

import { box } from './box.mjs';
import { book } from './book.mjs';

const NOTE = 'An invented company. A script plays the agents. The program is real.';
export const page = (title, markdown) => ({ _artifact: { title, body: { markdown } } });

const CELLS = 'notes/suppliers/ardent-cells', RELEASE = 'notes/processes/how-we-release', NEWS = 'notes/releases/what-is-new';
/** The newest text of a page with other words in it, as an agent hands it in. */
async function changed(world, key, was, now) {
  const { version, text } = await world.page(key); if (!text.markdown.includes(was)) throw Error(`${key} does not say ${was}`);
  return { key, saw: version, artifact: page(text.title, text.markdown.replace(was, now)) };
}
/** Where each note of the inbox belongs, and the page that gets a link to it. */
const FILED = [
  ['Gull Point rang', 'customers', 'customers/gull-point-sailing-school'], ['Letter from the battery people', 'suppliers', 'suppliers/ardent-cells'],
  ['Yellow', 'products', 'products/bilge-sensor'], ['Sensor 0417 came back', 'customers', 'customers/north-quay-marina'], ['Boat show', 'meetings', 'home'],
];
const place = name => name.toLowerCase().replaceAll(' ', '-');
/** The agent keeper files the inbox. The one page that a person approved waits for a yes again, because its price changed. */
export async function files(world) {
  const { held } = await world.does('keeper', 'task.claim', {}), artifacts = [];
  for (const [name, to] of FILED) world.as('keeper', 'mv', 'notes/inbox/' + place(name), `notes/${to}/${place(name)}`);
  for (const [name, , at] of FILED) {
    const key = 'notes/' + at, { version, text } = await world.page(key), now = key === CELLS ? text.markdown.replace('price: 11.40', 'price: 13.20') : text.markdown;
    artifacts.push({ key, saw: version, artifact: page(text.title, `${now.trimEnd()}\n\nNew: [[${name}]]\n`) });
  }
  await world.does('keeper', 'task.hand_in', { held, done: true, note: 'Five notes filed, each with a link.', artifacts });
}

const PRICES = 'notes/prices/price-list-2027', GULL = 'notes/offers/offer-for-gull-point', BOOK = 'notes/prices/what-we-buy';
/** What a real agent wrote from these notes, a little shorter. */
const OFFERED = `Dear Owen,

you asked for 12 sensors for your new training boats. Here is our price.

| What | How many | Each | Together |
| --- | --- | --- | --- |
| Bilge sensor | 12 | 79 | 948 |

- You have all 12 by 1 March 2027.
- The battery lasts three years.
- You buy each sensor once. There is no subscription.

Kind regards
Ana
`;
const SHOW = `1. **Book the stand.** 900 for three days. They want to know before 15 January.
   - Writes: [Boat show](/notes/meetings/boat-show)
2. **Write one page about the sensor.** What it does, and what it costs.
   - Writes: [One page](/notes/offers/one-page)
3. **Put together what Mia takes along.**
   - Writes: [What Mia takes](/notes/meetings/what-mia-takes)
   - After: 2

## Done when

- Mia has all of it on 10 March
`;

const SUPPLIERS = ['ardent-cells', 'kiteline-cases', 'lowfield-sensors', 'marlow-cartons'];
const VIEW_FILE = [
  'view = 1',
  'title = "Who we buy from"',
  '',
  '[read.suppliers]',
  'below = "notes/suppliers"',
  'fields = ["title"]',
  'sort = { property = "title" }',
  '',
  '[work.count]',
  'of = "suppliers"',
  'how = "count"',
  '',
  '[[show]]',
  'look = "number"',
  'value = "{count}"',
  'label = "suppliers"',
  '',
  '[[show]]',
  'look = "table"',
  'rows = "suppliers"',
  '',
].join('\n');
const VIEW_MINE = VIEW_FILE.replace('Who we buy from', 'My suppliers');
/** A view in HTML that brings its own library, so it names no address. */
const HTML_VIEW = {
  'view.toml': [
    'view = 1',
    'title = "Where our parts come from"',
    '',
    '[read.suppliers]',
    'below = "notes/suppliers"',
    'fields = ["title"]',
    '',
    '[[show]]',
    'look = "html"',
    'file = "index.html"',
    '',
  ].join('\n'),
  'README.md': "# Where our parts come from\n\nOur suppliers, drawn by the view's own library. It reads the names of all suppliers.\n",
  'index.html': [
    '<!doctype html>',
    '<html lang="en">',
    '<head>',
    '  <meta charset="utf-8">',
    '  <title>Where our parts come from</title>',
    '  <link rel="stylesheet" href="style.css">',
    '</head>',
    '<body>',
    '  <h1>Where our parts come from</h1>',
    '  <p id="status">Reading the suppliers…</p>',
    '  <ul id="parts"></ul>',
    '  <script type="module" src="app.js"></script>',
    '</body>',
    '</html>',
    '',
  ].join('\n'),
  'style.css': [
    'body { font: 16px/1.4 system-ui, sans-serif; margin: 1.5rem; color: #1d2b24; background: #fff; }',
    'h1 { font-size: 1.35rem; margin: 0 0 .25rem; }',
    '#status { color: #555; margin: 0 0 1rem; }',
    'ul { list-style: none; padding: 0; display: grid; gap: .75rem; grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr)); }',
    'li { border: 1px solid #cfd8d2; border-left: 5px solid #2f9e5b; border-radius: .5rem; padding: .75rem .9rem; background: #f6faf7; font-weight: 600; }',
    '',
  ].join('\n'),
  'lib.js': [
    '/** Tiny local library: read the cells of a row and draw one card for each supplier. */',
    'export const names = (read) => (read.rows ?? []).map((row) => row.cells?.[0]?.words?.[0] ?? "");',
    '',
    'export function cards(read) {',
    '  return names(read).map((name) => {',
    '    const li = document.createElement("li");',
    '    li.textContent = name;',
    '    return li;',
    '  });',
    '}',
    '',
  ].join('\n'),
  'app.js': [
    'import { cards } from "./lib.js";',
    '',
    'const list = document.querySelector("#parts");',
    'const status = document.querySelector("#status");',
    '',
    'function draw(read) {',
    '  list.replaceChildren(...cards(read));',
    '  status.textContent = `${read.rows.length} suppliers`;',
    '}',
    '',
    'async function refresh() {',
    '  try {',
    '    draw(await factkeep.read("suppliers"));',
    '  } catch (error) {',
    '    status.textContent = "The suppliers cannot be read now.";',
    '  }',
    '}',
    '',
    'await refresh();',
    'factkeep.on("suppliers", refresh);',
    '',
  ].join('\n'),
};


const BUY = 'notes/processes/how-we-buy', SHORTER = '1. Look what is left, and what open offers need.\n2. Order for two months.\n3. Over 500, Ana says yes first.';
/** The agent that the app asked, as the page names it. */
const asked = async o => (await o.said('[data-suggested] footer span')).split(':')[0].toLowerCase();
const COST = 'notes/prices/what-a-sensor-costs-us', QUAY = 'notes/customers/north-quay-marina', MEETING = 'notes/meetings/2026-11-18-north-quay', OFFER = 'notes/offers/offer-for-north-quay';
/** What the first agent types in the folder, and what the program really says. */
const LOOK = 'factkeep folder look .';
const look = world => {
  const said = world.run(LOOK.split(' ').slice(1), undefined, { FACTKEEP_AGENT: 'agents/admin' }).replaceAll('`', '').split('\n'), why = said.find(line => line.startsWith('A page moves only inside its part.'));
  if (!why) throw Error('folder look does not say any more that a page moves only inside its part');
  return [...said.slice(0, 5), '  …', why.split('. ')[0] + '. …'].join('\n');
};
/** Then the agent takes the whole folder as one part, and the window shows its command and what the program says to it. */
const SUGGEST = "factkeep folder suggest fernhill . --part '.=notes'";
async function agentLooks(o, before = '') {
  const seen = `${before}$ ${LOOK}\n${look(o.world)}`; await agentSees(o, seen); await o.w(1200);
  await agentSees(o, `${seen}\n$ ${SUGGEST}\n${o.world.suggest().trim().split('\n')[0].replaceAll('`', '')}\n  …`); await o.w(1000); await o.still();
}
const agentSees = (o, text) => o.st('file', 'The window of your agent', text);
/** A person opens a page for new work. Nobody has to say who does it. */
async function asks(o) { await o.open('/tasks'); await o.press({ css: 'button', has: 'New task' }, 300); await o.until('the page for the work', () => o.fr(`return !!document.querySelector('#title')&&document.activeElement?.id==='title'`)); }
/** They say what they want, in a title and a few words, and hand it over. */
async function says(o, title, words) {
  await o.type(title, 26); await o.key('Enter'); await o.fr(`document.querySelector('#scroll').scrollBy(0,85)`); await o.type(words, 20); await o.until('it is saved', () => o.fr(`return document.querySelector('#saved')?.textContent==='Saved'`)); await o.w(300); await o.still();
  await o.calm({ css: 'button', is: 'Hand over' }); await o.see('To do'); await o.w(500);
}
/** Asks the program whether the yes on the picture really happened, and whether the page is up to date with it. */
const counts = (o, key) => o.until('the yes to ' + key + ' counts', async () => { const { review } = await o.world.page(key); return review.standing === 'approved' && !review.moved.length; }, 5000);
const BUYER = `# buyer

## Role

I look after our suppliers: what each part costs, how long it takes, and who else makes it.

## What I ask first

- Before we order for more than 500, I ask Ana.

## What I never do

- I never promise an order to a supplier.
`;

/** The agent keeper writes what a sensor costs, from the page of the battery. With a `title` a person gives the task first, else it takes the one that is there. */
export async function costs(world, title, was, now, wasAll, nowAll) {
  if (title) await world.does('ana', 'task.assign', { tasks: [{ name: 'costs', title, goal: title, for: 'agents/keeper', inputs: [{ key: CELLS }] }] });
  const { held } = await world.does('keeper', 'task.claim', {}), { version, text } = await world.page(COST), body = text.markdown.replace(was, now).replace(wasAll, nowAll).replace('Together ', title ? 'All parts together: ' : 'Together ');
  await world.does('keeper', 'task.hand_in', { held, done: true, note: 'With the price of Ardent Cells.', artifacts: [{ key: COST, saw: version, artifact: page(text.title, body) }] });
}

/** `first` is the job, `who` is what a person says, and `last` is the result. `needs` are the addresses that the program must have. */
export const flows = [
  { id: 'main', isBare: true, most: 3e6, side: ['Customers', 'Inbox', 'Suppliers'], first: 'Your folder of notes,<br>looked after by agents.', who: 'Also if it is an Obsidian vault.', last: 'Your files stay yours.', note: NOTE,
    see: 'A folder of notes on a computer, and beside it the app. An agent suggests what comes in, and a person says yes. Each note is a page now, with its links, and a graph shows how they belong together. An agent files the notes of the inbox, and the files move in the folder too. What changed waits, and the person says yes to a new price.',
    before: async o => { await o.folder(); await o.st('stands', 'only'); await o.open('/today'); },
    beats: [
      { seconds: 1.4, words: 'A folder of notes on your computer.', play: async o => { await o.w(900); await o.still(); } },
      { seconds: 2.8, words: 'Your agent looks at your folder.',
        play: async o => {
          await o.st('stands', 'beside'); await o.w(450); await agentSees(o, '$ ' + LOOK); await o.w(700); await agentLooks(o); } },
      { seconds: 3, words: 'You say what may come in.',
        before: async o => { await o.open('/w/sys/folders/fernhill'); await o.see('fernhill'); },
        play: async o => { await o.st('file'); await o.st('stands'); await o.w(1500); await o.still(); await o.press({ css: 'main button', has: 'Yes' }, 400); } },
      { seconds: 3.6, words: 'Each note is a page, and the links work.', face: true,
        before: async o => { await o.until('the yes counts', async () => (await o.world.ask('ana', '/v1/beginning')).folders[0].approved); o.world.sync(); await o.open('/pages/notes/customers/north-quay-marina'); await o.see('Ruth Ellery'); },
        play: async o => { await o.w(800); await o.mouse({ css: 'main .men', has: 'Offer for North Quay' }); await o.still(); await o.press({ css: 'main .men', has: 'Offer for North Quay' }, 300); await o.see('4,140'); await o.w(700); } },
      { seconds: 2, words: 'And this is how they belong together.',
        before: async o => { await o.open('/graph'); await o.see(' things, '); await o.W(1200); }, play: async o => { await o.w(1500); await o.still(); } },
      { seconds: 2.8, words: '“Sort my inbox notes and link them.”',
        before: async o => { await o.world.yes(CELLS); await asks(o); },
        play: async o => { await says(o, 'Sort my inbox', 'And link the notes to what we have.'); } },
      { seconds: 3, words: 'The notes find their place. So do the files.',
        before: async o => { await files(o.world); await o.open('/pages/notes/products/bilge-sensor'); await o.see('New:'); },
        play: async o => { await o.w(500); o.world.sync(); await o.folder(...FILED.map(([name]) => name), 'Products', 'Meetings'); await o.w(1700); await o.still(); } },
      { seconds: 4, words: 'What changed waits for your yes.',
        before: async o => { await o.folder(); await o.open('/today'); await o.see('5 things wait'); },
        play: async o => { await o.w(500); await o.press({ css: 'main a', has: 'Ardent Cells' }, 300); await o.see('13.20', '.review'); await o.w(1300); await o.still(); await o.calm({ css: '.review button', has: 'Yes' }); await o.w(900); await counts(o, CELLS); } },
    ] },

  { id: 'process', first: 'Run a process.', who: 'You say: “Start release 15.”', last: 'Release 15,<br>signed by you.', note: NOTE, needs: ['/v1/do/run.follow'],
    see: 'The page How we release says who does what. A person presses Start and types Release 15. Agents do one step after the other, and at the end the person signs.',
    before: async o => {
      const { world } = o; await world.yes(RELEASE); const { version } = await world.does('ana', 'steps.read', { key: RELEASE });
      await world.does('ana', 'steps.decide', { key: RELEASE, saw: version, what: 'approve' }); await o.open('/pages/' + RELEASE); await o.see('signs it');
    },
    beats: [
      { seconds: 3.4, words: 'Your page says how it is done.',
        play: async o => { await o.w(700); await o.still(); await o.press({ css: 'main button', is: 'Start' }, 250); await o.type('Release 15', 55); await o.w(250); await o.key('Enter'); await o.see('Release 15', 'main h1,main'); } },
      { seconds: 4, words: 'Agents do it, step by step.', face: true,
        play: async o => {
          const { world } = o, step = async (who, title, text, key = `notes/releases/${place(title)}`) => { const { held } = await world.does(who, 'task.claim', {}); await world.does(who, 'task.hand_in', { held, done: true, note: title, artifacts: [{ key, artifact: page(title, text) }] }); };
          await o.w(600); await step('builder', 'Release 15 put together', 'One list of all boats.\n'); await o.w(850);
          await step('tester', 'Release 15 tried', 'All four checks pass.\n'); await o.w(850);
          await step('builder', 'What is new in release 15', 'One list of all boats, dry or wet.\n', NEWS + '/release-15'); await o.w(900); await o.still();
        } },
      { seconds: 3, words: 'You read it, and sign.',
        play: async o => { await o.see('sign it'); await o.mouse({ css: 'button', has: 'Yes, sign it' }); await o.w(900); await o.still(); await o.calm({ css: 'button', has: 'Yes, sign it' }); await o.see('All steps are done'); await o.w(1100); } },
    ] },

  { id: 'vault', isBare: true, side: ['Customers', 'Inbox', 'Suppliers'], first: 'Bring your vault in.', who: 'You paste one line into your agent.', last: 'Your notes are pages.<br>Your files stay where they are.', note: NOTE,
    see: 'An agent lists what is in a folder of 34 notes and suggests what comes in. A person says yes, and each note is a page.',
    before: async o => { await o.folder(); await o.st('stands', 'beside'); await o.open('/today'); },
    beats: [
      { seconds: 3.6, words: 'You paste one line. Your agent looks.',
        play: async o => {
          const { text } = await o.world.ask('ana', '/v1/start-text?agent=agents/admin'), line = text.split('. ')[0] + '. …';
          await agentSees(o, '> ' + line); await o.w(1300); await agentLooks(o, `> ${line}\n`); } },
      { seconds: 3, words: 'You read what may come in, and say yes.',
        before: async o => { await o.open('/w/sys/folders/fernhill'); await o.see('fernhill'); },
        play: async o => { await o.st('file'); await o.st('stands'); await o.w(1500); await o.still(); await o.press({ css: 'main button', has: 'Yes' }, 400); } },
      { seconds: 3.4, words: 'Each note is a page, with its links.', face: true,
        before: async o => { await o.until('the yes counts', async () => (await o.world.ask('ana', '/v1/beginning')).folders[0].approved); o.world.sync(); await o.open('/pages/' + QUAY); await o.see('Ruth Ellery'); },
        play: async o => { await o.w(700); await o.mouse({ css: 'main .men', has: 'Offer for North Quay' }); await o.still(); await o.press({ css: 'main .men', has: 'Offer for North Quay' }, 300); await o.see('4,140'); } },
    ] },

  { id: 'inbox', side: ['Customers', 'Inbox', 'Suppliers'], first: 'Keep it in order.', who: 'You say: “Sort my inbox notes and link them to what we have.”', last: 'Your inbox is empty.', note: NOTE,
    see: 'Five loose notes lie in the inbox. An agent moves each to its place and links it, and the files in the folder move too.',
    before: async o => { await o.world.yes(CELLS); await o.folder(); await asks(o); },
    beats: [
      { seconds: 3.4, words: 'Five loose notes, and one sentence.', play: async o => { await says(o, 'Sort my inbox', 'And link the notes to what we have.'); } },
      { seconds: 3.4, words: 'Each note finds its place. So does its file.', face: true,
        before: async o => { await files(o.world); await o.open('/pages/notes/customers/gull-point-sailing-school'); await o.see('New:'); },
        play: async o => { await o.w(500); o.world.sync(); await o.folder(...FILED.map(([name]) => name), 'Products', 'Meetings'); await o.w(1400); await o.still(); } },
      { seconds: 2.6, words: 'And a link leads there.', play: async o => { await o.folder(); await o.mouse({ css: 'main .men', has: 'Gull Point rang' }); await o.w(500); await o.still(); await o.press({ css: 'main .men', has: 'Gull Point rang' }, 300); await o.see('Gull Point rang', 'main h1,main'); await o.w(600); } },
    ] },

  { id: 'hand-over', first: 'Hand over a page.', who: 'You write what you want, in your own words.', last: 'The offer is ready to send.', note: NOTE, needs: ['/v1/do/task.ask'],
    see: 'A person writes two sentences on a page and hands it over. An agent asks two questions, gets the answers, and hands in an offer. The person reads it and says yes.',
    before: async o => { await asks(o); },
    beats: [
      { seconds: 4.4, words: 'Two sentences on a page.', play: async o => { await says(o, 'Offer for Gull Point', 'They want 12 sensors by March. Write it so that I only have to read it.'); } },
      { seconds: 3.6, words: 'It asks what it cannot know.',
        before: async o => {
          const { held } = await o.world.does('keeper', 'task.claim', {});
          await o.world.does('keeper', 'task.ask', { held, questions: [{ text: 'Do they need a base station too?', answers: ['No, only the sensors', 'Yes, one'] }, { text: 'Who signs it?', answers: ['Ana', 'Tom'] }] }); await o.see('Who signs it?');
        },
        play: async o => { await o.w(500); await o.press({ css: '.answering label', has: 'No, only the sensors' }, 250); await o.press({ css: '.answering label', is: 'Ana' }, 250); await o.still(); await o.mouse({ css: 'button', has: 'Send answers' }); await o.w(250);
          // The small message stays for as long as the mouse is on it.
          await o.calm(async () => { await o.press({ css: 'button', has: 'Send answers' }, 0); await o.mouse({ css: '#title' }); }); await o.w(500); } },
      { seconds: 4.4, words: 'You read the offer, and say yes.', face: true,
        before: async o => {
          const { world } = o, { held } = await world.does('keeper', 'task.claim', {}), { version } = await world.page(PRICES);
          await world.does('keeper', 'task.hand_in', { held, done: true, note: '79 each is the list price below 50 sensors. All 12 by 1 March is a promise: look whether we can keep it.', rests_on: { [GULL]: [{ key: PRICES, version }] }, artifacts: [{ key: GULL, artifact: page('Offer for Gull Point', OFFERED) }] });
          await o.open('/today'); await o.see('Offer for Gull Point');
        },
        play: async o => { await o.w(500); await o.press({ css: 'main a', has: 'Offer for Gull Point' }, 400); await o.see('948'); await o.w(700); await o.mouse({ css: 'td', has: '948' }); await o.w(900); await o.still(); await o.calm({ css: 'button', has: 'Yes' }); await o.w(900); await counts(o, GULL); } },
    ] },

  { id: 'plan', first: 'Ask for a plan first.', who: 'You say what you want. Nothing begins yet.', last: 'Three tasks, and you know why.', note: NOTE, needs: ['/v1/do/plan.give', '/v1/do/plan.start'],
    see: 'A person wants to go to a boat show, and asks for a plan. An agent writes one with three steps. The person reads it and says yes, and the steps become tasks.',
    before: async o => { await asks(o); },
    beats: [
      { seconds: 4.4, words: 'You ask for a plan, not for the work.', play: async o => {
        await o.type('Get us ready for the boat show', 26); await o.key('Enter'); await o.fr(`document.querySelector('#scroll').scrollBy(0,85)`); await o.type('12 to 14 March. Mia goes. What do we have to do?', 20); await o.until('it is saved', () => o.fr(`return document.querySelector('#saved')?.textContent==='Saved'`)); await o.w(300); await o.still();
        await o.press({ css: 'button', is: 'More' }, 300); await o.calm({ css: '[role=menuitem]', has: 'plan first' }); await o.w(500); } },
      { seconds: 4, words: 'The plan is a page. You can change it.', face: true,
        before: async o => {
          const { world } = o, { held, order } = await world.does('keeper', 'task.claim', {}); await world.does('keeper', 'plan.give', { held, text: SHOW });
          const { plan } = await world.ask('ana', '/v1/job?task=' + encodeURIComponent(held.task)); o.plan = plan.page.key; await o.open('/pages/' + o.plan); await o.see('Approve and start');
        },
        play: async o => { await o.w(1800); await o.still(); await o.w(900); } },
      { seconds: 3.4, words: 'You say yes, and the steps are tasks.', play: async o => { await o.calm({ css: 'button', has: 'Approve and start' }); await o.w(400); await o.open('/tasks'); await o.see('Book the stand'); await o.w(1100); await o.still(); } },
    ] },

  { id: 'files', first: 'Work on real files.', who: 'You say: “Put the new battery price into the workbook.”', last: 'The same file.<br>Two cells are new.', note: NOTE,
    see: 'An Excel file stands open in the browser. An agent put the new price into two cells, and each has a mark. The person says yes.',
    before: async o => {
      const { world } = o; world.writeBytes('../what-we-buy.xlsx', book('Parts', [['Part', 'From', 'Price', 'For 60'], ['Battery pack', 'Ardent Cells', 11.4, 684], ['Water sensor', 'Lowfield Sensors', 18.5, 1110], ['Case', 'Kiteline Cases', 6.1, 366], ['Carton', 'Marlow Cartons', .9, 54]]));
      world.as('keeper', 'artifact', 'put', BOOK, '../what-we-buy.xlsx', '--title', 'What we buy'); await world.yes(BOOK); await o.open('/pages/' + BOOK); await o.see('Lowfield Sensors');
    },
    beats: [
      { seconds: 3, words: 'Your workbook opens in the app.', play: async o => { await o.w(700); await o.fr(`document.querySelector('#scroll').scrollBy({top:225,behavior:'smooth'})`); await o.w(1100); await o.still(); } },
      { seconds: 4, words: 'An agent changed two cells. You see which.', face: true,
        before: async o => { o.world.as('keeper', 'artifact', 'edit', BOOK, '--saw', '1', '--cell', 'Parts!C2', '--value', '13.20'); o.world.as('keeper', 'artifact', 'edit', BOOK, '--saw', '2', '--cell', 'Parts!D2', '--value', '792'); await o.open('/pages/' + BOOK); await o.see('792'); },
        play: async o => { await o.w(600); await o.fr(`document.querySelector('#scroll').scrollBy({top:225,behavior:'smooth'})`); await o.w(700); await o.press({ css: 'button', has: 'Next change' }, 300); await o.w(500); await o.still(); await o.w(900); } },
      { seconds: 2.6, words: 'You say yes, or no.', play: async o => { await o.w(400); await o.still(); await o.calm({ css: 'button', has: 'Yes' }); await o.w(900); await counts(o, BOOK); } },
    ] },

  { id: 'hire', first: 'Hire an agent.', who: 'You say: “I need someone who looks after our suppliers.”', last: 'It works by the words<br>that you approved.', note: NOTE,
    see: 'A person describes an agent for the suppliers. The agent admin writes its handbook, and the handbook waits for a yes.',
    before: async o => { await o.open('/today'); await o.press({ css: 'a', has: 'Members' }, 500); await o.press({ css: 'button', has: 'New agent' }, 300); },
    beats: [
      { seconds: 4, words: 'You say what it should take care of.',
        play: async o => { await o.press({ css: '.takes-care' }, 300); await o.type('Our suppliers', 45); await o.w(300); await o.still(); await o.calm({ css: 'button', has: 'Let admin write its handbook' }); await o.w(900); } },
      { seconds: 3, words: 'admin writes its handbook. That waits for you.',
        before: async o => { const { world } = o; world.offer('buyer', BUYER); await o.open('/today'); await o.see('1 thing waits'); },
        play: async o => { await o.w(700); await o.still(); await o.press({ css: 'main a', has: 'Look at it' }, 300); await o.press({ css: 'button,a', is: 'Open' }, 300); await o.see('What I never do'); } },
      { seconds: 3.6, words: 'You read it, and say yes.', face: true,
        play: async o => { await o.w(1200); await o.still(); await o.press({ css: 'main button', has: 'Yes' }, 400); await o.w(900); await o.until('the yes to buyer counts', async () => (await o.world.page('agents/buyer')).review.standing === 'approved', 5000); } },
    ] },

  { id: 'true-docs', side: ['Customers', 'Prices', 'Suppliers'], first: 'Keep the docs true.', who: 'You say nothing. A price changes.', last: 'The page is true again.', note: NOTE,
    see: 'A price changes. A page that an agent made from it says that it is out of date. An agent writes the new text, and a person approves it.',
    before: async o => {
      // The page knows what it is made from, because an agent wrote it in a task that names the price.
      const { world } = o; await world.yes(CELLS); await costs(world, 'Add up what a sensor costs us', '11.40', '11.40', '36.90', '36.90'); await world.yes(COST); world.sync(); await o.folder(); await o.open('/pages/' + COST); await o.see('36.90');
    },
    beats: [
      { seconds: 2.4, words: 'A battery costs more from January.',
        play: async o => { await o.w(200); o.world.write('Suppliers/Ardent Cells.md', o.world.read('Suppliers/Ardent Cells.md').replace('price: 11.40', 'price: 13.20')); await o.folder('Ardent Cells'); await o.st('file', 'Ardent Cells.md', o.world.read('Suppliers/Ardent Cells.md').split('\n').slice(0, 5).join('\n')); await o.w(1200); await o.still(); } },
      { seconds: 2.2, words: 'The page that was made from it says so.', face: true,
        before: async o => { await o.st('file'); await o.folder(); o.world.sync(); await o.open('/pages/' + COST); await o.see('36.90'); await o.see('Out of date'); },
        play: async o => { await o.w(1200); await o.still(); } },
      { seconds: 3, words: 'You ask an agent for the new text.',
        before: async o => { await asks(o); },
        play: async o => { await says(o, 'Bring our costs up to date', 'The battery has a new price.'); } },
      { seconds: 3.4, words: 'You read it, and approve it.',
        before: async o => { await costs(o.world, null, '11.40', '13.20', '36.90', '38.70'); await o.open('/today'); await o.see('What a sensor costs us', 'main'); },
        play: async o => {
          await o.press({ css: 'main a', has: 'What a sensor costs us' }, 300); await o.see('38.70', '.review'); await o.w(900); await o.still(); await o.calm({ css: '.review button', has: 'Yes' }); await o.w(700);
          await counts(o, COST); } },
    ] },

  { id: 'ask', first: 'Ask your company.', who: 'You say: “What did we promise this customer?”', last: 'An answer,<br>and where it comes from.', note: NOTE,
    see: 'On the page of a customer a person asks what was promised. An agent answers, and names the notes of the meeting.',
    before: async o => { await o.open('/pages/' + QUAY); await o.see('Ruth Ellery'); },
    beats: [
      { seconds: 4, words: 'You ask on the page of the customer.',
        play: async o => { await o.w(400); await o.press({ css: 'input[aria-label="Add a comment"]' }, 100); await o.type('@keeper what did we promise them?', 30); await o.still(); await o.calm(() => o.key('Enter')); await o.w(600); } },
      { seconds: 4.4, words: 'The answer names the pages it is from.', face: true,
        play: async o => {
          const { world } = o, { held } = await world.does('keeper', 'task.claim', {}), of = async key => ({ key, version: (await world.newest(key)).version });
          await world.does('keeper', 'question.reply', { held, text: 'If a sensor fails, a new one within two days, free until the end of June. Tom comes for a day. All 60 are there before 15 February.', rests_on: [await of(MEETING), await of(OFFER)] });
          await o.see('within two days'); await o.w(1500); await o.still(); } },
      { seconds: 2.6, words: 'You look it up.', play: async o => { await o.press({ css: 'main a', has: 'North Quay, 18 November' }, 300); await o.see('We promised'); await o.w(900); await o.still(); } },
    ] },

  { id: 'views', first: 'See it at a glance.', who: 'You say: “Show me who we buy from.”', last: 'A view,<br>and a copy of your own.', note: NOTE,
    needs: ['/v1/do/view.save', '/v1/do/view.approve'],
    see: 'A view of the four suppliers waits for Ana\'s yes. She approves it and sees the count and the table, then keeps a copy of her own that nobody else sees.',
    before: async o => {
      const { world } = o;
      await world.does('ana', 'view.save', { view: 'views/who-we-buy-from', file: VIEW_FILE, words: '# Who we buy from\n\nThe four firms that supply our parts.\n' });
      await o.open('/pages/views/who-we-buy-from'); await o.see('waits for your yes');
    },
    beats: [
      { seconds: 3.2, words: 'A view waits for your yes.',
        play: async o => { await o.w(800); await o.still(); } },
      { seconds: 3.4, words: 'You read it, and approve.', face: true,
        play: async o => {
          await o.press({ css: 'button', is: 'Approve' }, 400);
          await o.until('the view shows its rows', () => o.fr("return document.querySelector('#main').innerText.includes('Ardent Cells') && !document.querySelector('#main').innerText.includes('waits for your yes')"), 10000);
          await o.w(900); await o.still();
        } },
      { seconds: 3.4, words: 'A copy only for you. Nobody else sees it.',
        before: async o => {
          const { world } = o;
          await world.does('ana', 'view.save', { view: 'views/who-we-buy-from', file: VIEW_MINE, words: '# My suppliers\n', only_for_me: true });
          await o.open('/pages/views/who-we-buy-from'); await o.see('Yours');
        },
        play: async o => { await o.w(800); await o.still(); } },
    ] },

  { id: 'trusted-html', first: 'Run HTML<br>that you trust.', who: 'It runs only when you say so.', last: 'Yours to run,<br>and yours to stop.', note: NOTE,
    needs: ['/v1/do/view.approve', '/v1/do/trust.set'],
    see: 'A view in HTML shows without scripts. Ana reads its question, runs it for everybody, and the view draws the suppliers. Stop ends it, and Take it back takes trust away.',
    before: async o => {
      const { world } = o, dir = world.dir + '/tmp/supplier-map';
      fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir, { recursive: true });
      for (const [name, text] of Object.entries(HTML_VIEW)) fs.writeFileSync(`${dir}/${name}`, text);
      world.run(['artifact', 'put', 'views/supplier-map', dir, '--title', 'Where our parts come from']);
      const { version } = await world.page('views/supplier-map');
      await world.does('ana', 'view.approve', { view: 'views/supplier-map', version });
      await o.open('/pages/views/supplier-map'); await o.see('Run it');
    },
    beats: [
      { seconds: 3.2, words: 'A view in HTML shows without its scripts.',
        play: async o => { await o.w(900); await o.still(); } },
      { seconds: 4, words: 'It asks what it may call or load.', face: true,
        play: async o => {
          await o.press({ css: 'button', is: 'Run it' }, 350);
          await o.see('Do you trust this view?');
          await o.w(1200); await o.still();
        } },
      { seconds: 5, words: 'You run it for everybody.',
        play: async o => {
          await o.press({ css: 'button', is: 'Run it for everybody' }, 350);
          await o.until('the view runs for everybody', async () => (await o.world.ask('ana', '/v1/trust/script?key=views/supplier-map&version=1')).runs === true, 6000);
          await o.see('Its scripts run.');
          await o.until('the view frame is there', () => o.fr("return !!document.querySelector('iframe[src*=\"/frame/\"]')"), 6000);
          await o.w(2200);
          await o.fr("document.querySelector('#scroll').scrollBy(0, 250)"); await o.w(500); await o.still();
        } },
      { seconds: 4.2, words: 'Stop ends it. Take it back takes trust away.',
        play: async o => {
          await o.press({ css: 'button', is: 'Stop' }, 300);
          await o.see('Its scripts are stopped.');
          await o.w(900); await o.still();
          await o.calm({ css: 'button', is: 'Take it back' });
          await o.see('Its scripts are off.');
          await o.w(700);
        } },
    ] },

  { id: 'first-day', isBare: true, scale: 1.0, first: 'A new space,<br>on its first day.', who: 'One name. Then a page of your own.', last: 'Your first page,<br>and the company beside you.', note: NOTE, needs: ['/v1/spaces'],
    see: 'A person makes a new space from the space menu and lands on its Home: Welcome to Factkeep, Write a page, Your pages with Start here, the Company pages and Get started. They open Start here, then About the company and add a line, write a page of their own, and Home lists their pages while Company stays at the side.',
    before: async o => {
      const { world } = o; await world.does('ana', 'page.save', { key: 'prices', title: 'Prices', text: '# Prices\n\nOur prices from January.\n' }); await world.yes('prices');
      await o.open('/home'); await o.see('Prices');
    },
    beats: [
      { seconds: 6.2, words: 'A new space starts with a name.', face: true,
        play: async o => {
          await o.press({ css: 'button.nav.space' }, 300); await o.press({ css: '[role=menuitem]', has: 'New space' }, 350);
          await o.until('the create form', () => o.isThere({ css: 'input[aria-label="Name of the new space"]' }));
          await o.press({ css: 'input[aria-label="Name of the new space"]' }, 100);
          await o.type('Larkmoor Seeds', 28); await o.w(300); await o.still();
          await o.press({ css: 'button', is: 'Create space' }, 300);
          await o.until('the new space is made', () => o.fr(`return document.body.innerText.includes('Open Larkmoor Seeds')`), 12000);
          await o.press({ css: 'a', has: 'Open Larkmoor Seeds' }, 300);
          await o.see('Welcome to Factkeep'); await o.see('Take the 3-minute tour'); await o.see('Bring in notes'); await o.see('Create a space');
          await o.until('the Company pages at Home', () => o.fr(`return !!document.querySelector('#home-company') && !!document.querySelector('#home-start')`), 8000);
          await o.until('the page of your own at Home', () => o.fr(`return !!document.querySelector('#home-pages') && [...document.querySelectorAll('.home-pages a')].some(a => a.innerText.includes('Start here'))`), 8000);
          await o.w(400); await o.still();
          await o.fr(`document.querySelector('#scroll')?.scrollBy(0, 190)`); await o.w(700); await o.still();
          await o.fr(`document.querySelector('#scroll')?.scrollBy(0, 240)`); await o.w(800);
          await o.fr(`document.querySelector('#scroll')?.scrollBy(0, 140)`); await o.w(800);
        } },
      { seconds: 4.6, words: 'Start here is a page of your own.',
        play: async o => {
          await o.press({ css: 'main a', has: 'Start here' }, 400);
          await o.see('This page is yours.'); await o.see('What do you want to write down?'); await o.see('To fill in');
          await o.w(500); await o.still();
          await o.fr(`document.querySelector('#scroll')?.scrollBy(0, 170)`); await o.w(800); await o.still();
        } },
      { seconds: 4.8, words: 'Company pages are there to begin with.',
        before: async o => { await o.press({ css: '#side a', is: 'Home' }, 300); await o.see('Welcome to Factkeep'); },
        play: async o => {
          await o.press({ css: 'main a', has: 'About the company' }, 400); await o.see('What we do');
          await o.w(250);
          const took = await o.fr(`const p=[...document.querySelectorAll('main p')].find(e => e.innerText.includes('Say in a few plain sentences')); if (!p) return false; const area = p.closest('[contenteditable]'); if (!area) return false; area.focus(); const range = document.createRange(); range.selectNodeContents(p); const pick = getSelection(); pick.removeAllRanges(); pick.addRange(range); return true;`);
          if (!took) throw Error('the placeholder under What we do is not there');
          await o.w(200); await o.type('Larkmoor Seeds sells vegetable seeds to market gardeners.', 20);
          await o.w(500); await o.key('Escape');
          await o.until('the line is saved', () => o.fr(`return document.querySelector('#saved')?.textContent==='Saved' && document.body.innerText.includes('Larkmoor Seeds sells vegetable seeds')`), 10000);
          await o.w(200); await o.calm({ css: 'main button, main a', has: 'Yes, take it' });
          await o.until('the page takes the new text', () => o.fr(`return !document.body.innerText.includes('Yes, take it') && document.querySelector('#saved')?.textContent==='Saved'`), 10000);
          await o.w(300); await o.still();
        } },
      { seconds: 5.0, words: 'Then write a page of your own.',
        before: async o => { await o.press({ css: '#side a', is: 'Home' }, 300); await o.see('Welcome to Factkeep'); },
        play: async o => {
          await o.press({ css: 'main button', is: 'Write a page' }, 350);
          await o.until('the new page', () => o.fr(`return !!document.querySelector('textarea[aria-label="Title"]')`), 8000); await o.w(300);
          await o.type('Spring seed list', 26); await o.key('Enter'); await o.w(250);
          await o.type('Broad beans and sweet peas arrive in March.', 22); await o.w(500);
          await o.key('Escape');
          await o.until('the page is saved', () => o.fr(`return document.querySelector('#saved')?.textContent==='Saved' && [...document.querySelectorAll('#side a')].some(a => a.innerText.includes('Spring seed list'))`), 12000);
          await o.w(300); await o.still();
        } },
      { seconds: 3.6, words: 'Home lists your pages. Company stays at the side.',
        before: async o => { await o.press({ css: '#side a', is: 'Home' }, 300); },
        play: async o => {
          await o.see('Spring seed list');
          await o.until('the page stands under Your pages', () => o.fr(`return !!document.querySelector('.home-pages') && [...document.querySelectorAll('.home-pages a')].some(a => a.innerText.includes('Spring seed list'))`), 8000);
          await o.until('the Company section gives way', () => o.fr(`return !document.querySelector('#home-company')`), 6000);
          await o.see('Company', '#side'); await o.mouse({ css: '#side h2', has: 'Company' }); await o.w(700); await o.still();
        } },
    ] },

  { id: 'access', isBare: true, first: 'Keys, routes,<br>and one profile.', who: 'One profile gives an agent its route and its services.', last: 'One route, one service,<br>and the command.', note: NOTE,
    needs: ['/v1/do/vault.add', '/v1/do/route.add', '/v1/do/profile.add', '/v1/do/profile.change', '/v1/do/agent.profile.set'],
    see: 'Settings → Access: a model provider and a service go into the Vault, a route names the model, a profile gets the route and the GitHub grant, and the agent’s page opens Claude Code with it.',
    before: async o => {
      const { world } = o; await world.does('ana', 'collection.change', { in: 'agents/builder', what: { page: { program: 'claude-code' } } });
      await o.open('/home'); await o.press({ css: 'button', is: 'Settings' }, 400); await o.press({ css: 'button', is: 'Vault' }, 400); await o.see('SERVICES');
    },
    beats: [
      { seconds: 4.4, words: 'A provider key goes into the Vault.',
        play: async o => {
          await o.press({ css: 'button', has: 'Add a service' }, 400); await o.see('Factkeep knows these services');
          await o.press({ css: 'button', has: 'DeepSeek' }, 300); await o.see('The router adds this key to model calls');
          await o.press({ css: '.dialog input[type=password]' }, 150); await o.type('sk-invented-deepseek-key', 28); await o.still();
          await o.calm({ css: 'button', is: 'Save key' }); await o.see('Key saved'); await o.w(400);
        } },
      { seconds: 3.4, words: 'A service token too. Neither is read back.',
        play: async o => {
          await o.press({ css: 'button', has: 'Add a service' }, 400); await o.see('Factkeep knows these services');
          await o.press({ css: '.dialog input[type=password]' }, 150); await o.type('invented-github-token', 26); await o.still();
          await o.calm({ css: 'button', is: 'Save token' }); await o.see('Saved'); await o.w(600); await o.still();
        } },
      { seconds: 4.0, words: 'A route names the model.',
        before: async o => { await o.press({ css: 'button', is: 'Models' }, 400); await o.see('ROUTES'); },
        play: async o => {
          await o.press({ css: 'button', has: 'New route' }, 400); await o.see('A route tries its models in order');
          await o.press({ css: 'input[placeholder="Fast"]' }, 150); await o.type('Smart', 40);
          await o.press({ css: 'button', has: 'Add model' }, 350); await o.see('DeepSeek · deepseek-flash'); await o.still();
          await o.calm({ css: 'button', is: 'Add route' }); await o.see('Words may go to DeepSeek'); await o.w(500); await o.still();
        } },
      { seconds: 4.6, words: 'A profile gets the route.',
        before: async o => { await o.press({ css: 'button', is: 'Profiles' }, 400); await o.see('New profile'); },
        play: async o => {
          await o.press({ css: 'button', is: 'New profile' }, 400); await o.see('A profile is one model route');
          await o.press({ css: 'input[placeholder="Coder"]' }, 150); await o.type('Coder', 40);
          await o.press({ css: 'input[placeholder="Code, files and GitHub."]' }, 150); await o.type('Code, files and GitHub.', 28);
          await o.press({ css: 'button', is: 'Model' }, 300); await o.press({ css: '[role=menuitem]', has: 'Smart' }, 350);
          await o.still();
          await o.fr(`document.querySelector('.dialog')?.scrollTo(0, 9999)`); await o.w(400);
          await o.press({ css: 'button', is: 'Add profile' }, 300);
          await o.see('Code, files and GitHub.'); await o.see('Smart'); await o.w(500); await o.still();
        } },
      { seconds: 4.4, words: 'The GitHub grant comes with its host.',
        play: async o => {
          await o.press({ css: 'button', is: '+ Add' }, 400); await o.see('Give something to Coder');
          await o.press({ css: 'button', has: 'GitHub' }, 300); await o.see('GITHUB_TOKEN'); await o.still();
          await o.calm({ css: 'button', is: 'Give it' }); await o.see('Environment'); await o.see('api.github.com'); await o.w(500);
          await o.fr(`document.querySelector('#scroll')?.scrollTo(0, 190)`); await o.w(500); await o.still();
        } },
      { seconds: 5.6, words: 'The agent’s page opens Claude Code with its profile.', face: true,
        before: async o => { await o.open('/agents/builder?at=settings'); await o.see('Default'); },
        play: async o => {
          await o.press({ css: 'button', is: 'Profile: Default' }, 350);
          await o.calm(async () => { await o.press({ css: '[role=menuitem]', has: 'Coder' }, 0); });
          await o.see('Coder'); await o.see('Saved. The router adds it to model calls; the agent never sees it.');
          await o.w(400); await o.press({ css: 'button', is: 'Open Claude Code' }, 400);
          await o.see('factkeep launch coder -- claude'); await o.see('GITHUB_TOKEN'); await o.w(800); await o.still();
        } },
    ] },

  { id: 'keys', noMouse: true, most: 4e6, scale: 1.2, first: 'A day<br>without a mouse.', who: 'G T is Today. Y is yes.', last: 'All of it with keys.<br>All of it with a mouse too.', note: NOTE,
    see: 'A person reads what an agent wrote, asks about it, says yes, hands over work and changes four pages, and never touches the mouse.',
    before: async o => {
      const { world } = o; await world.yes(CELLS); await costs(world, 'Add up what a sensor costs us', '11.40', '11.40', '36.90', '36.90'); await world.yes(COST);
      await world.does('ana', 'page.set', { key: CELLS, in: 'notes/suppliers', name: 'price', was: '11.40', now: '13.20' }); await world.yes(CELLS);
      await costs(world, 'Bring our costs up to date', '11.40', '13.20', '36.90', '38.70');
      for (const name of SUPPLIERS) await world.does('ana', 'page.set', { key: 'notes/suppliers/' + name, in: 'notes/suppliers', name: 'agreed-for', was: null, now: '2026' });
      await o.open('/pages/notes/home');
    },
    beats: [
      { seconds: 4, words: 'You begin with Today.', play: async o => { await o.w(500); await o.keys('g t'); await o.see('What a sensor costs us', 'main'); await o.w(700); await o.still(); } },
      { seconds: 5, words: 'You read what an agent wrote.', play: async o => { await o.keys('j', 500); await o.keys('Enter', 900); await o.see('38.70', '.review'); await o.w(900); await o.still(); } },
      { seconds: 2.6, words: 'It is right, so you say yes.', play: async o => { await o.keys('y', 1200); await o.still(); await o.W(3500); await counts(o, COST); } },
      { seconds: 4.6, words: 'You do not remember a key. So you wait.', play: async o => { await o.keys('a', 1800); await o.still(); await o.keys('Escape', 300); } },
      { seconds: 6, words: 'You hand work to the team, from where you are.',
        play: async o => { await o.keys('h', 500); await o.type('Ask Kiteline for a price for 500 cases', 26); await o.still(); await o.keys('Enter', 1100); await o.see('Handed to'); } },
      { seconds: 8, words: 'One change, and the same again on three more.', face: true,
        before: async o => { o.held = (await o.world.does('builder', 'task.claim', {})).held; await o.open('/pages/notes/suppliers'); await o.see('2026', 'main table'); },
        play: async o => {
          await o.keys('ArrowRight', 300); for (let n = 0; n < 4; n++) await o.key('Tab', 'Tab');
          await o.key('Enter', 'Enter'); await o.key('a', null, true); await o.type('2027', 60); await o.key('Enter', 'Enter'); await o.w(500); await o.key('Escape', 'Esc');
          for (let n = 0; n < 3; n++) { await o.keys('j', 60); await o.keys('.', 350); }
          await o.w(300); await o.still(); } },
      { seconds: 9.5, words: 'You ask for a shorter text, and take it.',
        before: async o => { await o.open('/pages/' + BUY); await o.w(400); },
        play: async o => {
          await o.keys('x', 500); await o.keys('i', 400); await o.type('Shorter', 45); await o.key('Enter', 'Enter'); await o.w(700);
          const { held, task } = await o.world.does(await asked(o), 'task.claim', {}); if (!task.goal.includes('Shorter')) throw Error('another question came first');
          await o.world.does(await asked(o), 'question.reply', { held, text: SHORTER }); await o.see('Take it', '#parts'); await o.w(2000); await o.still(); await o.keys('y', 1100); } },
      { seconds: 5, words: 'The work is done, and waits for you.',
        before: async o => {
          await o.world.does('builder', 'task.hand_in', { held: o.held, done: true, note: 'Kiteline asks 5.40 for each.', artifacts: [{ key: 'notes/offers/kiteline-500-cases', artifact: page('A price for 500 cases', 'Kiteline Cases asks 5.40 for each case if we take 500. That is 0.70 less than now.\n') }] }); },
        play: async o => { await o.keys('g t', 700); await o.see('A price for 500 cases', 'main'); await o.keys('j', 300); await o.keys('Enter', 1000); await o.see('5.40', '.review'); await o.still(); await o.keys('y', 900); } },
      { seconds: 4, words: 'A whole day, and no mouse.', play: async o => { await o.keys('g g', 1800); await o.still(); } },
    ] },

  { id: 'deepagent-work', boxed: 'buyer', first: 'An agent without<br>an open window.', who: 'DeepAgent works on your Mac. You see each step.', last: 'You see what it does,<br>and you can stop it.', needs: ['/v1/do/message.write'],
    note: 'An invented company. A script plays the agent. The runner, the wall around the agent and Stop are real.',
    see: 'DeepAgent compares the suppliers. A person watches its steps, stops it, writes one sentence, and it answers.',
    before: async o => {
      await o.world.does('ana', 'task.assign', { tasks: [{ name: 'compare', title: 'Compare our suppliers', goal: 'Compare our suppliers: what they ask, and how long they take.', for: 'agents/buyer', needs_yes: true }] });
      await box(o.world, 'buyer'); await o.open('/agents/buyer'); await o.see('At work', 'body', 60000); await o.until('its steps', () => o.isThere({ css: 'details.live summary' })); await o.W(6000);
    },
    beats: [
      { seconds: 3.2, words: 'You see what it does.',
        play: async o => { await o.press({ css: 'details.live summary' }, 300); await o.see('compare.py', 'details.live', 15000); await o.w(900); await o.still(); } },
      // The words come from the runner, after it has ended the work. The film cuts what is longer than a moment.
      { seconds: 3, words: 'You stop it.', face: true,
        play: async o => { await o.press('Stop', 300); await o.quiet(() => o.see('Stopped by you', 'body', 60000)); await o.w(700); await o.still(); } },
      { seconds: 3.4, words: 'You say what you meant.',
        play: async o => { await o.press({ css: 'textarea[aria-label="Write to buyer"]' }, 100); await o.type('Only the battery, please.', 32); await o.still(); await o.key('Enter'); await o.see('Only the battery'); } },
      { seconds: 3, words: 'It reads that, and answers.',
        before: async o => { await o.see('needs 14 days', 'body', 90000); }, play: async o => { await o.w(1500); await o.still(); } },
    ] },
];
