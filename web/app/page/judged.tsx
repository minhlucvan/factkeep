import { useCallback, useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from "react";

import type { Called, Page as PageShown, Policy, Reviewed } from "../../client/shapes.ts";
import type { MenuGroup } from "../../design/menu.tsx";
import { PenBox, useDeciding, type Pen } from "../deciding.tsx";
import { calledOf, reviewOf } from "../questions.ts";
import { useAnswer, useSpace } from "../using.tsx";
import { runWith } from "../words.ts";
import { Above } from "./above.tsx";
import { coversOf, sourcesOf } from "./covers.ts";
import type { Writing } from "./editor/index.tsx";
import { useMadeIn, type OfWork } from "./of-work.tsx";
import { hasSeen, isRead, mayApprove, menuOfYes, passageOf, seenOf, standsNow } from "./says.ts";
import { State } from "./state.tsx";
import { Said } from "./yes.tsx";

/** Whether this page is a result that is still with its work. The yes to it is the signature of that work, or somebody
 * could pass the signature. Only a step that waits for a yes itself gets it on the page. */
export const isResult = (key: string): boolean => key.startsWith("sys/drafts/") && runWith(key) !== undefined;

/** The mandates that said something about this version. */
const mandatesOf = ({ accepted }: PageShown, review: Reviewed | undefined): string[] => [...new Set([accepted?.mandate, review?.ruling?.mandate, ...(review?.ruling?.also ?? []).map(({ mandate }) => mandate)].flatMap((one) => one?.key ?? []))];

type Does = <Value>(path: string, body: unknown, also?: readonly string[]) => Promise<Value | undefined>;
type Own = { page: PageShown; policy: Policy | undefined; isBehind: boolean; writing: Writing | undefined; isPlain: boolean; of: OfWork | undefined; touched: readonly string[]; does: Does };

export type Judged = {
  /** Stands below the title: how the page stands, in one line. */
  state: ReactNode;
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
export function useJudged({ page, policy, isBehind, writing, isPlain, of, touched, does }: Own): Judged {
  const space = useSpace();
  const asks = of?.asks;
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
  /** The version that this person wants to say yes to, though nobody asks them. */
  const [wanted, setWanted] = useState<number>();
  const part = useRef<HTMLElement>(null);
  const chosen = useChosen();
  const { value: called } = useAnswer<Called>(calledOf([...(review ? sourcesOf(review) : []), ...mandatesOf(page, review)]));
  const covers = review ? coversOf(review, page.doc, page.links, called?.names, page.only_words_of_folder) : [];
  const isSaved = useIsSaved(writing, version);
  const again = [...touched, ...(question ? [question] : [])];
  const { act, approve, refuse, begin, pen } = useDeciding(key, review, again);
  const comment = () => {
    const words = chosen();
    const at = words && passageOf(review?.blocks ?? [], words.quote, words.before);
    begin("comment", at && words ? { quote: words.quote } : {}, "/api/comment", { at: at ?? null }, "Your comment is saved.");
  };
  const isCurrent = !isBehind && isSaved;
  const asked = isDraft ? { ...page, waits: false } : asks === version ? { ...page, waits: true } : page;
  const stands = standsNow(asked, review && !review.unreadable ? review : undefined);
  const isReady = isCurrent && !!review && mayApprove({ ...page, may_approve: decides }, review, writing?.version ?? version, hasRead);
  const made = useMadeIn(page, of, review);
  /** What a yes covers and the text does not show has to be seen first. */
  const approveNow = () => (isReady && !covers.length && !review?.made ? void approve() : setWanted(version));
  const state = <State page={page} stands={stands} me={me} decides={decides} onApprove={decides && review && !review.unreadable && wanted !== version ? approveNow : undefined} work={made?.work} called={called?.names} />;
  const above = (
    <Above
      page={asked}
      review={review}
      me={me}
      policy={policy}
      note={pen?.what === "no" && <PenBox pageKey={key} pen={pen} />}
      covers={covers}
      decides={decides}
      isWanted={wanted === version}
      isCurrent={isCurrent}
      isReady={isReady}
      isSeen={hasSeen(page, seen, me)}
      hasRead={hasRead}
      news={news?.version === version && news.since === read ? news : undefined}
      onSeen={() => setSeen(seenOf(page))}
      onYes={() => void approve().then((isDone) => isDone && setWanted(undefined))}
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
  return { state, above, below, review, menu, onMenu, pen: isPlain || pen?.what === "no" ? undefined : pen, onComment: review && may ? comment : undefined };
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
