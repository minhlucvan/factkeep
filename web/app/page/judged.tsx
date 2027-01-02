import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore, type ReactNode } from "react";

import { give } from "../../client/handed.ts";
import { isPlanned, jobOf, type JobShown, planOf, start as startOf } from "../../client/jobs.ts";
import type { Called, DecidedPage, Page as PageShown, PageSteps, Policy, Reviewed, RunStory } from "../../client/shapes.ts";
import type { MenuGroup } from "../../design/menu.tsx";
import { toRead, useBelow } from "../below.tsx";
import { PenBox, useDeciding } from "../deciding.tsx";
import { Doubt } from "../doubt.tsx";
import { partsOf } from "../folder/index.tsx";
import { usePersonalSpace } from "../frame/index.tsx";
import { sameWords } from "../comparing/index.tsx";
import { seenIn, taskOfDraft, wants, type SeenNotes } from "../handed.ts";
import { useCommands } from "../keys.ts";
import { notesOf, planSays } from "../plans.ts";
import { calledOf, folderAddress, reviewOf, runOf, taskOf, TODAY } from "../questions.ts";
import { taskAddress } from "../journal/index.tsx";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { signedBy } from "../work/index.tsx";
import { runWith, whyOf } from "../words.ts";
import { Above, RulesRest } from "./above.tsx";
import { coversOf, isOnlyFolder, sourcesOf } from "./covers.ts";
import type { Writing } from "./editor/index.tsx";
import { isBlank } from "./blank.ts";
import { useMadeIn, type OfWork } from "./of-work.tsx";
import { PlanLine, PlanRest, Questions } from "./plan.tsx";
import { hasSeen, isRead, mayApprove, menuOfYes, seenOf, standsNow } from "./says.ts";
import { State } from "./state.tsx";
import { Marked } from "./warnings.tsx";
import { UntrueOf } from "./untrue.tsx";
import { WorkLine, WorkQuestions } from "./work.tsx";
import { Said } from "./yes.tsx";

/** So long one waits until typed words have arrived. */
const ARRIVES = 5_000;

/** Whether this page is a result that is still with its work. The yes to it is the signature of that work, or somebody
 * could pass the signature. Only a step that waits for a yes itself gets it on the page. */
export const isResult = (key: string): boolean => key.startsWith("sys/drafts/") && runWith(key) !== undefined;

/** The mandates that said something about this version. */
const mandatesOf = ({ accepted }: PageShown, review: Reviewed | undefined): string[] => [...new Set([accepted?.mandate, review?.ruling?.mandate, ...(review?.ruling?.also ?? []).map(({ mandate }) => mandate)].flatMap((one) => one?.key ?? []))];

type Does = <Value>(path: string, body: unknown, also?: readonly string[]) => Promise<Value | undefined>;
type Own = { page: PageShown; policy: Policy | undefined; isBehind: boolean; writing: Writing | undefined; isPlain: boolean; isList?: boolean; run: RunOf; of: OfWork | undefined; touched: readonly string[]; does: Does };

/** The work whose page this is, if it is one, and `null` as long as nobody knows. */
export type RunOf = string | null | undefined;
export const runIn = ({ value, why }: { value?: PageSteps | undefined; why?: unknown }): RunOf => (value ? value.run : why === undefined ? null : undefined);

export type Judged = {
  /** Stands below the title: how the page stands, in one line. */
  state: ReactNode;
  /** Stands above the text: what one has to know before one trusts it, and the yes if somebody has to say one. */
  above: ReactNode;
  /** Stands below the text: why somebody said no, and what a mandate found. */
  below: ReactNode;
  /** What there is to know about each step of a plan that waits. It stands beside the step. */
  beside: readonly (readonly string[])[] | undefined;
  /** What an agent saw for the boxes in the text. */
  seen: SeenNotes;
  review: Reviewed | undefined;
  /** What one can do about a yes that nobody asks for. */
  menu: MenuGroup["items"];
  onMenu: (id: string) => boolean;
  /** Hands over a page of work, as long as somebody can. */
  onGive: (() => void) | undefined;
};

