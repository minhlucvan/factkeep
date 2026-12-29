// A real runner on this computer, with stand-ins for the container program, the harness and the model. So Stop goes the whole
// way: from the button to the runner, which ends the work and says so. That a real container ends is not shown here.
// The steps are those of `World` in crates/cli/tests/server/boxed.rs and `with_page` in boxed_talk.rs.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';

const HERE = import.meta.dirname, KIT = path.join(HERE, '../../kits/dsh/dsh'), BUNDLE = 'plugins/dsh';
const image = digit => 'sha256:' + digit.repeat(64);

/** Puts the agent `name` on a runner, and starts it. */
export async function box(world, name) {
  if (!fs.existsSync(KIT)) throw Error(`there is no ${KIT}. This story needs the plugin that runs DeepAgent.`);
  const agent = 'agents/' + name, admin = { FACTKEEP_AGENT: 'agents/admin' }, place = world.dir + '/box', settings = world.dir + '/home/.config/factkeep/runner.toml';
  fs.mkdirSync(place);

  // A person says yes to the plugin and to the page that names it, and this computer allows it.
  world.run(['artifact', 'put', BUNDLE, KIT], undefined, admin); await world.yes(BUNDLE);
  const book = `${world.dir}/tmp/${name}`, { version } = await world.newest(agent);
  fs.writeFileSync(book + '/agent.toml', `runs = "${BUNDLE}"\n`);
  world.run(['artifact', 'put', agent, book, '--title', name, '--saw', String(version)], undefined, admin); await world.yes(agent);
  // The computer that runs it is a member too, with a page that a person read.
  const mac = `${world.dir}/tmp/mac`; fs.mkdirSync(mac); fs.writeFileSync(mac + '/AGENTS.md', '# mac\n\n## Role\n\nThis computer runs the agents that have no window.\n');
  world.run(['artifact', 'put', 'agents/mac', mac, '--title', 'mac'], undefined, admin); await world.yes('agents/mac');
  world.run(['login', '--as', agent]); world.run(['login', '--as', 'agents/mac']);
  const { version: seen } = await world.newest(BUNDLE); world.run(['runner', 'allow', BUNDLE, '--saw', String(seen)]);

  // It counts tokens and says nothing else.
  const model = http.createServer((q, a) => { q.resume(); q.on('end', () => { a.setHeader('content-type', 'application/json'); a.end('{"usage":{"input_tokens":50,"output_tokens":20}}'); }); });
  await new Promise(go => model.listen(0, '127.0.0.1', go)); model.unref();
  fs.appendFileSync(settings, `env = { MODEL_KEY = "invented-model-key" }

[agents."${agent}"]
harness = "${BUNDLE}"
image = "${image('1')}"
proxy = "${image('2')}"
model = "small"
model_at = "http://127.0.0.1:${model.address().port}"
key = "MODEL_KEY"
tokens_per_day = 5_000_000
takes = "every task for it"
`);

  fs.writeFileSync(place + '/docker', `#!/bin/sh\nexec python3 '${HERE}/box/docker.py' "$@"\n`, { mode: 0o700 });
  const log = fs.openSync(place + '/runner.log', 'w');
  world.runner = spawn(world.program, ['runner'], { cwd: world.company, stdio: ['ignore', log, log], env: world.env({ FACTKEEP_AGENT: 'agents/mac', PATH: `${place}:/usr/bin:/bin`, FILM_PLACES: JSON.stringify([place, world.program, HERE + '/box/harness.py']) }) });
}
