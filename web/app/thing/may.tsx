import type { Agents, Reviewed } from "../../client/shapes.ts";
import { AGENTS } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import type { FileAt } from "./rules.ts";

type Seat = Agents["agents"][number]["seat"];

const PLACE: Record<Seat["place"], string> = {
  sees: "It reads, and answers questions. It writes nothing. The server holds it to this.",
  writes: "It reads, does tasks and writes pages. It can never say yes. The server holds it to this.",
};
const LEAVE: Record<string, string> = { no: "no", asks: "asks a person first", alone: "by itself" };
/** The file of its folder in which it stands for programs. */
const WRITTEN_IN = "agent.toml";

/** What an agent may do, in words, before a person says yes to it. The server tells what counts now, and before the first yes
 * what waits. What a newer version makes of that stands in its own file, below. */
export function MayDo({ review: { key, version }, files }: { review: Pick<Reviewed, "key" | "version">; files: readonly FileAt[] }) {
  const { value } = useAnswer<Agents>(AGENTS);
  const line = value?.agents.find(({ agent }) => agent === key);
  if (!line) return null;
  const isOfThis = (line.approved ?? line.waits) === version;
  const own = files.find(({ path }) => path === WRITTEN_IN);
  return (
    <section aria-label="What it may do">
      <h2>What it may do</h2>
      {!isOfThis && <p className="soft">{line.approved === undefined ? `Version ${line.waits}, the newest one, says:` : `Version ${line.approved}, which counts now, says:`}</p>}
      <SeatWords seat={line.seat} />
      {!isOfThis && <p>{!own ? "This version says nothing about it." : own.change ? `This version changes that. Read its ${WRITTEN_IN} below before you decide.` : `What this version says stands in its ${WRITTEN_IN} below.`}</p>}
    </section>
  );
}

export function SeatWords({ seat: { place, tools } }: { seat: Pick<Seat, "place" | "tools"> }) {
  const all = Object.entries(tools);
  return (
    <>
      <p>{PLACE[place]}</p>
      {all.length ? (
        <>
          <ul aria-label="Tools">
            {all.map(([tool, leave]) => (
              <li key={tool}>
                <bdi>{tool}</bdi>: <bdi>{LEAVE[leave] ?? leave}</bdi>
              </li>
            ))}
          </ul>
          <p className="soft small">For its tools this is an instruction and no lock. Claude Code with our plugin refuses what is set to no. Without the plugin, nothing reminds it.</p>
        </>
      ) : (
        <p className="soft">Its folder says nothing about tools on its computer.</p>
      )}
    </>
  );
}
