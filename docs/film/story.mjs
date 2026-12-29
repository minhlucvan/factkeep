// The films of the README, one job each, as in SCRIPT.md. All of them happen in the invented vault in companies/fernhill.mjs. What an
// agent does is written here, because no model is there to find the words, and it goes to the server with the login of that agent.
import { box } from './box.mjs';

const NOTE = 'An invented company. A script plays the agents. The program is real.';
const page = (title, markdown) => ({ _artifact: { title, body: { markdown } } });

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
async function files(world) {
  const { held } = await world.does('keeper', 'task.claim', {}), artifacts = [];
  for (const [name, to] of FILED) world.as('keeper', 'mv', 'notes/inbox/' + place(name), `notes/${to}/${place(name)}`);
  for (const [name, , at] of FILED) {
    const key = 'notes/' + at, { version, text } = await world.page(key), now = key === CELLS ? text.markdown.replace('price: 11.40', 'price: 13.20') : text.markdown;
    artifacts.push({ key, saw: version, artifact: page(text.title, `${now.trimEnd()}\n\nNew: [[${name}]]\n`) });
  }
  await world.does('keeper', 'task.hand_in', { held, done: true, note: 'Five notes filed, each with a link.', artifacts });
}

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
/** A person opens the window for a new task, and picks who does it. */
async function asks(o, agent) {
  await o.press({ css: 'button', has: 'New task' }, 200); await o.press({ css: '[role=dialog] button', has: 'Whoever fits' }, 200);
  await o.press({ css: '[role=menuitem],[role=menuitemradio],[role=option]', has: agent }, 200);
}
/** They say what they want, and give it. */
async function says(o, words) { await o.press({ css: '[role=dialog] textarea' }, 100); await o.type(words, 22); await o.w(300); await o.still(); await o.press('Give it', 250); }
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
async function costs(world, title, was, now, wasAll, nowAll) {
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
        before: async o => { await o.world.yes(CELLS); await o.open('/today'); await asks(o, 'keeper'); },
        play: async o => { await says(o, 'Sort my inbox notes and link them.'); } },
      { seconds: 3, words: 'The notes find their place. So do the files.',
        before: async o => { await files(o.world); await o.open('/pages/notes/products/bilge-sensor'); await o.see('New:'); },
        play: async o => { await o.w(500); o.world.sync(); await o.folder(...FILED.map(([name]) => name), 'Products', 'Meetings'); await o.w(1700); await o.still(); } },
      { seconds: 4, words: 'What changed waits for your yes.',
        before: async o => { await o.folder(); await o.open('/today'); await o.see('5 things wait'); },
        play: async o => { await o.w(500); await o.press({ css: 'main a', has: 'Ardent Cells' }, 300); await o.see('13.20', '.review'); await o.w(1300); await o.still(); await o.press({ css: '.review button', has: 'Yes' }, 300); await o.w(700); await counts(o, CELLS); } },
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
        play: async o => { await o.see('sign it'); await o.mouse({ css: 'button', has: 'Yes, sign it' }); await o.w(900); await o.still(); await o.press({ css: 'button', has: 'Yes, sign it' }, 400); await o.w(900); await o.see('All steps are done'); } },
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
    before: async o => { await o.world.yes(CELLS); await o.folder(); await o.open('/today'); await asks(o, 'keeper'); },
    beats: [
      { seconds: 3.4, words: 'Five loose notes, and one sentence.', play: async o => { await says(o, 'Sort my inbox notes and link them to what we have.'); } },
      { seconds: 3.4, words: 'Each note finds its place. So does its file.', face: true,
        before: async o => { await files(o.world); await o.open('/pages/notes/customers/gull-point-sailing-school'); await o.see('New:'); },
        play: async o => { await o.w(500); o.world.sync(); await o.folder(...FILED.map(([name]) => name), 'Products', 'Meetings'); await o.w(1400); await o.still(); } },
      { seconds: 2.6, words: 'And a link leads there.', play: async o => { await o.folder(); await o.mouse({ css: 'main .men', has: 'Gull Point rang' }); await o.w(500); await o.still(); await o.press({ css: 'main .men', has: 'Gull Point rang' }, 300); await o.see('Gull Point rang', 'main h1,main'); await o.w(600); } },
    ] },

  { id: 'hire', first: 'Hire an agent.', who: 'You say: “I need someone who looks after our suppliers.”', last: 'It works by the words<br>that you approved.', note: NOTE,
    see: 'A person describes an agent for the suppliers. The agent admin writes its handbook, and the handbook waits for a yes.',
    before: async o => { await o.open('/today'); await o.press({ css: 'a', has: 'Members' }, 500); await o.press({ css: 'button', has: 'Invite' }, 300); },
    beats: [
      { seconds: 4, words: 'You say what it should take care of.',
        play: async o => { await o.press({ css: 'button', has: 'Describe it' }, 300); await o.type('our suppliers', 45); await o.w(300); await o.still(); await o.press({ css: 'button', has: 'Let admin prepare it' }, 300); await o.w(700); } },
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
        before: async o => { await o.open('/today'); await asks(o, 'keeper'); },
        play: async o => { await says(o, 'Bring our costs up to date.'); } },
      { seconds: 3.4, words: 'You read it, and approve it.',
        before: async o => { await costs(o.world, null, '11.40', '13.20', '36.90', '38.70'); await o.open('/today'); await o.see('What a sensor costs us', 'main'); },
        play: async o => {
          await o.press({ css: 'main a', has: 'What a sensor costs us' }, 300); await o.see('38.70', '.review'); await o.w(900); await o.still(); await o.press({ css: '.review button', has: 'Yes' }, 300); await o.w(700);
          await counts(o, COST); } },
    ] },

  { id: 'ask', first: 'Ask your company.', who: 'You say: “What did we promise this customer?”', last: 'An answer,<br>and where it comes from.', note: NOTE,
    see: 'On the page of a customer a person asks what was promised. An agent answers, and names the notes of the meeting.',
    before: async o => { await o.open('/pages/' + QUAY); await o.see('Ruth Ellery'); },
    beats: [
      { seconds: 4, words: 'You ask on the page of the customer.',
        play: async o => { await o.w(400); await o.press({ css: 'input[aria-label="Add a comment"]' }, 100); await o.type('@keeper what did we promise them?', 30); await o.still(); await o.key('Enter'); await o.w(400); } },
      { seconds: 4.4, words: 'The answer names the pages it is from.', face: true,
        // The small message of the app would lie over the answer.
        before: o => o.until('the small message to go', () => o.fr(`return !document.body.innerText.includes('keeper is asked.')`)),
        play: async o => {
          const { world } = o, { held } = await world.does('keeper', 'task.claim', {}), of = async key => ({ key, version: (await world.newest(key)).version });
          await world.does('keeper', 'question.reply', { held, text: 'If a sensor fails, a new one within two days, free until the end of June. Tom comes for a day. All 60 are there before 15 February.', rests_on: [await of(MEETING), await of(OFFER)] });
          await o.see('within two days'); await o.w(1500); await o.still(); } },
      { seconds: 2.6, words: 'You look it up.', play: async o => { await o.press({ css: 'main a', has: 'North Quay, 18 November' }, 300); await o.see('We promised'); await o.w(900); await o.still(); } },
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
