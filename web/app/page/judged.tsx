import { useCallback, useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from "react";

import type { Called, Page as PageShown, Policy, Reviewed } from "../../client/shapes.ts";
import type { MenuGroup } from "../../design/menu.tsx";
import { calledOf, reviewOf } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { runWith, whyOf } from "../words.ts";
import { Above } from "./above.tsx";
import { isMoved } from "./asked.ts";
import { coversOf, sourcesOf } from "./covers.ts";
import type { Writing } from "./editor/index.tsx";
import type { Pen } from "./pen.tsx";
import { hasSeen, isRead, mayApprove, menuOfYes, passageOf, seenOf } from "./says.ts";
import { Said } from "./yes.tsx";

/** Whether this page is a result that is still with its work. The yes to it is the signature of that work, or somebody
 * could pass the signature. Only a step that waits for a yes itself gets it on the page. */
export const isResult = (key: string): boolean => key.startsWith("sys/drafts/") && runWith(key) !== undefined;

/** The mandates that said something about this version. */
const mandatesOf = ({ accepted }: PageShown, review: Reviewed | undefined): string[] => [...new Set([accepted?.mandate, review?.ruling?.mandate, ...(review?.ruling?.also ?? []).map(({ mandate }) => mandate)].flatMap((one) => one?.key ?? []))];

type Does = <Value>(path: string, body: unknown, also?: readonly string[]) => Promise<Value | undefined>;
type Own = { page: PageShown; policy: Policy | undefined; isBehind: boolean; writing: Writing | undefined; isPlain: boolean; asks: number | undefined; touched: readonly string[]; does: Does };

export type Judged = {
  /** Stands above the text: what one has to know before one trusts it, and the yes if somebody has to say one. */
  above: ReactNode;
  /** Stands below the text: why somebody said no, and the comments. */
  below: ReactNode;
  review: Reviewed | undefined;
  /** What one can do about a yes that nobody asks for. */
  menu: MenuGroup["items"];
  onMenu: (id: string) => boolean;
  /** What this person writes in the box at the end, if it is no question. */
  pen: Pen | undefined;
  /** Begins a comment, about the words that are chosen in the text. It is not there where nobody may write one. */
  onComment: (() => void) | undefined;
};

/** What stands around the text for whoever has to know whether it is right, and what they can do about it. */
export function useJudged({ page, policy, isBehind, writing, isPlain, asks, touched, does }: Own): Judged {
  const space = useSpace();
  const { tell, say } = useTelling();
  const { key, version, approved } = page;
  const me = space.me.name;
  const isDraft = isResult(key) && asks !== version;
  const may = page.may_approve === true || (page.trashed && (space.me.role === "approve" || space.me.role === "manage"));
  const decides = may && !isDraft;
  // What was approved is compared with what stands there now, and nothing else counts as that comparison.
  const since = approved && approved.version < version ? approved.version : undefined;
  const question = isPlain ? null : reviewOf(key, version, since);
  const { value: found, why } = useAnswer<Reviewed>(question);
  // An answer about another version says nothing of this one.
  const review = !isPlain && found?.version === version ? found : undefined;
  /** What this person had in front of them when they read the page. */
  const [seen, setSeen] = useState(() => seenOf(page));
  const { version: read } = seen;
  const hasRead = isRead(page, read, me);
  const { value: news } = useAnswer<Reviewed>(!hasRead && !isPlain ? reviewOf(key, version, read) : null);
  const [pen, setPen] = useState<Pen>();
  /** The version that this person wants to say yes to, though nobody asks them. */
  const [wanted, setWanted] = useState<number>();
  const part = useRef<HTMLElement>(null);
  const chosen = useChosen();
  const { value: called } = useAnswer<Called>(calledOf([...(review ? sourcesOf(review) : []), ...mandatesOf(page, review)]));
  const covers = review ? coversOf(review, page.doc, page.links, called?.names, page.only_words_of_folder) : [];
  const isSaved = useIsSaved(writing, version);
  const again = [...touched, ...(question ? [question] : [])];
  const act = async (path: string, body: unknown, says: string, onMoved?: () => void): Promise<boolean> => {
    try {
      const done = await space.act<{ problem?: string } | null>(path, body, again);
      // It counts all the same, so nobody sends it again.
      if (done?.problem) tell(done.problem);
      else say({ says });
      return true;
    } catch (error) {
      tell(whyOf(error));
      if (isMoved(error)) onMoved?.();
      return false;
    }
  };
  const about = review && { key, version: review.version, shown: review.shown };
  // The words can be sent long after the box opened, and what is said to have moved then counts anew.
  const newest = useRef(about);
  useEffect(() => {
    newest.current = about;
  });
  /** A no or a comment is about the version that stood there when the person began with it. */
  const begin = (what: Pen["what"], more: { quote?: string; at?: unknown }, path: string, body: object, says: string) => {
    let aim = about;
    const send = (words: string) => {
      const to = aim ?? newest.current;
      // The server said that something came meanwhile. Whoever sends it again after that means what stands there now.
      return to ? act(path, { ...to, ...body, words }, says, () => (aim = undefined)) : Promise.resolve(false);
    };
    setPen({ what, ...(more.quote && { quote: more.quote }), send, onEnd: () => setPen(undefined) });
  };
  const refuse = () => begin("no", {}, "/api/decide", { act: "refuse" }, "You said no.");
  const comment = () => {
    const words = chosen();
    const at = words && passageOf(review?.blocks ?? [], words.quote, words.before);
    begin("comment", at && words ? { quote: words.quote } : {}, "/api/comment", { at: at ?? null }, "Your comment is saved.");
  };
  const approve = async () => {
    if (about && (await act("/api/decide", { ...about, act: "approve", words: "" }, "You said yes."))) setWanted(undefined);
  };
  const isCurrent = !isBehind && isSaved;
  const above = (
    <Above
      page={isDraft ? { ...page, waits: false } : asks === version ? { ...page, waits: true } : page}
      review={review}
      me={me}
      policy={policy}
      called={called?.names}
      covers={covers}
      decides={decides}
      isWanted={wanted === version}
      isCurrent={isCurrent}
      isReady={isCurrent && !!review && mayApprove({ ...page, may_approve: decides }, review, writing?.version ?? version, hasRead)}
      isSeen={hasSeen(page, seen, me)}
      hasRead={hasRead}
      news={news?.version === version && news.since === read ? news : undefined}
      onSeen={() => setSeen(seenOf(page))}
      onYes={() => void approve()}
      onRead={() => {
        part.current?.scrollIntoView({ block: "center" });
        part.current?.focus({ preventScroll: true });
      }}
      onStill={() => void does("/api/page/still", { key, saw: version, moved: page.moved })}
      onRefuse={refuse}
    />
  );
  const below = !isPlain && <Said called={called?.names} me={me} review={review} why={why} decides={may} onSettle={(comment) => act("/api/settle", { key: comment }, "The comment is settled.")} part={part} />;
  const menu = isPlain || page.trashed ? [] : menuOfYes(page, review, decides, me);
  const onMenu = (id: string): boolean => {
    if (id === "yes") setWanted(version);
    else if (id === "no") refuse();
    else return false;
    return true;
  };
  return { above, below, review, menu, onMenu, pen: isPlain ? undefined : pen, onComment: review && may ? comment : undefined };
}

/** So much of what stands before the chosen words tells them apart from equal ones. */
const BEFORE = 20;
/** The words that were chosen last in the text. A press on a button takes the choice away, so it is remembered. */
function useChosen(): () => { quote: string; before: string } | undefined {
  const last = useRef<{ quote: string; before: string }>(undefined);
  useEffect(() => {
    const look = () => {
      const selection = getSelection();
      const text = document.getElementById("doc");
      if (!selection?.rangeCount || !text?.contains(selection.anchorNode)) return;
      if (selection.isCollapsed) return void (last.current = undefined);
      const range = selection.getRangeAt(0);
      const start = range.startContainer.parentElement?.closest("p, h1, h2, h3, h4, h5, h6, li, td, th, pre");
      // A comment is about words of one part.
      if (!start?.contains(range.endContainer)) return void (last.current = undefined);
      const lead = range.cloneRange();
      lead.selectNodeContents(start);
      lead.setEnd(range.startContainer, range.startOffset);
      const quote = range.toString().trim();
      last.current = quote ? { quote, before: lead.toString().slice(-BEFORE) } : undefined;
    };
    document.addEventListener("selectionchange", look);
    return () => document.removeEventListener("selectionchange", look);
  }, []);
  return useCallback(() => last.current, []);
}

/** Whether the text on the screen is this version, and nothing in it waits. It can catch up long after the page came. */
const useIsSaved = (writing: Writing | undefined, version: number): boolean =>
  useSyncExternalStore(
    useCallback((tell: () => void) => writing?.watch(tell) ?? (() => undefined), [writing]),
    () => !writing || (writing.isSaved && writing.version === version),
  );
