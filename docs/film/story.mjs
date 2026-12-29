// The films of the README, one job each, as in SCRIPT.md. All of them happen in the invented vault in companies/fernhill. What an
// agent does is written here, because no model is there to find the words, and it goes to the server with the login of that agent.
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

/** `first` is the job, `who` is what a person says, and `last` is the result. `needs` are the addresses that the program must have. */
export const flows = [
  { id: 'main', isBare: true, most: 3e6, side: ['Customers', 'Inbox', 'Suppliers'], first: 'Your folder of notes,<br>looked after by agents.', who: 'Also if it is an Obsidian vault.', last: 'Your files stay yours.', note: NOTE,
    see: 'A folder of notes on a computer, and beside it the app. An agent suggests what comes in, and a person says yes. Each note is a page now, with its links. An agent files the notes of the inbox, and the files move in the folder too. What changed waits, and the person says yes to a new price.',
    before: async o => { await o.folder(); await o.open('/today'); },
    beats: [
      { seconds: 3, words: 'Your agent looks at your folder.',
        play: async o => {
          const line = 'factkeep folder look .', said = o.world.run(line.split(' ').slice(1), undefined, { FACTKEEP_AGENT: 'agents/admin' }).split('\n').slice(0, 7).join('\n').replaceAll('`', '');
          await o.st('file', 'The window of your agent', '$ ' + line); await o.w(700); await o.st('file', 'The window of your agent', `$ ${line}\n${said}\n…`); await o.w(1200); await o.still(); } },
      { seconds: 3, words: 'You say what may come in.',
        before: async o => { await o.st('file'); o.world.suggest(); await o.open('/w/sys/folders/fernhill'); await o.see('fernhill'); },
        play: async o => { await o.w(1200); await o.still(); await o.press({ css: 'main button', has: 'Yes' }, 400); } },
      { seconds: 3.6, words: 'Each note is a page, and the links work.', face: true,
        before: async o => { await o.until('the yes counts', async () => (await o.world.ask('ana', '/v1/beginning')).folders[0].approved); o.world.sync(); await o.open('/pages/notes/customers/north-quay-marina'); await o.see('Ruth Ellery'); },
        play: async o => { await o.w(800); await o.still(); await o.press({ css: 'main .men', has: 'Offer for North Quay' }, 300); await o.see('4,140'); await o.w(900); } },
      { seconds: 4, words: '“Sort my inbox notes and link them.”',
        before: async o => { await o.world.yes(CELLS); await o.open('/tasks?view=board'); await o.see('New task'); },
        play: async o => { await o.press({ css: 'button', has: 'New task' }, 200); await o.type('Sort my inbox notes and link them.', 18); await o.press({ css: '[role=dialog] button', has: 'Whoever fits' }, 200); await o.press({ css: '[role=menuitem],[role=menuitemradio],[role=option]', has: 'keeper' }, 200); await o.still(); await o.press('Give it', 250); } },
      { seconds: 3.4, words: 'The notes find their place. So do the files.',
        before: async o => { await files(o.world); await o.open('/pages/notes/products/bilge-sensor'); await o.see('New:'); },
        play: async o => { await o.w(500); o.world.sync(); await o.folder(...FILED.map(([name]) => name), 'Products', 'Meetings'); await o.w(1700); await o.still(); } },
      { seconds: 4, words: 'What changed waits for your yes.',
        before: async o => { await o.folder(); await o.open('/today'); await o.see('5 things wait'); },
        play: async o => { await o.w(500); await o.press({ css: 'main a', has: 'Ardent Cells' }, 300); await o.see('13.20', '.review'); await o.w(1300); await o.still(); await o.press({ css: '.review button', has: 'Yes' }, 300); await o.w(700); } },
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
        play: async o => { await o.see('sign it'); await o.mouse({ css: 'button', has: 'Yes, sign it' }); await o.w(900); await o.still(); await o.press({ css: 'button', has: 'Yes, sign it' }, 400); await o.w(900); } },
    ] },
];
