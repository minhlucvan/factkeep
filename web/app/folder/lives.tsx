import { useEffect, useState } from "react";

import type { Page, PageRound } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { ago, lastPart, wholeTime } from "../words.ts";

const MINUTE = 60_000;
/** After so long a round says nothing about now. */
const OLD = 60 * MINUTE;

type Step = { words: string; isGreen: boolean; next?: [says: string, command: string] };

/** What the last round of a folder says about one page. Only the program on that computer sees both sides, so nothing here
 * says more than it told, and the time always stands beside it. `isRefused`: a person said no to this version. */
export function stepOf({ at, is, silent }: PageRound, folder: string, now: number, isRefused = false): Step {
  if (silent) return { words: "last looked at", isGreen: false, next: ["Its program seems to have stopped. On the computer of the folder, start it with ", `factkeep folder sync ${folder} --watch`] };
  if (is === "apart") return { words: "not the same as its file", isGreen: false, next: ["On the computer of the folder, this says why: ", `factkeep folder status ${folder}`] };
  if (is === "kept_back") return { words: `its file keeps the approved text${isRefused ? "" : " until this change has a yes"}`, isGreen: false };
  if (is === "not_approved") return { words: "its file has a text that nobody approved", isGreen: false };
  if (is === "changed") return { words: "changed here since the last look at its file", isGreen: false };
  return { words: "in step", isGreen: now - Date.parse(at) < OLD };
}

/** The line below the title: which file of a folder outside this page is, and whether it is the same as that file. */
export function LivesIn({ page: { from_file: file, round, standing } }: { page: Pick<Page, "from_file" | "round" | "standing"> }) {
  if (!file) return null;
  const folder = lastPart(file.folder);
  return (
    <div id="strip">
      <p className="soft path">
        <Sign name="folder" />
        <span>
          <span className="unseen">Its file: </span>
          <bdi>{`${folder}/${file.path}`}</bdi>
        </span>
        {round && <InStep round={round} folder={folder} isRefused={standing === "refused"} />}
      </p>
    </div>
  );
}

function InStep({ round, folder, isRefused }: { round: PageRound; folder: string; isRefused: boolean }) {
  const now = useMinutes();
  const { words, isGreen, next } = stepOf(round, folder, now, isRefused);
  const at = Date.parse(round.at);
  return (
    <>
      {" "}
      <span className="run">
        {isGreen && <i />}
        <span>
          {words}
          {round.silent ? " " : ", "}
          <time dateTime={round.at} title={wholeTime(at)}>
            {ago(at, now)}
          </time>
        </span>
      </span>
      {next && (
        <span className="next">
          {next[0]}
          <code>{next[1]}</code>
        </span>
      )}
    </>
  );
}

/** The time of now, anew in each minute. No news come of a round, and a page can stand open for hours. */
function useMinutes(): number {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), MINUTE);
    return () => clearInterval(timer);
  }, []);
  return now;
}
