import { Paste } from "../../design/paste.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { To } from "../link.tsx";
import { LOOKS } from "../looks.ts";
import { harnessOf } from "../questions.ts";
import { useGoing, useSpace } from "../using.tsx";
import { ago, nameOf } from "../words.ts";
import { notYet, pageAddressOf, standOf, useAskingAgain, useHarnessed, useJob, whyStopped, type BroughtPage, type Harnessed, type Stand } from "../harness/index.ts";
import { State, Tokens } from "./state.tsx";
import "./harness.css";

/** So often a list asks what the agents do now, in milliseconds. */
const LOOKS_AGAIN = 10_000;

/** A page that a plugin brings. The plugin only names the part of this app that it shows, and its title. */
export function Brought({ address }: { address: string }) {
  const { pages, agents, isKnown } = useHarnessed();
  const page = pages.find((one) => pageAddressOf(one) === address);
  return (
    <Page look={LOOKS.agent} title={page?.title ?? "A page of a plugin"} isWide>
      {page ? <Agents page={page} all={agents.filter((one) => one.page === page).map(({ line }) => line)} /> : isKnown ? <p role="alert">No approved plugin brings this page.</p> : <Waiting why={undefined} />}
    </Page>
  );
}

function Agents({ page: { bundle, title }, all }: { page: BroughtPage; all: readonly Harnessed[] }) {
  useAskingAgain([harnessOf(bundle)], LOOKS_AGAIN);
  const isRun = all.some(({ heard_at }) => heard_at !== undefined);
  return (
    <div className="of-agent">
      <p className="soft">
        Agents that work on their own, on a computer that you chose. <To to="/marketplace">Add another agent</To>
      </p>
      {all.length > 0 && (
        <table className="deep-table" aria-label={title}>
          <thead>
            <tr>
              <th scope="col">Agent</th>
              <th scope="col">Now</th>
              <th scope="col">Computer</th>
              <th scope="col">Tokens today</th>
            </tr>
          </thead>
          <tbody>
            {all.map((line) => (
              <Line key={line.agent} line={line} />
            ))}
          </tbody>
        </table>
      )}
      {!isRun && (
        <section aria-label="No computer runs them yet">
          <h2>No computer runs them yet</h2>
          <p>The plugin is approved. On the computer where they should work, look at what is in it, and allow it:</p>
          <Paste text={`factkeep runner allow ${bundle}`} name="The line for that computer" />
          <p className="soft">The key of the model and all limits stay on that computer. Nobody can change them from here.</p>
        </section>
      )}
    </div>
  );
}

function Line({ line }: { line: Harnessed }) {
  const { me } = useSpace();
  const now = Date.now();
  const stand = standOf(line, me.name, now);
  const job = useJob(line, stand);
  const { href, onOpen } = useGoing().link(`/${line.agent}`);
  return (
    <tr>
      <th scope="row">
        <a href={href} onClick={onOpen}>
          <Tile look={LOOKS.agent} />
          <bdi>{nameOf(line.agent)}</bdi>
        </a>
      </th>
      <td>
        <State stand={stand} />
        <small>
          <bdi>{job?.name ?? more(line, stand, now)}</bdi>
        </small>
      </td>
      <td>
        <bdi>{line.work.computer ?? (line.heard_at ? "It has no name" : "Not known yet")}</bdi>
      </td>
      <td className="tokens">
        <Tokens line={line} />
      </td>
    </tr>
  );
}

/** What else there is to say of an agent that does nothing now. */
function more(line: Harnessed, { is }: Stand, now: number): string {
  const { told_at } = line.work;
  if (is === "itself") return whyStopped(line, now) ?? "";
  if (is === "stopping" || is === "closing") return notYet(line, now) ?? "";
  if (is === "away") return told_at ? `Last seen ${ago(Date.parse(told_at), now)}` : "Its runner has not told anything yet";
  return { ready: "Waits for work", off: "Only somebody at its computer turns it on", stopped: "Takes no work until it may go on" }[is as string] ?? "";
}
