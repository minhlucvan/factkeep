import type { ReactNode } from "react";

import type { ProfileView, ProfilesView } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import type { SignName } from "../../design/signs.tsx";
import { OpenWithProfile, ProfileMenu } from "../access/index.ts";
import { limitsOf, pageAddressOf, type BroughtPage, type Harnessed } from "../harness/index.ts";
import type { One } from "../people/index.tsx";
import { To } from "../link.tsx";
import { AGENTS, PROFILES } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { nameOf, sentence, whyOf } from "../words.ts";
import { whenAsks } from "../when-asks.ts";
import type { Asked } from "./asked.ts";
import { Tokens } from "./state.tsx";

const LEAVE: Record<string, string> = { no: "no", asks: "asks first", alone: "alone" };

/** What a person decided about an agent. Its limits are set at its computer, and can only be read here. */
export function ItsSettings({ one: { line, works }, run, runs, asked, profile, profiles, onTrial }: { one: One; run: Harnessed | undefined; runs: BroughtPage | undefined; asked: readonly Asked[]; profile?: ProfileView; profiles?: ProfilesView; onTrial: (() => void) | undefined }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  if (!line) return null;
  const { seat, trial, stands } = line;
  const profileName = profile?.name ?? line.profile_name;
  const routeName = profile?.route?.name;
  const assign = async (key: string) => {
    try {
      await space.act("/v1/do/agent.profile.set", { agent: line.agent, profile: key }, [AGENTS, PROFILES]);
      const target = profiles?.profiles.find((one) => one.key === key)?.name ?? (key === "default" ? "Default" : key);
      say({ says: `${nameOf(line.agent)} uses ${target} now.` });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const profileRow: Property | false = profileName
    ? {
        id: "profile",
        name: "Profile",
        sign: "shield",
        value: (
          <span className="with">
            <bdi>{profileName}</bdi>
            {routeName && <span className="soft"> · {routeName}</span>}
            {profiles?.may_manage === true && profile && <ProfileMenu at={profile.key} profiles={profiles.profiles} canChange onChoose={(key) => void assign(key)} />}
          </span>
        ),
      }
    : false;
  const keyRow: Property | false = profile
    ? {
        id: "key",
        name: "Model key",
        sign: "key",
        value: !profile.route
          ? "No model route yet."
          : profile.key_ready
            ? "Saved. The router adds it to model calls; the agent never sees it."
            : "A provider in its route has no key yet. Add it in Vault.",
      }
    : false;
  const launchRow = ((): Property | false => {
    const id = line.seat.runs ?? line.program;
    const program = id === "claude-code" ? "claude" : id === "codex" ? "codex" : undefined;
    if (!program || !profile || !profile.route || !profile.key_ready) return false;
    if ((program === "claude" ? "anthropic" : "openai") !== profile.route.door) return false;
    return { id: "launch", name: "In a window", sign: "window", value: <OpenWithProfile profile={profile.key} name={profile.name} program={program} kind="line" /> };
  })();
  const uses = run?.work.uses;
  // The tokens of a day stand beside those of today.
  const [first, others] = limitsShown(uses ? limitsOf(uses).slice(1) : []);
  const takes = seat.place === "writes";
  const all: (Property | false)[] = [
    profileRow,
    keyRow,
    launchRow,
    row("starts", "Starts", "sun", [
      ...asked.flatMap(({ starts }) => starts).map(({ how, stopped }) => (stopped ? `${whenAsks(how)}: stopped. ${sentence(stopped.why)}` : whenAsks(how))),
      run ? (takes ? "When a task or a message for it comes, while its computer is on" : "When a message comes, while its computer is on") : seat.window ? `When ${takes ? "a task" : "a question"} for it comes, while its window is open` : "When admin needs it",
    ]),
    row("may", "May", "shield", [takes ? "Read everything here, and write" : "Read everything here, and write nothing", ...Object.entries(seat.tools).map(([tool, leave]) => <><bdi>{tool}</bdi>: {LEAVE[leave] ?? leave}</>)]),
    runs !== undefined && row("computer", "Computer", "window", [<>{run?.work.computer && <><bdi>{run.work.computer}</bdi> </>}<To to={pageAddressOf(runs)}>All computers of {runs.title}</To></>]),
    uses !== undefined && row("limit", "Limit", "chip", [<>Used today: <Tokens key="now" line={run!} /></>, ...first, <details className="its-more"><summary>All limits</summary><ul className="its-lines">{others.map((one) => <li key={one}>{one}</li>)}</ul></details>]),
    works?.owner != null && row("owner", "Looked after by", "person", [<bdi>{nameOf(works.owner)}</bdi>]),
    line.approved !== undefined && stands !== "out" && row("trial", "On trial", "clock", [trial ? `${trial.good} of ${trial.results} good` : <>No {onTrial && <Button kind="quiet" onClick={onTrial}>Put it on trial</Button>}</>]),
  ];
  return (
    <>
      <Properties all={all.filter((one) => one !== false)} />
      {!run && Object.keys(seat.tools).length > 0 && (
        <p className="soft small">For the agent this is an instruction and no lock. With our plugin, Claude Code also refuses what is set to no.</p>
      )}
    </>
  );
}

/** The two limits that stop its work most often stand there, and a press shows the others. */
function limitsShown(all: ReturnType<typeof limitsOf>): [string[], string[]] {
  const words = all.map(({ name, value }) => `${name}: ${value}`);
  return [words.slice(0, 2), words.slice(2)];
}

const row = (id: string, name: string, sign: SignName, lines: readonly ReactNode[]): Property => ({
  id,
  name,
  sign,
  value: lines.length === 1 ? lines[0] : <ul className="its-lines">{lines.map((one, at) => <li key={at}>{one}</li>)}</ul>,
});
