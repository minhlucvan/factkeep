// Six stories, one GIF each, as in SCRIPT.md. Each is about a person with a job. What an agent does is written here, because no
// model is there to find the words, and it goes to the server with the login of that agent.
import fs from 'node:fs';
import path from 'node:path';
import { box } from './box.mjs';

const note = (who, more = '') => `${who} invented. A script plays the agents${more}. The program is real.`;
const ANA = note('Ana and her company are'), page = (title, markdown) => ({ _artifact: { title, body: { markdown } } });

const ORDERED = 'suppliers/order-for-spring', KRIM = 'varieties/black-krim', BEAN = 'varieties/blue-lake', TESTS = 'trials/2026/germination-in-autumn';
const ENOUGH = 'Black Krim: 340 g are left. Buy nothing.', BUY = 'Black Krim: 90 g are left. Buy 250 g.';
const ORDER = `# Order for spring

From Stonecrop Nursery, for noon today.

- Deer Tongue: nothing is left. Buy 200 g.
- ${ENOUGH}
`;
/** A task from the person on the screen, which the agent takes. */
async function gives(world, who, task) { await world.does(world.me, 'task.assign', { tasks: [{ for: 'agents/' + who, ...task }] }); return (await world.does(who, 'task.claim', {})).held; }
/** The newest text of a page with other words in it, as an agent hands it in. */
async function changed(world, key, was, now) {
  const { version, text } = await world.page(key); if (!text.markdown.includes(was)) throw Error(`${key} does not say ${was}`);
  return { key, saw: version, artifact: page(text.title, text.markdown.replace(was, now)) };
}
const rows = async (world, supplier) => (await world.ask(world.me, '/v1/rows?in=varieties&limit=200')).groups.flatMap(g => g.rows).filter(r => r.fields.supplier?.includes(supplier));
/** The new sources, as the agent of the story found them. */
const SOURCES = ['Fenwick Bulbs', 'Saltwater Farm', 'Bramble Lane Growers', 'Papillon Flowers', 'Stonecrop Nursery', 'Fenwick Bulbs', 'Saltwater Farm'];