/** What stands around the text for whoever has to know whether it is right, and what they can do about it. */
export function useJudged({ page, policy, isBehind, writing, isPlain, isList = false, run, of, touched, does }: Own): Judged {
  const space = useSpace();
  const { go } = useGoing();
  const personal = usePersonalSpace();
  const asks = of?.asks;
  const { key, version, approved } = page;
  const me = space.me.name;
  const isDraft = isResult(key) && asks !== version;
  const may = page.may_approve === true || (page.trashed && (space.me.role === "approve" || space.me.role === "manage"));
  const plan = isPlain ? undefined : planOf(page);
  /** The job of this plan. Its yes makes the tasks, and the ordinary yes to a page would start nothing. */
  const { value: job } = useAnswer<JobShown>(plan ? jobOf(plan.task) : null);
  const planned = job?.plan?.page.version === version ? job.plan : undefined;
  /** What the yes to it would do, as it stood there when the server refused one. */
  const [refused, setRefused] = useState<{ version: number; says: readonly string[] }>();
  const notes = useMemo(() => (plan?.is === "plan_waits" && planned && page.doc ? notesOf(planned, partsOf(page.doc, page.title)) : undefined), [plan?.is, planned, page.doc, page.title]);
  /** What the yes does, and all that is unclear about it. */
  const says = planned ? [...planSays(planned, me), ...(notes?.all ?? [])] : [];
  const refusedNow = refused?.version === version ? refused.says : undefined;
  // A plan is started and not approved, but whether it may leave is asked like for every page.
  const decides = may && !isDraft && (!plan || page.asks !== undefined);
  // What was approved is compared with what stands there now, and nothing else counts as that comparison.
  const since = approved && approved.version < version ? approved.version : undefined;
  // An older version says only what speaks against it.
  const question = isPlain && version === page.newest ? null : reviewOf(key, version, isPlain ? undefined : since);
  const { value: found, why } = useAnswer<Reviewed>(question);
  // An answer about another version says nothing of this one.
  const own = found?.version === version && !found.unreadable ? found : undefined;
  const review = !isPlain && found?.version === version ? found : undefined;
  /** What this person had in front of them when they read the page. */
  const [seen, setSeen] = useState(() => seenOf(page));
  const { version: read } = seen;
  const hasRead = isRead(page, read, me);
  const { value: news } = useAnswer<Reviewed>(!hasRead && !isPlain ? reviewOf(key, version, read) : null);
  // What this person's own no put back, for one, has the words that they read before.
  if (!hasRead && news?.version === version && news.since === read && sameWords(news)) setSeen({ ...seen, version });
  /** The version that this person wants to say yes to, though nobody asks them. */
  const [wanted, setWanted] = useState<number>();
  const part = useRef<HTMLElement>(null);
  const { value: called } = useAnswer<Called>(calledOf([...(review ? sourcesOf(review) : []), ...mandatesOf(page, review), ...[...(page.values ?? []), ...(page.moved ?? [])].map(({ key }) => key)]));
  // That a draft came out of its own task is no news.
  const evidence = review?.evidence.filter(({ source, quote }) => quote || source !== taskOfDraft(key));
  const covers = review && evidence ? coversOf({ ...review, evidence }, page.doc, page.links, called?.names, page.only_words_of_folder || isOnlyFolder(review.text, page.from_file)) : [];
  const isSaved = useIsSaved(writing, version);
  const again = [...touched, ...(question ? [question] : []), ...(plan ? [jobOf(plan.task), taskOf(plan.task), TODAY] : [])];
  const { act, approve, refuse, refuseNow, pen } = useDeciding(key, review, again);
  // Only who decides has to compare what moved below it.
  const told = useBelow(may && !isPlain ? toRead(page) : []);
  const isStarting = useRef(false);
  const [isSending, setSending] = useState(false);
  /** The yes to exactly the plan that was shown. If it is another one now, it is read again, and nothing is sent twice. */
  const start = async () => {
    if (!plan || !planned || isStarting.current) return;
    isStarting.current = true;
    setSending(true);
    const { path, body } = startOf(plan.task, planned);
    const isDone = await act(path, body, "You said yes. The work begins.", () => {
      setRefused({ version, says });
      space.answers.again(jobOf(plan.task));
    });
    isStarting.current = false;
    setSending(false);
    // What begins now stands with the task.
    if (isDone) go(taskAddress(plan.task));
  };
  const isCurrent = !isBehind && isSaved;
  const work = isPlain || page.trashed ? undefined : (page.work ?? undefined);
  const isSeen = useMemo(() => seenIn(work), [work]);
  /** Whether the page stays at all is asked first, and alone. An answer to an agent would even take that question away, because
   * it writes on the page. With a no, all of this is back. */
  const toDo = page.asks ? undefined : work;
  const { say, tell } = useTelling();
  /** Whether this person pressed "Hand over", and the last words are still on their way. */
  const [giving, setGiving] = useState<"work" | "plan">();
  const isGiving = giving !== undefined;
  const giveNow = (what: "work" | "plan" = "work") => {
    if (isBehind) return tell("This page changed. Read what is new, and hand it over then.");
    writing?.now();
    setGiving(what);
  };
  useEffect(() => {
    if (!isGiving) return;
    // What came in between is read first, and then this person presses again.
    if (!hasRead || isBehind || !work) return setGiving(undefined);
    if (!isCurrent) {
      const timer = setTimeout(() => (setGiving(undefined), tell("Your last words are not saved yet. Try it again in a moment.")), ARRIVES);
      return () => clearTimeout(timer);
    }
    if (isStarting.current) return;
    isStarting.current = true;
    const { path, body } = give(work.task.key, version, giving === "plan");
    void space
      .act(path, body, [...touched, taskOf(work.task.key), TODAY])
      .then(
        () => say({ says: giving === "plan" ? "Handed over. The plan waits for your yes before anything is written." : "Handed over." }),
        (why: unknown) => {
          tell(whyOf(why));
          // If the page is another one now, what is different stands there.
          for (const question of touched) space.answers.again(question);
        },
      )
      .finally(() => {
        isStarting.current = false;
        setGiving(undefined);
      });
  }, [isGiving, isCurrent, isBehind, hasRead, version]);
  /** With what moved below it, as it stands on the screen: if that changed, the server takes no yes. */
  const yes = async () => {
    const isOfWork = taskOfDraft(key) !== undefined;
    if (!review || page.asks || (!page.moved?.length && !isOfWork)) return approve();
    let place: string | undefined;
    const isDone = await act("/v1/do/page.decide", { key, saw: version, act: "approve", shown: review.shown, ...(page.moved?.length && { moved: page.moved }) }, "You said yes.", undefined, (done) => (place = (done as DecidedPage | null)?.stands?.key));
    // What came out of work stands in its place now, and the way back does not stop at the draft.
    if (isDone && isOfWork && place && place !== key) go(folderAddress(place), "instead");
    return isDone;
  };
  const asked = isDraft ? { ...page, waits: false } : asks === version ? { ...page, waits: true } : page;
  const stands = standsNow(asked, review && !review.unreadable ? review : undefined);
  // The answer to that question is about no words, so nothing below has to stand still.
  const isReady = isCurrent && !!review && mayApprove({ ...page, may_approve: decides }, page.asks ? { ...review, moved: [], unchecked: false } : review, writing?.version ?? version, hasRead);
  const made = useMadeIn(page, of, review);
  const { value: runs } = useAnswer<RunStory>(run ? runOf(run) : null);
  const isWork = typeof run === "string";
  /** What a yes covers and the text does not show has to be seen first. */
  const approveNow = () => (isReady && !covers.length && !review?.made && !page.moved?.length ? void approve() : setWanted(version));
  const hasBox = page.asks !== undefined || stands === "refused" || (stands === "look again" && approved?.version !== version) || ((stands === "waits" || stands === "own") && !!review && !review.unreadable);
  // The line of a plan says how it stands. Work is handed over, and a second press beside that one would only be in the way: the
  // yes to its words is in the menu. Whether a page may go to the trash is asked on every page.
  const state = !page.asks && (plan || (work && stands === "nothing")) ? null : <State isSaid={hasBox} isList={isList} page={page} stands={stands} me={me} decides={decides} isWork={isWork} signed={runs && signedBy(runs)} onApprove={run === undefined && !page.asks && decides && review && !review.unreadable && wanted !== version ? approveNow : undefined} work={made?.work} called={called?.names} personal={personal === true} />;
  const above = (
    <>
      {own && <Marked review={own} />}
      {version > 0 && !page.trashed && <Doubt name={key} title={page.title} version={version} review={own} />}
      <RulesRest page={page} />
      {toDo && <WorkLine page={page} work={toDo} hasRead={hasRead} news={news?.version === version && news.since === read ? news : undefined} isSending={isGiving} onSeen={() => setSeen(seenOf(page))} onGive={() => giveNow()} touched={touched} />}
      {toDo && <WorkQuestions page={page} work={toDo} touched={[...touched, taskOf(toDo.task.key), TODAY]} />}
      {plan && !page.asks ? (
        !page.trashed && <PlanLine says={says} notes={notes?.above ?? []} told={refusedNow} is={job?.is ?? plan.is} version={version} approved={plan.approved ?? undefined} plan={planned} isCurrent={isCurrent} hasRead={hasRead} news={news?.version === version && news.since === read ? news : undefined} isSending={isSending} onSeen={() => setSeen(seenOf(page))} onStart={() => void start()} onLater={() => go("/today")} />
      ) : (
        <Above
          page={asked}
          review={review}
          me={me}
          policy={policy}
          note={pen && <PenBox pageKey={key} pen={pen} />}
          covers={covers}
          untrue={isResult(key) || taskOfDraft(key) !== undefined ? <UntrueOf draft={key} /> : undefined}
          called={called?.names}
          decides={decides}
          isWanted={wanted === version}
          isCurrent={isCurrent}
          told={told}
          isReady={isReady}
          isSeen={hasSeen(page, seen, me)}
          hasRead={hasRead}
          news={news?.version === version && news.since === read ? news : undefined}
          onSeen={() => setSeen(seenOf(page))}
          onYes={() =>
            void yes().then((isDone) => {
              if (isDone) setWanted(undefined);
            })
          }
          onRead={() => {
            part.current?.scrollIntoView({ block: "center" });
            part.current?.focus({ preventScroll: true });
          }}
          onStill={() => void does("/api/page/still", { key, saw: version, moved: page.moved })}
          onRefuse={page.asks ? () => void refuseNow() : refuse}
        />
      )}
    </>
  );
  const below = (
    <>
      {plan && planned && !page.trashed && !page.asks && (isPlanned(job!) ? <PlanRest task={plan.task} plan={planned} me={me} told={refusedNow} /> : <Questions task={plan.task} page={planned.page} all={planned.questions.filter(({ answer }) => !answer)} />)}
      {!isPlain && <Said called={called?.names} me={me} review={review} why={why} part={part} />}
    </>
  );
  const ofYes = isPlain || page.trashed || page.asks || plan ? [] : menuOfYes(page, review, decides, me).filter(({ id }) => id !== "yes" || run === undefined);
  const gives = toDo && wants(toDo, space.me, isCurrent && isBlank(page));
  // A window that is open above the page is asked something else.
  const onGive = gives === "give" || gives === "again" ? () => (document.querySelector("[role=dialog]") ? undefined : giveNow()) : undefined;
  // There are not two ways to begin the same work.
  useCommands({ give: onGive, ...(gives === "give" && { hand: onGive }) });
  const menu = toDo?.may_give && gives === "give" ? [{ id: "plan", name: "Hand over, plan first", sign: "list" as const }, ...ofYes] : ofYes;
  const onMenu = (id: string): boolean => {
    if (id === "plan") giveNow("plan");
    else if (id === "yes") setWanted(version);
    else if (id === "no") refuse();
    else return false;
    return true;
  };
  return { state, above, below, beside: notes?.beside, seen: isSeen, review, menu, onMenu, onGive };
}

/** Whether the text on the screen is this version, and nothing in it waits. It can catch up long after the page came. */
const useIsSaved = (writing: Writing | undefined, version: number): boolean => {
  const now = () => !writing || (writing.isSaved && writing.version === version);
  return useSyncExternalStore(
    useCallback((tell: () => void) => writing?.watch(tell) ?? (() => undefined), [writing]),
    now,
    now,
  );
};
