// A real runner on this computer, with the real wall of macOS around the agent. Only the agent is played, by box/stand-in. So
// Stop goes the whole way: from the button to the runner, which ends the work and says so. Needs a Mac.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const HERE = path.join(import.meta.dirname, 'box'), BUNDLE = 'plugins/dsh';

/** Puts the agent `name` on a runner, and starts it. */
export async function box(world, name) {
  const agent = 'agents/' + name, admin = { FACTKEEP_AGENT: 'agents/admin' }, mac = { FACTKEEP_AGENT: 'agents/mac' }, place = world.dir + '/box', settings = path.join(world.dir, 'home', '.config', 'factkeep', 'runner.toml');
  // The runner lets the agent read the folder of its program. So that one is apart from the home folder and all else.
  const program = place + '/stand-in', kit = place + '/dsh'; for (const at of [program, kit]) { fs.mkdirSync(at, { recursive: true }); fs.writeFileSync(at + '/lock.json', '{}\n'); }
  fs.copyFileSync(HERE + '/stand-in', program + '/stand-in'); fs.chmodSync(program + '/stand-in', 0o700); fs.copyFileSync(HERE + '/plugin.toml', kit + '/plugin.toml');

  // A person says yes to the plugin and to the page that names it, and this computer allows it.
  world.run(['artifact', 'put', BUNDLE, kit], undefined, admin); await world.yes(BUNDLE);
  const book = `${world.dir}/tmp/${name}`, { version } = await world.newest(agent);
  fs.writeFileSync(book + '/agent.toml', `runs = "${BUNDLE}"\n`);
  world.run(['artifact', 'put', agent, book, '--title', name, '--saw', String(version)], undefined, admin); await world.yes(agent);
  // The computer that runs it is a member too, with a page that a person read.
  world.offer('mac', '# mac\n\n## Role\n\nThis computer runs the agents that have no window.\n'); await world.yes('agents/mac');
  world.run(['login', '--as', agent]); world.run(['login', '--as', 'agents/mac']);
  const { version: seen } = await world.newest(BUNDLE); world.run(['runner', 'allow', BUNDLE, '--saw', String(seen)]);

  // Nothing listens at the address of the model, and nothing calls it.
  fs.appendFileSync(settings, `env = { MODEL_KEY = "invented" }

[agents."${agent}"]
harness = "${BUNDLE}"
programs = ["${fs.realpathSync(program)}"]
model = "small"
model_at = "http://127.0.0.1:9"
key = "MODEL_KEY"
tokens_per_day = 100_000
takes = "every task for it"
`); fs.chmodSync(settings, 0o600);

  // The program tries its walls here. It ends with an error if one does not hold, and then there is no film.
  const held = world.run(['runner', 'check'], undefined, mac); fs.writeFileSync(place + '/check.txt', held);
  if (!held.includes('held')) throw Error('the walls were not tried: ' + held);
  const log = fs.openSync(place + '/runner.log', 'w');
  world.runner = spawn(world.program, ['runner'], { cwd: world.company, stdio: ['ignore', log, log], env: world.env(mac) });
}
