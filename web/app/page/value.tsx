import type { ReactNode } from "react";

import type { Author, Column, Held, OneProperty, ValueFrom, ValueStory, ValueWaits } from "../../client/shapes.ts";
import { said, Value } from "../folder/index.tsx";
import { folderAddress, valueOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { isAgent, nameOf, whyOf } from "../words.ts";
import { taskAddress } from "../journal/index.tsx";
import { To, When } from "./parts.tsx";

const whoOf = (by: Author): string => by.agent ?? by.person ?? "someone";
const isEmpty = (held: Held): boolean => held === null || (Array.isArray(held) && !held.length);
const inWords = (held: Held, column: Column): string => said(held, column.kind) || "nothing";

function Who({ by, me, isFirst = false }: { by: Author; me: string; isFirst?: boolean }) {
  const name = whoOf(by);
  if (name === me) return isFirst ? "You" : "you";
  return isAgent(name) ? <To to={`/${name}`}>{nameOf(name)}</To> : <bdi>{nameOf(name)}</bdi>;
}

/** What stands at the end of the line of a property. Without `by` the server does not say who wrote it, so nothing does. */
export function endOf({ held, by, at, waits }: OneProperty, column: Column, me: string, decides: boolean): ReactNode {
  if (waits)
    return (
      <>
        <i className="dot waits" aria-hidden="true" />
        <bdi>{inWords(waits.held, column)}</bdi> waits{decides && " for you"}
      </>
    );
  if (!by || !at || isEmpty(held)) return undefined;
  const name = whoOf(by);
  return (
    <>
      <bdi>{name === me ? "You" : nameOf(name)}</bdi>, <When at={at} />
    </>
  );
}

function From({ from, by, me, folder }: { from: ValueFrom | undefined; by: Author; me: string; folder: string | undefined }) {
  if (from === "folder") return folder ? <>the folder {folder}</> : <>a folder</>;
  if (!from) return <>what {whoOf(by) === me ? "you" : <bdi>{nameOf(whoOf(by))}</bdi>} wrote on this page</>;
  if ("said" in from) return <bdi>{from.said}</bdi>;
  if ("task" in from) return <>the task <To to={taskAddress(from.task.key)}><bdi>{from.task.title}</bdi></To></>;
  return <To to={folderAddress(from.page.key)}><bdi>{from.page.title}</bdi></To>;
}

type Own = {
  story: ValueStory;
  column: Column;
  me: string;
  decides: boolean;
  /** The folder that this page is a file of. */
  folder: string | undefined;
  onTake: (one: ValueWaits, yes: boolean) => void;
};

/** One value: who wrote it, from what, what stood there before, and where it is used. A value that waits is taken here. */
export function StoryOf({ story: { called, now, before, more, used_in = [], waits = [] }, column, me, decides, folder, onTake }: Own) {
  return (
    <div className="story">
      <small>
        <bdi>{called}</bdi>
      </small>
      <b className="big">{isEmpty(now.held) ? <span className="soft">Empty</span> : <Value value={now.held} kind={column.kind} />}</b>
      <p>
        <Who by={now.by} me={me} isFirst /> wrote it, <When at={now.at} />.
      </p>
      <p className="soft">
        It comes from <From from={now.from} by={now.by} me={me} folder={folder} />.
      </p>
      {waits.map((one) => (
        <div className="new" key={`${one.what} ${one.version}`}>
          <b>
            <bdi>{inWords(one.held, column)}</bdi>
          </b>{" "}
          waits for {decides ? "you" : "the yes of a person"}, {one.from ? <>from <From from={one.from} by={one.by} me={me} folder={folder} /></> : <>from <Who by={one.by} me={me} /></>}.
          {decides && (
            <div className="acts">
              <button type="button" className="solid" onClick={() => onTake(one, true)}>
                Yes, take it
              </button>
              <button type="button" className="line" onClick={() => onTake(one, false)}>
                No
              </button>
            </div>
          )}
        </div>
      ))}
      {before.length > 0 && (
        <>
          <small>Before</small>
          <ul>
            {before.map((one) => (
              <li key={one.version}>
                <bdi>{inWords(one.held, column)}</bdi>{" "}
                <span className="soft">
                  <Who by={one.by} me={me} />, <When at={one.at} />
                </span>
              </li>
            ))}
          </ul>
          {more && <p className="soft">Older ones stand in the history of the page.</p>}
        </>
      )}
      {used_in.length > 0 && (
        <>
          <small>Used in</small>
          <ul>
            {used_in.map(({ key, title }) => (
              <li key={key}>
                <To to={folderAddress(key)}><bdi>{title}</bdi></To>
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

/** It asks for the story only when somebody opens it. */
export function Story({ page, name, ...own }: Omit<Own, "story"> & { page: string; name: string }) {
  const { value: story, why } = useAnswer<ValueStory>(valueOf(page, name));
  if (story) return <StoryOf story={story} {...own} />;
  return why === undefined ? <p className="soft story">One moment…</p> : <p role="alert" className="story">{whyOf(why)}</p>;
}
