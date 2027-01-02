// The invented company of the film, on a fresh server that only this computer reaches. A script plays the agents.
// What it does goes through the same doors as for anybody: the page that makes a space, the command line and /v1.
import { spawn, execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { randomBytes } from 'node:crypto';
import fernhill from './companies/fernhill.mjs';
import { teams } from './teams.mjs';

export const W = ms => new Promise(go => setTimeout(go, ms));
export async function until(what, find, time = 30000) {
  for (const end = Date.now() + time; ;) {
    let got; try { got = await find(); } catch { got = null; }
    if (got) return got;
    if (Date.now() > end) throw Error('never: ' + what);
    await W(80);
  }
}

/** All that the script may do as an agent, beside reading. Not `work.tell`, and no message that says "stopped": those are the words of a runner. */
const notes = { fernhill };
const AGENT_MAY = ['page.set', 'page.save', 'task.claim', 'task.hand_in', 'question.reply', 'brief.suggest', 'task.ask', 'plan.give', 'page.trash', 'kind.change'].map(act => '/v1/do/' + act);

export class World {
  constructor({ dir, program, port, team = 'fernhill' }) {
    this.team = teams[team]; if (!this.team) throw Error(`there is no team ${team}. There are ${Object.keys(teams).join(', ')}.`);
    /** The person whose screen the film shows. */
    this.me = this.team.person.toLowerCase();
    Object.assign(this, { dir, program, port, keys: {}, people: [this.me], at: `http://127.0.0.1:${port}`, company: dir + '/' + team });
    /** The master key of this film's invented vault. A Mac would ask its login Keychain for a new item in every fresh
     * folder before it fell back to a key file; this keeps a film to 127.0.0.1 and out of the owner's Keychain. */
    this.vaultKey = randomBytes(32).toString('hex');
  }

  env(more = {}) { return { PATH: '/usr/bin:/bin', HOME: this.dir + '/home', TMPDIR: this.dir + '/tmp', LANG: 'en_US.UTF-8', FACTKEEP_VAULT_KEY: this.vaultKey, ...more }; }
  start(...args) {
    this.server = spawn(this.program, ['server', ...args, '--listen', `127.0.0.1:${this.port}`], { env: this.env() });
    this.said = ''; for (const out of [this.server.stdout, this.server.stderr]) out.on('data', d => this.said += d);
    this.server.on('exit', code => this.ended = `the server ended (${code}): ${this.said}`);
  }
  stop() { this.runner?.kill(); this.server?.kill(); }

  /** One question or one act, as the person or the agent `who`. */
  async ask(who, where, body) {
    if (body && !this.people.includes(who) && !AGENT_MAY.includes(where)) throw Error(`the script may not do ${where} as ${who}. It may only write, answer and hand in, as an agent does. What the program says has to come from the program.`);
    const got = await fetch(this.at + where, { method: body ? 'POST' : 'GET', headers: { authorization: `Bearer ${this.keys[who]}`, 'x-factkeep-instance': 'film-' + who, ...(body && { 'content-type': 'application/json' }) }, ...(body && { body: JSON.stringify(body) }) });
    const said = await got.text();
    if (!got.ok) throw Error(`${who} ${where}: ${got.status} ${said.slice(0, 600)}`);
    return said ? JSON.parse(said) : null;
  }
  does(who, act, body) { return this.ask(who, '/v1/do/' + act, body); }
  /** Whether the program knows an address. A film of an older program leaves out what it cannot do. */
  async knows(where) { const { paths } = await this.ask(this.me, '/v1/openapi.json'); return where in paths; }
  page(key) { return this.ask(this.me, '/v1/page?key=' + encodeURIComponent(key)); }
  /** The person reads the newest version of a page and says yes to it. */
  async yes(key) { const { version, shown } = await this.newest(key); return this.does(this.me, 'page.decide', { key, saw: version, act: 'approve', ...(shown && { shown }) }); }
  async newest(key) { const page = await this.page(key); return { version: page.version ?? page.now?.version, shown: page.shown }; }

  read(file) { return fs.readFileSync(path.join(this.company, file), 'utf8'); }
  writeBytes(file, bytes) { fs.writeFileSync(path.join(this.company, file), bytes); }
  write(file, text) { const to = path.join(this.company, file); fs.mkdirSync(path.dirname(to), { recursive: true }); fs.writeFileSync(to, text); }
  run(args, input, more) { return execFileSync(this.program, args, { cwd: this.company, env: this.env(more), input, encoding: 'utf8' }); }

  /** One command, as an agent types it in its own window. */
  as(name, ...args) { return this.run(args, undefined, { FACTKEEP_KEY: this.keys[name], FACTKEEP_STORE: this.at }); }

  /** One more person of the team, who may work and not approve. */
  async join(name) { this.keys[name] = /fk_[\w-]+/.exec(JSON.stringify(await this.does(this.me, 'key.add', { name: 'people/' + name, role: 'work' })))[0]; this.people.push(name); }

  /** A new space with nobody in it but one person. */
  async begin() {
    fs.rmSync(this.dir, { recursive: true, force: true }); for (const d of ['home', 'tmp']) fs.mkdirSync(`${this.dir}/${d}`, { recursive: true });
    const { person, space, folder } = this.team;
    for (const [at, text] of Object.entries(notes[folder])) { const file = path.join(this.company, at); fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, text); }
    this.start('new', this.dir + '/team');
    const code = await until('the link', () => /\/begin#(\S+)/.exec(this.said)?.[1] ?? (this.ended && Promise.reject()));
    const made = await fetch(this.at + '/begin', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', origin: this.at }, body: new URLSearchParams({ code, name: person, space }), redirect: 'manual' });
    this.keys[this.me] = /fk_[\w-]+/.exec(await made.text())?.[0]; if (!this.keys[this.me]) throw Error(`no key for ${person}: ` + made.status);
    this.run(['login', this.at], this.keys[this.me] + '\n');
  }
  /** The same with their agents, and with their folder, if `isIn`. */
  async make(isIn = true) {
    await this.begin(); const { folder, asks, never } = this.team, agents = { ...this.team.agents, ...(this.boxed && this.team.boxed) };
    // No agent comes in before a person said yes to its handbook. admin hands them in.
    const admin = { FACTKEEP_AGENT: 'agents/admin' }; this.run(['login', '--as', 'agents/admin'], undefined, admin);
    for (const [name, job] of Object.entries(agents)) {
      this.offer(name, `# ${name}\n\n## Role\n\n${job}\n\n## What I ask first\n\n- ${asks}\n\n## What I never do\n\n- ${never}\n`);
      await this.yes('agents/' + name);
      // An agent on a runner logs in there by itself, and a name has only one login of an agent.
      if (name === this.boxed) continue;
      this.keys[name] = /fk_[\w-]+/.exec(JSON.stringify(await this.does(this.me, 'key.add', { name: 'agents/' + name, role: 'work' })))[0];
    }
    fs.writeFileSync(this.dir + '/keys.json', JSON.stringify(this.keys), { mode: 0o600 });
    if (!isIn) return;
    this.suggest(); await this.yes('sys/folders/' + folder); this.sync();
  }
  /** The first agent says what may come in from the folder. */
  suggest() { const { folder, parts } = this.team; return this.run(['folder', 'suggest', folder, '.', ...Object.entries(parts).flatMap(([from, to]) => ['--part', `${from}=${to}`])], undefined, { FACTKEEP_AGENT: 'agents/admin' }); }
  /** The first agent hands in the handbook of a new agent. It waits for a yes. */
  offer(name, text) { const book = `${this.dir}/tmp/${name}`; fs.mkdirSync(book); fs.writeFileSync(book + '/AGENTS.md', text); this.run(['artifact', 'put', 'agents/' + name, book, '--title', name], undefined, { FACTKEEP_AGENT: 'agents/admin' }); }
  /** One round between the folder and the space, as the first agent does it. */
  sync() { return this.run(['folder', 'sync', this.team.folder, '.'], undefined, { FACTKEEP_AGENT: 'agents/admin' }); }
}
