import type { ReactNode } from "react";

import type { Author, Page } from "../../client/shapes.ts";
import { Small } from "../../design/small.tsx";
import { LivesIn, stepOf } from "../folder/index.tsx";
import { folderAddress } from "../questions.ts";
import { isAgent, lastPart, mandateAddress, mandateName, nameOf } from "../words.ts";
import { OfKind } from "./kind.tsx";
import { To, When } from "./parts.tsx";
import type { Stands } from "./says.ts";

type Own = {
  page: Page;
  stands: Stands;
  /** Whether the page is a list, which needs no words of its own. */
  isList?: boolean;
  /** Whether the line that asks stands right below and says how the page stands. */
  isSaid?: boolean;
  me: string;
  /** Whether this person decides here. */
  decides: boolean;
  /** Says yes to what stands there, or shows first what that covers. */
  onApprove: (() => void) | undefined;
  /** Whether the page is that of one work. Then its steps say how it stands, and a signature ends it, so nobody approves it. */
  isWork?: boolean;
  /** Who signed that work, and when. */
  signed?: { by: string; at: string } | undefined;
  /** The work that the page came from. */
  work?: { key: string; title: string } | undefined;
  /** What people call these, by key. */
  called?: Readonly<Record<string, string>> | undefined;
  /** The space has one person and no assistant, so a page of one's own asks for no approval. */
  personal?: boolean;
};

/** Who wrote the words that stand there. Whoever asks for the trash or for the way back adds a version with the same words,
 * and wrote none of them. Nobody can say it of a file that a folder brought. */
function writerOf({ by, asks, approved, version, history }: Page): Author | undefined {
  if (!asks) return by;
  // One such question can follow another. The approved version was none, and its words still stand there.
  const wrote = approved && !approved.words ? approved.version : version - 1;
  const line = history.find((one) => one.from <= wrote && wrote <= one.version);
  return line?.folder === undefined ? line?.by : undefined;
}

/** The one line below a title: how the page stands, who wrote it, and where it is kept. What needs an answer has a box of
 * its own below the line. */
export function State({ page, stands, me, decides, onApprove, work, isList = false, isSaid = false, isWork = false, signed, called = {}, personal = false }: Own) {
  const { from_file: file } = page;
  const by = writerOf(page);
  const agent = by?.agent && isAgent(by.agent) ? by.agent : undefined;
  const isOld = page.version !== page.newest;
  const isUnwritten = (isList || page.work !== undefined) && page.version === 0;
  const isQuiet = isUnwritten || (isSaid && !page.trashed) || (isWork && !signed && stands === "nothing" && !page.trashed);
  // In a space with one person and no assistant, a page of one's own is no draft waiting for a yes. Approvals stay where
  // an assistant or a team asks for them.
  const isOwn = personal && !page.asks && !agent && !work && !page.approved && !isOld && !page.trashed && page.version > 0;
  if (isOwn && !page.kind && !file) return null;
  if (isQuiet && !page.kind && !work && !file && !agent && !page.asks) return null;
  return (
    <div className="state">
      {page.kind && <OfKind kind={page.kind} />}
      {!isOld && !isQuiet && !isOwn && <Standing {...{ page, stands, me, decides, signed, called }} />}
      {!isOld && !isOwn && !page.trashed && !isWork && stands === "nothing" && page.version > 0 && onApprove && (
        <button type="button" className="lk" onClick={onApprove}>
          Approve
        </button>
      )}
      {agent && (
        <span>
          Written by <To to={`/${agent}`}>{nameOf(agent)}</To>
        </span>
      )}
      {/* The line below names who asks, so nobody may take them for the writer. */}
      {page.asks && !agent && by?.person && <span>Written by <bdi>{nameOf(by.person)}</bdi></span>}
      {work && (
        <span>
          From <To to={folderAddress(work.key)}><bdi>{work.title}</bdi></To>
        </span>
      )}
      {file && <Kept page={page} />}
    </div>
  );
}

const Dot = ({ waits = false }: { waits?: boolean }) => <i className={waits ? "dot waits" : "dot"} aria-hidden="true" />;
const Waits = ({ children }: { children: ReactNode }) => (
  <span>
    <Dot waits />
    <b>{children}</b>
  </span>
);

function Standing({ page, stands, me, decides, signed, called }: Pick<Own, "page" | "stands" | "me" | "decides" | "signed"> & { called: Readonly<Record<string, string>> }) {
  const { approved: yes, accepted, version, history, trashed } = page;
  if (trashed) return <span>In the trash</span>;
  if (yes && (stands === "approved" || (stands === "look again" && yes.version === version)))
    return (
      <span>
        <Dot waits={stands === "look again"} />
        Approved by{" "}
        <b>
          {yes.by ? <bdi>{nameOf(yes.by)}</bdi> : "a person"}, <When at={yes.at} />
        </b>
      </span>
    );
  if (stands === "look again" || stands === "waits") return decides ? <Waits>Something new waits for you</Waits> : <span><Dot waits />Waits for the yes of a person</span>;
  if (stands === "own") return <Waits>Changed after your yes</Waits>;
  if (stands === "refused") return <Waits>A person said no to it</Waits>;
  if (stands === "accepted" && accepted)
    return (
      <span>
        Accepted under <To to={mandateAddress(accepted.mandate.key)}><bdi>{mandateName(accepted.mandate.key, called[accepted.mandate.key])}</bdi></To>, and approved by nobody
      </span>
    );
  if (signed)
    return (
      <span>
        <Dot />
        Signed by{" "}
        <b>
          <bdi>{nameOf(signed.by)}</bdi>, <When at={signed.at} />
        </b>
      </span>
    );
  if (version === 0) return <span>Nobody has written here yet</span>;
  const isMine = history.length > 0 && history.every(({ by }) => by.person === me && !by.agent);
  return <span>{isMine ? "Draft, only you wrote here" : "Nobody has approved it yet"}</span>;
}

/** So long nobody has to look at a folder before a person hears of it. */
const DAY = 86_400_000;

/** Where the page is kept outside. A press shows which file it is, and what to do if the two are not the same. */
function Kept({ page }: { page: Page }) {
  const { round } = page;
  const folder = lastPart(page.from_file!.folder);
  const now = Date.now();
  const isWrong = round !== undefined && stepOf(round, folder, now).next !== undefined && (round.is === "apart" || now - Date.parse(round.at) > DAY);
  const well = round?.is === "kept_back" ? `The folder ${folder} keeps the approved text` : round?.is === "not_approved" ? `The folder ${folder} has a text that nobody approved` : `Saved in the folder ${folder}`;
  const says = !isWrong ? well : round.is !== "apart" ? <>The folder {folder} was last looked at <When at={round.at} /></> : "Not the same as its file";
  return (
    <Small
      name="Its file"
      trigger={
        <button type="button" className="kept">
          {isWrong && <Dot waits />}
          {says}
        </button>
      }
    >
      <LivesIn page={page} />
    </Small>
  );
}
