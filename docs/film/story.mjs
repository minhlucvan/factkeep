// Eight small stories, one GIF each, as in SCRIPT.md. A person acts in the app. What an agent does is written here, because no
// model is there to find the words, and it goes to the server with the key of that agent.
import { box } from './box.mjs';

export const TRUE = 'The real program, an invented company. A script plays the agents.';

const page = (title, markdown) => ({ _artifact: { title, body: { markdown } } });
const ASK = 'What do we have for a dry summer?';
const DRY = `# For a dry summer

## Good

- Black Krim splits after heavy rain, so a dry summer suits it. 340 g are in the cold room.

## Not so good

- Marvel of Four Seasons stands the cold better than the heat.

## What nobody tested

- How much water each of them needs. No trial says it.
`;
const ORDER = `# Order for spring

## Order now

- Deer Tongue, 200 g from Stonecrop Nursery, until 15 January

## No need

- Black Krim: 340 g are in the cold room. That is enough for spring.
`;
const KRIM = [{ key: 'varieties/black-krim' }];
const ORDERED = 'suppliers/order-for-spring', FIRST = 'varieties/black-krim';

/** One task from Ana, which the agent takes and ends. */
async function works(world, who, name, title, goal, artifacts, inputs = []) {
  await world.does('ana', 'task.assign', { tasks: [{ name, title, goal, for: 'agents/' + who, inputs }] });
  const { held } = await world.does(who, 'task.claim', {});
  return world.does(who, 'task.hand_in', { held, done: true, note: 'Ready to read', artifacts });
}
const order = async world => { await works(world, 'penna', 'order', 'Order for spring', 'Say what we order for spring.', [{ key: ORDERED, artifact: page('Order for spring', ORDER) }], KRIM); await world.yes(ORDERED); };
/** What three agents changed on pages that Ana had approved. */
async function changes(world) {
  const stock = /stock_g: (\d+)/.exec(world.read('varieties/Deer Tongue.md'))[1];
  for (const key of ['varieties/autumn-king', 'varieties/blue-lake', 'varieties/deer-tongue']) await world.yes(key);
  await world.does('stock', 'page.set', { key: 'varieties/deer-tongue', name: 'stock_g', was: stock, now: '95' });
  await world.does('reporter', 'page.set', { key: 'varieties/blue-lake', name: 'germination', was: '93', now: '61' });
  await world.does('penna', 'page.save', { key: 'varieties/autumn-king', saw: 1, edits: [{ old: 'Stays in the ground until Christmas.', new: 'Stays in the ground until Christmas. Cover it when the first hard frost comes.' }] });
}
/** What each variety has, as the company said it once. */
async function kind(world) {
  const beside = (key, json) => ({ key: key + '/collection.views', artifact: { _artifact: { title: 'Views', body: { json: { format: 2, ...json } } } } });
  const has = [
    { name: 'Plant', field: 'kind', type: 'words' }, { name: 'Status', field: 'status', type: 'status' }, { name: 'Stock', field: 'stock_g', type: 'number', min: 0 },
    { name: 'Germination', field: 'germination', type: 'number', min: 0, max: 100 }, { name: 'Tested', field: 'tested', type: 'date' }, { name: 'Supplier', field: 'supplier', type: 'page' }];
  await world.ask('ana', '/v1/team/push', { artifacts: [
    { key: 'types/variety', artifact: page('Variety', '---\nicon: leaf\ncolor: green\n---\n\nSomething we grow and sell. Weigh the seeds each February.\n') },
    beside('types/variety', { properties: has.map((one, at) => ({ id: 'p' + at, ...one })) }), beside('varieties', { gives: { type: { key: 'types/variety' } } })] });
}
const at = async (o, name) => { await o.see(name, '.review-main'); };
const next = async o => { if (await o.isThere('Next one')) await o.press('Next one', 250); };