/** `first` is the moment, `who` says whose it is, and `last` is the end. `needs` are the addresses that the program must have. */
export const flows = [
  { id: 'sam', team: 'fernhill', first: '“Nobody can install it.”', who: 'Sam builds software with five coding agents.<br>Each new one makes the same mistake.', last: 'Nobody explains it<br>a fifth time.', note: note('Sam and the team are'),
    see: 'Sam builds software with five coding agents, and each new one makes the same mistake. Today one of them writes down why. Sam reads it and says yes. The next morning a new agent starts, gets it with its first words, and does it right.',
    before: async o => {
      o.rio = { FACTKEEP_AGENT: 'agents/rio' }; o.world.run(['login', '--as', 'agents/rio'], undefined, o.rio);
      await o.open('/pages/releases/1.9'); await o.see('Sent out twice');
    },
    beats: [
      { seconds: 2.8, words: 'It is the fourth time.',
        play: async o => { await o.w(300); await o.near({ css: '.ProseMirror p,article p,main p', has: 'Sent out twice' }, 1.3); await o.w(900); await o.still(); } },
      { seconds: 4.4, words: 'Today’s agent writes down why. Sam agrees.',
        before: async o => {
          o.world.run(['artifact', 'put', 'handbook/sending-out-a-version', path.join(import.meta.dirname, 'companies/fernhill-learned.md'), '--title', 'How we send out a version'], undefined, o.rio);
          await o.open('/pages/handbook/sending-out-a-version'); await o.see('That was the fourth time');
        },
        play: async o => { await o.w(1500); await o.still(); await o.press({ css: 'button', has: 'Approve' }, 300); await o.see('Approved by'); } },
      { seconds: 4.2, words: 'Next morning, a new agent starts.', face: true,
        before: async o => { await o.until('the word of yes is gone', async () => !(await o.said()).includes('You said yes'), 20000); },
        play: async o => {
          const line = 'factkeep start agent kit', said = o.world.run(line.split(' ').slice(1), undefined, { CLAUDE_CODE_SESSION_ID: 'film', AI_AGENT: 'claude-code' });
          const i = said.indexOf('# How we send out a version'); if (i < 0) throw Error('the new agent did not get the page');
          const rule = said.slice(i).split('\n').filter(Boolean).filter(l => /^(#|\d\.) ?/.test(l)).slice(0, 4).map(l => l.replaceAll('**', '').replaceAll('`', '')).join('\n');
          await o.st('file', 'The window of the new agent', '$ ' + line); await o.w(900);
          await o.st('file', 'The window of the new agent', `$ ${line}\n…\n${rule}\n…`); await o.w(300); await o.st('mark', 'and into web/version'); await o.w(1100); await o.still();
        } },
      { seconds: 2.6, words: 'It gets it right the first time.',
        before: async o => {
          await o.st('file'); const kit = { FACTKEEP_AGENT: 'agents/kit' }, text = o.world.dir + '/tmp/2.0.md';
          fs.writeFileSync(text, '# Version 2.0\n\n30 December 2026. The harbour has a map.\n\nSent out once.\n'); o.world.run(['artifact', 'put', 'releases/2.0', text, '--title', 'Version 2.0'], undefined, kit);
          await o.open('/pages/releases/2.0'); await o.see('Sent out once');
        },
        play: async o => { await o.near({ css: '.ProseMirror p,article p,main p', has: 'Sent out once' }, 1.3); await o.w(700); await o.still(); } },
    ] },

  { id: 'mail', first: '“We close on Friday.”', who: 'A mail to Ana, 9:04 in the morning.<br>She sells seeds, and buys some of them there.', last: 'Friday can come.', note: ANA, needs: ['/v1/today/one'],
    see: 'A supplier writes to Ana that it closes on Friday. Seven of her seeds come from there. She gives an agent the search for new sources, and Tom the calls. In the evening seven answers wait for her, and she says yes to each.',
    before: async o => { for (const { key } of await rows(o.world, 'Upland Pulses')) await o.world.yes(key); await o.open('/pages/suppliers/upland-pulses'); await o.see('Upland Pulses'); },
    beats: [
      { seconds: 3.4, words: 'What comes from there? Seven seeds.',
        play: async o => { await o.w(500); await o.press({ css: 'button[aria-label*="panel" i]' }, 300); await o.press({ css: '[role=tab]', has: 'Links' }, 300); await o.see('Pages that link here'); await o.fr(`const e=[...document.querySelectorAll('#pan *')].find(e=>e.children.length===0&&e.textContent.trim()==='Pages that link here');e.scrollIntoView({block:'start'})`); await o.w(1300); await o.still(); } },
      { seconds: 5, words: 'An agent looks for others. Tom will call.',
        before: async o => { await o.world.does('ana', 'task.assign', { tasks: [{ name: 'calls', title: 'Call the new suppliers', goal: 'Can they send in January?', for: 'people/tom' }] }); await o.open('/tasks?view=board'); await o.see('Call the new suppliers'); },
        play: async o => { await o.press({ css: 'button', has: 'New task' }, 200); await o.type('Find new suppliers for these seven', 22); await o.press({ css: '[role=dialog] button', has: 'Whoever fits' }, 200); await o.press({ css: '[role=menuitem],[role=menuitemradio],[role=option]', has: 'stock' }, 200); await o.still(); await o.press('Give it', 250); await o.see('Find new suppliers'); } },
      { seconds: 5, words: 'In the evening, seven answers wait.', face: true,
        before: async o => {
          const { world } = o, all = await rows(world, 'Upland Pulses'); if (all.length !== 7) throw Error(`${all.length} come from Upland Pulses, and the words say seven`);
          const { held } = await world.does('stock', 'task.claim', {}), artifacts = [];
          for (const [n, { key }] of all.entries()) artifacts.push(await changed(world, key, 'suppliers/Upland Pulses', 'suppliers/' + SOURCES[n]));
          await world.does('stock', 'task.hand_in', { held, done: true, note: 'Each has a new source.', artifacts }); o.all = all;
          await o.open('/today'); await o.see('7 things wait');
        },
        play: async o => {
          await o.press({ css: 'a', has: 'Go through them' }, 250);
          for (const [n] of o.all.entries()) { if (n) await o.see(`${n + 1} of 7`); await o.w(n ? 60 : 900); if (!n) await o.still(); await (n ? o.key('y') : o.press({ css: '.review button', has: 'Yes' }, 120)); }
          await o.see('That is all');
        } },
    ] },

  { id: 'order', first: 'The order goes out at noon.', who: 'Ana sells seeds. This is what she buys for spring.', last: 'It nearly went out<br>wrong.', note: ANA,
    see: 'Ana is about to send the order for spring. It says that 340 g of one tomato are enough. Then she sees that this number has changed: 90 g are left. She corrects the order and says yes to it.',
    before: async o => {
      const { world } = o; await world.yes(KRIM); const held = await gives(world, 'penna', { name: 'order', title: 'Order for spring', goal: 'Say what we buy for spring.', inputs: [{ key: KRIM }] });
      await world.does('penna', 'task.hand_in', { held, done: true, note: 'Ready to read', artifacts: [{ key: ORDERED, artifact: page('Order for spring', ORDER) }] }); await world.yes(ORDERED);
      await o.open('/pages/' + ORDERED); await o.see('340 g'); if ((await o.said()).includes('Out of date')) throw Error('the order is out of date before anything changed');
    },
    beats: [
      { seconds: 2.8, words: '340 g are left. No need to buy.',
        play: async o => { await o.w(300); await o.near({ css: 'li', has: '340 g' }, 1.3); await o.w(900); await o.still(); } },
      { seconds: 4, words: 'Wait. Somebody weighed it: 90 g.', face: true,
        before: async o => { await o.world.does('stock', 'page.set', { key: KRIM, name: 'stock_g', was: '340', now: '90' }); await o.world.yes(KRIM); await o.open('/pages/' + ORDERED); await o.see('Out of date'); },
        play: async o => { await o.w(1100); await o.still(); await o.press({ css: '.old a', has: 'Black Krim' }, 300); await o.see('Germination'); await o.near({ css: 'button,[role=button]', is: '90' }, 1.3); await o.w(900); } },
      { seconds: 5, words: 'She corrects the order.',
        before: async o => { await o.open('/pages/' + ORDERED); await o.see('340 g'); },
        play: async o => { await o.choose({ css: 'li p', has: '340 g' }); await o.type(BUY, 26); await o.w(500); await o.still(); await o.until('it is saved', async () => (await o.world.page(ORDERED)).text.markdown.includes('Buy 250 g')); await o.until('she can say yes', async () => await o.isThere({ css: 'button', has: 'Look at' }) || await o.isThere({ css: 'button', has: 'Yes, take it' })); if (await o.isThere({ css: 'button', has: 'Look at' })) { await o.press({ css: 'button', has: 'Look at' }, 300); await o.w(700); } await o.press({ css: 'button', has: 'Yes, take it' }, 300); await o.see('Approved by'); } },
    ] },

  { id: 'mia', me: 'mia', first: '“Don’t you sell Harbour Red<br>any more?”', who: 'A customer asks for a tomato.<br>It is Mia’s first day in the shop.', last: 'Mia calls back,<br>and knows.', note: note('Mia and the shop are'), needs: ['/v1/do/thread.begin'],
    see: 'A customer asks Mia why the shop does not sell a tomato any more. It is her first day. Its page does not say, so she asks there. The answer comes with the tests that it is from, and she calls the customer back.',
    before: async o => { await o.open('/pages/varieties/harbour-red'); await o.see('We took it out'); },
    beats: [
      { seconds: 3, words: 'The page does not say why.',
        play: async o => { await o.w(300); await o.near({ css: '.ProseMirror p,article p,main p', has: 'We took it out' }, 1.3); await o.w(900); await o.still(); } },
      { seconds: 4.6, words: 'She will call back. First she asks.',
        play: async o => { await o.press({ css: 'input[aria-label="Add a comment"]' }, 100); await o.type('@stock why did we take this out?', 34); await o.still(); await o.key('Enter'); await o.w(300); } },
      { seconds: 4.4, words: 'The answer, and the tests it is from.', face: true,
        before: async o => {
          const { held } = await o.world.does('stock', 'task.claim', {}), { version } = await o.world.newest(TESTS);
          await o.world.does('stock', 'question.reply', { held, text: 'It failed two tests in a row: 64 percent came up in September, and 52 in October. For the same garden we name Black Krim.', rests_on: [{ key: TESTS, version }] }); await o.see('It failed two tests'); await o.W(4000);
        },
        play: async o => { await o.near({ css: '.th', has: 'It failed two tests' }, 1.2); await o.w(1500); await o.still(); } },
    ] },

  { id: 'monday', first: 'Monday. One number<br>looks wrong.', who: 'Ana was away for the weekend.<br>Her agents went on working.', last: 'Now the number<br>is right.', note: ANA, needs: ['/v1/today/one'],
    see: 'Ana comes back from a weekend. An agent wrote that only 61 of 100 seeds came up, and on Friday it was 93. She sends it back with one sentence. The agent had read the wrong line, and brings the right number. She says yes.',
    before: async o => {
      const { world } = o; await world.yes(BEAN); o.held = await gives(world, 'reporter', { name: 'tests', title: 'Write in the new tests', goal: 'Write the newest test onto each page.', needs_yes: true, scope: 'varieties', inputs: [{ key: BEAN }] });
      await world.does('reporter', 'task.hand_in', { held: o.held, done: true, note: 'From the list of Saturday.', artifacts: [await changed(world, BEAN, 'germination: 93', 'germination: 61')] });
      await o.open('/today'); await o.press({ css: 'main a', has: 'Look at it' }); await o.see('Blue Lake', '.review-main');
    },
    beats: [
      { seconds: 3.2, words: '93 on Friday. Now only 61?',
        play: async o => { await o.w(1500); await o.still(); } },
      { seconds: 4.6, words: 'She sends it back with one sentence.',
        play: async o => { await o.press({ css: 'button', has: 'No, and say why' }, 150); await o.type('On Friday it was 93. Is this the right line?', 30); await o.still(); await o.press('Send back', 300); } },
      { seconds: 4.4, words: 'It had read the wrong line. 92.', face: true,
        before: async o => {
          const { held } = await o.world.does('reporter', 'task.claim', {});
          await o.world.does('reporter', 'task.hand_in', { held, done: true, note: 'I had read the line below, which is another bean. This one has 92.', artifacts: [await changed(o.world, BEAN, 'germination: 61', 'germination: 92')] });
          await o.open('/today'); await o.press({ css: 'main a', has: 'Look at it' }); await o.see('92', '.review-main');
        },
        play: async o => { await o.w(1500); await o.still(); await o.press({ css: '.review button', has: 'Yes' }, 300); await o.see('That is all'); } },
    ] },

  { id: 'lunch', boxed: 'stock', first: '“No, not that one!”', who: 'At lunch, Ana looks at what her agent is doing.', last: 'Caught at lunch,<br>not on Friday.', needs: ['/v1/do/message.write'],
    note: 'Ana and her company are invented. A script plays the agent, its container and its model. The program that stops it is real.',
    see: 'At lunch Ana sees that an agent counts the tomatoes, and she meant the peas. She stops it, writes what she meant, and it goes on with the peas.',
    before: async o => {
      await o.world.does('ana', 'task.assign', { tasks: [{ name: 'count', title: 'Count what is left', goal: 'Count what is left for spring, and write it down.', for: 'agents/stock', needs_yes: true }] });
      await box(o.world, 'stock'); await o.open('/agents/stock'); await o.see('At work', 'body', 60000); await o.until('its steps', () => o.isThere({ css: 'details.live summary' })); await o.W(6000);
    },
    beats: [
      { seconds: 3.4, words: 'It counts tomatoes. She meant the peas.',
        play: async o => { await o.press({ css: 'details.live summary' }, 300); await o.see('tomatoes', 'details.live', 15000); await o.w(900); await o.still(); } },
      // The words come from the runner, after it has ended the work. The film cuts what is longer than a moment.
      { seconds: 3.4, words: 'She stops it.',
        play: async o => { await o.press('Stop', 300); await o.see('Has not stopped yet'); await o.w(600); await o.quiet(() => o.see('Stopped by you', 'body', 60000)); await o.w(500); await o.still(); } },
      { seconds: 3.6, words: 'She says what she meant.',
        play: async o => { await o.press({ css: 'textarea[aria-label="Write to stock"]' }, 100); await o.type('I meant the peas, not the tomatoes.', 32); await o.still(); await o.key('Enter'); await o.see('I meant the peas'); } },
      { seconds: 3.4, words: 'It goes on, with the peas.', face: true,
        before: async o => { await o.see('At work', 'body', 60000); await o.until('it reads what she wrote', () => o.isThere({ css: 'details.live summary', has: 'Reads a message' }), 60000); await o.W(6000); },
        play: async o => { if (!(await o.said('details.live')).includes('python3')) await o.press({ css: 'details.live summary' }, 300); await o.see('peas', 'details.live', 15000); await o.w(900); await o.still(); } },
    ] },
];