/** `first` is the problem and `last` the relief. `needs` are the addresses that the program must have. */
export const flows = [
  { id: 'today', first: 'Three agents worked all night. Now what?', last: 'Your agents work.<br>You decide.', needs: ['/v1/today/one'],
    see: 'Today shows three changes by agents. Ana says yes to two. A number fell from 93 to 61, so she says no and why, and nothing waits any more.',
    before: async o => { await changes(o.world); await o.open('/today'); await o.see('3 things wait'); },
    beats: [
      { seconds: 2.4, words: 'Three things wait for Ana.', drawing: { file: 'index.html', look: `go('today')` },
        play: async o => { await o.w(700); await o.still(); await o.press({ css: 'a', has: 'Go through them' }, 250); } },
      { seconds: 3.4, words: 'Yes. And yes.', drawing: { file: 'index.html', look: `act('rev:king')` },
        play: async o => { for (const name of ['Autumn King', 'Deer Tongue']) { await o.press({ css: '.review nav button', has: name }, 200); await at(o, name); await o.w(450); await o.still(); await o.press({ css: 'button', has: 'Yes' }, 250); } } },
      { seconds: 4.6, words: 'This number looks wrong. No.', face: true, drawing: { file: 'index.html', look: `act('rev:lake')` },
        play: async o => { await o.press({ css: '.review nav button', has: 'Blue Lake' }, 200); await at(o, 'Blue Lake'); await o.w(500); await o.press({ css: 'button', has: 'No, and say why' }, 150); await o.type('Please test it again.', 30); await o.still(); await o.press('Send back', 250); await next(o); await o.see('That is all'); } },
    ] },

  { id: 'brief', first: 'A customer wants an answer today.', last: 'Say it once.<br>Read it done.', needs: ['/v1/do/brief.ask'],
    see: 'Ana types one question. An agent says which page it would write, she agrees, and the page is there to read, with what nobody has tested.',
    before: async o => { await o.open('/pages/notes'); },
    beats: [
      { seconds: 4.4, words: 'Ana asks in one sentence.', drawing: { file: 'index.html', look: `newPage('');fill('#nwt',${JSON.stringify(ASK)})` },
        play: async o => { await o.press({ css: 'button,a', has: 'New page' }, 200); await o.press({ css: 'textarea[aria-label="What is it for"]' }, 50); await o.type(ASK, 34); await o.still(); await o.press('Suggest pages', 250); } },
      { seconds: 2.6, words: 'An agent says what it would write.', drawing: { file: 'index.html', look: `newPage('');fill('#nwt',${JSON.stringify(ASK)});[...document.querySelectorAll('button')].find(e=>e.textContent.trim()==='Suggest pages')?.click();await new Promise(r=>setTimeout(r,2500))` },
        before: async o => {
          o.held = (await o.world.does('penna', 'task.claim', {})).held;
          await o.world.does('penna', 'brief.suggest', { held: o.held, pages: [{ key: 'notes/dry-summer', title: 'For a dry summer', about: 'What we have, and what nobody tested' }], text: '' });
          await o.see('For a dry summer', '[role=dialog]');
        },
        play: async o => { await o.w(900); await o.still(); await o.press({ css: '[role=dialog] button', has: 'Write' }, 250); } },
      { seconds: 3.4, words: 'Then the page is there.', face: true, drawing: { file: 'index.html', look: `newPage('');fill('#nwt',${JSON.stringify(ASK)});[...document.querySelectorAll('button')].find(e=>e.textContent.trim()==='Suggest pages')?.click();await new Promise(r=>setTimeout(r,2500));[...document.querySelectorAll('button')].find(e=>e.textContent.includes('Write this page'))?.click();await new Promise(r=>setTimeout(r,4500))` },
        before: async o => {
          const { held } = await o.world.does('penna', 'task.claim', {});
          await o.world.does('penna', 'task.hand_in', { held, done: true, note: 'Ready to read', artifacts: [{ key: 'notes/dry-summer', artifact: page('For a dry summer', DRY) }] });
          await o.open('/pages/notes/dry-summer'); await o.see('What nobody tested');
        },
        play: async o => { await o.w(1200); await o.still(); } },
    ] },

  { id: 'stale', first: 'You approved it. Then a number changed.', last: 'The page<br>tells you itself.',
    see: 'The order for spring says that 340 g of Black Krim are enough, and Ana has approved it. At night the stock in her folder goes from 340 to 90. In the morning the order says itself that it is out of date.',
    before: async o => { await o.world.yes(FIRST); await order(o.world); await o.open('/pages/' + ORDERED); await o.see('340 g'); if ((await o.said()).includes('Out of date')) throw Error('the order is out of date before anything changed'); },
    beats: [
      { seconds: 2.8, words: 'Ana approved it: 340 g are enough.',
        play: async o => { await o.w(400); await o.near({ css: 'li', has: '340 g' }, 1.3); await o.w(900); await o.still(); } },
      { seconds: 2.8, words: 'At night, the stock changes: 90 g.',
        play: async o => {
          const { world, st } = o, file = 'varieties/Black Krim.md', text = world.read(file), was = /stock_g: (\d+)/.exec(text)[0];
          await st('file', 'Black Krim.md, in her folder', text.split('\n').filter(l => /^(name|status|stock_g|germination)/.test(l)).join('\n')); await o.w(1000);
          world.write(file, text.replace(was, 'stock_g: 90')); await st('swap', was, 'stock_g: 90'); await o.still(); await o.w(900);
          await o.quiet(async () => { world.run(['folder', 'sync', 'larkmoor', '.'], undefined, { FACTKEEP_AGENT: 'agents/admin' }); }); await st('file');
        } },
      { seconds: 3.6, words: 'In the morning, the page says so.', face: true,
        before: async o => { await o.open('/pages/' + ORDERED); await o.see('Out of date'); },
        play: async o => { await o.w(500); await o.near({ css: '.old', has: 'Out of date' }, 1.3); await o.w(900); await o.still(); } },
    ] },

  { id: 'kind', first: 'One typing error, and customers see it.', last: 'Your rules,<br>on every page.', needs: ['/v1/kinds'],
    see: 'Ana types a germination of 960. The page does not take it, because germination goes from 0 to 100. She types 96, and it is saved.',
    before: async o => { await kind(o.world); await o.open('/pages/' + FIRST); await o.see('Germination'); },
    beats: [
      { seconds: 4.8, words: 'Germination 960? Not taken.', face: true, drawing: { file: 'index.html', look: `go('krim')` },
        play: async o => { await o.near({ css: 'button,[role=button]', is: '94' }, 1.25); await o.press({ css: 'button,[role=button]', is: '94' }, 150); await o.type('960', 170); await o.key('Enter'); await o.see('0 to 100'); await o.near(); await o.still(); } },
      { seconds: 3.4, words: '96. That is right.', drawing: { file: 'index.html', look: `go('krim')` },
        play: async o => { await o.fr(`const e=document.querySelector('.props input:not([type=hidden])')??[...document.querySelectorAll('input')].find(e=>e.value==='960');e.focus();e.select()`); await o.type('96', 200); await o.key('Enter'); await o.until('the new number', () => o.isThere({ css: 'button,[role=button]', is: '96' })); if (await o.isThere('Close')) await o.press('Close', 200); await o.still(); } },
    ] },

  { id: 'deepagent', boxed: 'stock', first: 'An agent works alone. Who stops it?', last: 'You do.<br>With one press.', needs: ['/v1/do/message.write'],
    see: 'Ana writes to the agent stock. It shows each step that it does. She presses Stop, and it has stopped.',
    note: 'The real program and its real runner, an invented company. A script plays the agent and its container.',
    before: async o => { await box(o.world, 'stock'); await o.open('/agents/stock'); await o.until('the field to write in', () => o.isThere({ css: 'textarea[aria-label="Write to stock"]' })); },
    beats: [
      { seconds: 3.4, words: 'You write to it.', drawing: { file: 'agents.html', look: `act('go:@stock')` },
        play: async o => { await o.press({ css: 'textarea[aria-label="Write to stock"]' }, 100); await o.type('Count the peas too, please.', 34); await o.still(); await o.key('Enter'); await o.see('Count the peas too'); } },
      { seconds: 3, words: 'You see each step.', drawing: { file: 'agents.html', look: `act('go:@stock');[...document.querySelectorAll('.tabs button')].find(e=>e.textContent.trim()==='Overview').click()` },
        before: async o => { await o.see('At work', 'body', 60000); await o.until('its steps', () => o.isThere({ css: 'details.live summary' })); },
        play: async o => { await o.press({ css: 'details.live summary' }, 300); await o.see('compare.py', 'details.live', 15000); await o.w(500); await o.still(); } },
      // The words come from the runner, after it has ended the work. The film cuts what is longer than a moment.
      { seconds: 3.6, words: 'You press Stop.', face: true, drawing: { file: 'agents.html', look: `act('go:@stock');act('halt:stock');await new Promise(r=>setTimeout(r,2500))` },
        play: async o => { await o.press('Stop', 300); await o.see('Has not stopped yet'); await o.w(900); await o.quiet(() => o.see('Stopped by you', 'body', 60000)); await o.w(500); await o.still(); } },
    ] },

  { id: 'comment', first: 'Where does this number come from?', last: 'Ask the page.', needs: ['/v1/do/thread.begin'],
    see: 'Ana writes a question below the page of Black Krim and names the agent stock. It answers there, with the test that the number is from.',
    before: async o => { await o.open('/pages/' + FIRST); await o.see('Add a comment'); },
    beats: [
      { seconds: 4.4, words: 'Ana asks right on the page.', drawing: { file: 'index.html', look: `go('krim');fill('.cw input','@stock where is the 94 from?');document.querySelector('.cs').scrollIntoView({block:'center'})` },
        play: async o => { await o.press({ css: 'input[aria-label="Add a comment"]' }, 100); await o.type('@stock where is the 94 from?', 38); await o.still(); await o.key('Enter'); } },
      { seconds: 3.6, words: 'The agent answers, and says from where.', face: true, drawing: { file: 'index.html', look: `go('krim');act('cms')` },
        before: async o => {
          const { held } = await o.world.does('stock', 'task.claim', {});
          await o.world.does('stock', 'task.hand_in', { held, done: true, note: 'From the test of 3 February 2026. That day stands on this page.', used: [{ key: FIRST, version: (await o.world.newest(FIRST)).version }] });
          await o.see('From the test of 3 February');
        },
        play: async o => { await o.near({ css: '.th', has: 'From the test of 3 February' }, 1.25); await o.w(900); await o.still(); } },
    ] },

  { id: 'task', first: 'Who does what this week?', last: 'People and agents.<br>One list.', needs: ['/v1/do/task.change'],
    see: 'Ana gives a task to the agent stock in one sentence. It stands on the same board as the task of Tom.',
    before: async o => { await o.world.does('ana', 'task.assign', { tasks: [{ name: 'bags', title: 'Order bags for spring', goal: '500 paper bags, the same as last year.', for: 'people/tom' }, { name: 'peas', title: 'Weigh the peas', goal: 'Week 48 has no number for them.', for: 'people/ana' }] }); await o.open('/tasks?view=board'); await o.see('Order bags'); },
    beats: [
      { seconds: 4.8, words: 'Ana gives work in one sentence.', drawing: { file: 'index.html', look: `go('tasks');[...document.querySelectorAll('button')].find(e=>e.textContent.trim()==='Board')?.click();act('give::')` },
        play: async o => { await o.press({ css: 'button', has: 'New task' }, 200); await o.type('Compare the stock with last year', 32); await o.press({ css: '[role=dialog] button', has: 'Whoever fits' }, 200); await o.press({ css: '[role=menuitem],[role=menuitemradio],[role=option]', has: 'stock' }, 200); await o.still(); await o.press('Give it', 250); } },
      { seconds: 3.4, words: 'Tom and the agent, side by side.', face: true, drawing: { file: 'index.html', look: `go('tasks');[...document.querySelectorAll('button')].find(e=>e.textContent.trim()==='Board')?.click()` },
        before: async o => { await o.world.does('stock', 'task.claim', {}); await o.open('/tasks?view=board'); await o.see('Compare the stock'); },
        play: async o => { await o.w(1000); await o.still(); } },
    ] },

  { id: 'graph', scale: 1.08, first: 'A supplier closes. What does it touch?', last: 'See what<br>hangs together.', needs: ['/v1/kinds'],
    see: 'In the graph Ana finds Stonecrop Nursery and presses Trace. Every variety that comes from there stands beside it.',
    before: async o => { await kind(o.world); await o.open('/graph'); await o.see('things'); await o.W(2500); },
    beats: [
      { seconds: 3.6, words: 'All pages, and what ties them.', drawing: { file: 'index.html', look: `go('graph')` },
        play: async o => { await o.w(500); await o.press({ css: 'input[aria-label*="graph"],input[placeholder*="graph"]' }, 100); await o.type('Stonecrop', 60); await o.w(300); await o.still(); await o.key('Enter'); } },
      { seconds: 3.8, words: 'Everything that comes from there.', face: true, drawing: { file: 'index.html', look: `go('graph')` },
        play: async o => { await o.press({ css: 'button,a,[role=tab],[role=radio],label', has: 'Trace' }, 300); await o.w(400); await o.near({ css: '.graph-stage' }, 1.15).catch(() => {}); await o.w(900); await o.still(); } },
    ] },
];
