import { useState } from "react";

import type { KindList, TaskLine, Tasks } from "../../client/shapes.ts";
import type { Shown, ViewLine, ViewList } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import { SignButton } from "../../design/button.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Page, Star, Waiting } from "../frame/index.tsx";
import { taskAddress } from "../journal/index.tsx";
import { To } from "../link.tsx";
import { LOOKS } from "../looks.ts";
import { OnePage, useBesideYes } from "../page/index.tsx";
import { folderAddress, KINDS, tasksOf, TODAY, VIEWS, viewOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { nameOf, sentence, viewName, whyOf } from "../words.ts";
import { useShown } from "./last.ts";
import { OneLook } from "./looks.tsx";
import { comingIn, onlyForMe, saysOf } from "./making.ts";
import { AddView } from "./new-view.tsx";
import { View, type Turned } from "./view.tsx";

export { ViewOnPage } from "./on-page.tsx";

/** How a view stands, in the words that the app has for every page. */
const standsNow = ({ approved, waits, is_off }: ViewLine): string => (is_off ? "Off" : waits !== undefined ? "Waits for a yes" : approved !== undefined ? "Approved" : "");

/** All views as a table, in the look that a view itself has. What a row says beside the name stands only if one says it. */
export function linesOf(views: readonly ViewLine[], kinds: Readonly<Record<string, string>>, coming: readonly TaskLine[] = []): Shown {
  const isOnTop = views.some(({ top_of }) => top_of);
  return {
    look: "table",
    columns: [{ name: "View", type: "words" }, ...(isOnTop ? [{ name: "On top of", type: "page" } as const] : []), { name: "State", type: "words" }],
    rows: [
      ...coming.map((task) => ({ page: task.scope ?? task.key, cells: [{ words: [task.title] }, ...(isOnTop ? [{}] : []), { words: [saysOf(task)] }] })),
      ...views.map((one) => ({
        page: one.view,
        cells: [{ words: one.yours ? [one.title, "Yours"] : [one.title] }, ...(isOnTop ? [one.top_of ? { words: [kinds[one.top_of] ?? viewName(one.top_of)], leads: [one.top_of] } : {}] : []), { words: [standsNow(one)].filter(Boolean) }],
      })),
    ],
  };
}

/** What this person asked agents for at this place, as a question. Whoever may only read asked for nothing. */
function useMine(scope: string): string | null {
  const { me } = useSpace();
  return me.role === "read" ? null : tasksOf({ scope, asked_by: me.name });
}

/** What stands below the text of the page "Views", as the pages of a folder stand below its own. */
export function ViewsHere() {
  const mine = useMine("views");
  const { value: tasks } = useAnswer<Tasks>(mine);
  const { value, why } = useAnswer<ViewList>(VIEWS);
  const { value: kinds } = useAnswer<KindList>(value?.views.some(({ top_of }) => top_of) ? KINDS : null);
  if (!value) return <Waiting why={why} />;
  const coming = comingIn(tasks?.lines ?? [], value.views);
  const called = Object.fromEntries((kinds?.kinds ?? []).map(({ key, name }) => [key, name]));
  return (
    <>
      {value.views.length + coming.length ? <OneLook it={linesOf(value.views, called, coming)} /> : <p className="soft">No views yet.</p>}
      <AddView touches={mine === null ? [] : [mine]} />
    </>
  );
}

/** The page of one view. Whatever else stands at its address is a page like any other. */
export function OneView({ name, query }: { name: string; query: URLSearchParams }) {
  const { value, why } = useAnswer<ViewList>(VIEWS);
  const line = value?.views.find(({ view }) => view === name);
  const mine = useMine(name);
  const { value: tasks, why: whyNoTasks } = useAnswer<Tasks>(value && !line ? mine : null);
  if (line) return <Own line={line} />;
  const [task] = comingIn(tasks?.lines ?? [], value?.views ?? []);
  if (task) {
    return (
      <Page look={LOOKS.view} title={task.title} way={WAY} isMid>
        <p className="soft v-coming">
          {`${sentence(saysOf(task))} `}
          <To to={taskAddress(task.key)}>Open the task</To>
        </p>
      </Page>
    );
  }
  // Whether they asked for one is not known yet, and nothing is said that is wrong a moment later.
  if (value && mine !== null && !tasks && whyNoTasks === undefined) return <Page look={LOOKS.view} title="View" way={WAY}><Waiting why={undefined} /></Page>;
  if (value || why instanceof Refusal) return <OnePage place={name} query={query} />;
  return (
    <Page look={LOOKS.view} title={viewName(name)} way={WAY}>
      <Waiting why={why} />
    </Page>
  );
}

const WAY = [{ name: "Views", to: folderAddress("views") }];

function Own({ line }: { line: ViewLine }) {
  const { view: key, approved, waits, is_off: isOff } = line;
  const space = useSpace();
  const { go } = useGoing();
  const { say, tell } = useTelling();
  const decides = space.me.role === "approve" || space.me.role === "manage";
  const mayWrite = space.me.role !== "read";
  // Before the first yes there is nothing but the draft.
  const isNew = approved === undefined;
  const [forAll, setForAll] = useState(false);
  const [wants, setWants] = useState(false);
  // A view only for me needs no yes, and has no draft: the one for all is shown when asked for.
  const isDraft = (!line.yours || forAll) && (isNew || (wants && waits !== undefined));
  const [turned, setTurned] = useState<Turned>({});
  const [isWhole, setWhole] = useState(false);
  const asked = { view: key, set: turned, ...(isDraft && { draft: true }), ...(forAll && { for_all: true }) };
  const question = viewOf(asked);
  const { value, why } = useShown(isOff && !isDraft && !line.yours ? null : question);
  const { value: rest } = useShown(isWhole ? viewOf({ ...asked, whole: true }) : null);
  // The file of the version that is shown, so that whoever may write can keep it only for themselves.
  const shownFileQuestion = viewOf({ ...asked, file: true });
  const { value: shownFile } = useShown(mayWrite && !line.yours ? shownFileQuestion : null);
  // The notice for a view of one's own asks for both files only when the view for all changed.
  const note = value?.all_changed;
  const { value: allFile } = useShown(note ? viewOf({ view: key, for_all: true, file: true }) : null);
  const { value: mineFile } = useShown(note ? viewOf({ view: key, set: turned, file: true }) : null);
  const act = async (path: string, body: object): Promise<boolean> => {
    try {
      // A file that the notice takes or keeps is asked for with its own questions, so they are old too.
      await space.act(path, { view: key, ...body }, [VIEWS, TODAY, question, shownFileQuestion, viewOf({ view: key, set: turned, file: true }), viewOf({ view: key, for_all: true, file: true })]);
      return true;
    } catch (error) {
      tell(whyOf(error));
      return false;
    }
  };
  const turn = async (on: boolean) => {
    if (await act("/v1/do/view.switch", { on })) say({ says: on ? "It is on again, wherever it stands." : "It is off, wherever it stands.", undo: () => void act("/v1/do/view.switch", { on: !on }) });
  };
  const next = value?.waits;
  const { part: yesses } = useBesideYes(next !== undefined);
  const Yesses = yesses!;
  // What somebody said yes to is what they saw, so the yes names that version.
  const seen = isDraft ? value?.view?.version : undefined;
  const yes = async () => {
    if (seen === undefined || !(await act("/v1/do/view.approve", { version: seen }))) return;
    setWants(false);
    setTurned({});
  };
  const take = async (file: string | undefined) => {
    const saw = value?.view?.version;
    if (file === undefined || saw === undefined) return;
    await act("/v1/do/view.save", { saw, file, only_for_me: true });
  };
  const keepMine = async (file: string | undefined) => {
    if (file === undefined) return;
    const { path, body } = onlyForMe(key, file);
    if (!(await act(path, body))) return;
    setWants(false);
    setTurned({});
  };
  const groups: MenuGroup[] = [
    { items: [{ id: "file", name: "See the file", sign: "doc" }, ...(decides && !isNew ? [{ id: "turn", name: isOff ? "Switch it on" : "Switch it off", sign: isOff ? ("start" as const) : ("stop" as const) }] : [])] },
  ];
  const tools = (
    <>
      <Star key={key} place={key} />
      <Menu trigger={<SignButton sign="more" name="More" />} groups={groups} onChoose={(id) => (id === "file" ? go(`/w/${key}`) : void turn(isOff === true))} />
    </>
  );
  const isMine = !forAll && Boolean(value?.yours ?? line.yours);
  const title = value?.title ?? line.title;
  // The box that says it waits has its own "Only for me", so the header offers it only where that box does not.
  const waitKeeps = isDraft && next !== undefined && yesses !== undefined && mayWrite && !line.yours;
  const heading = isMine ? (
    <h1 id="title">
      <bdi>{title}</bdi> <small className="v-yours soft">Yours</small>
    </h1>
  ) : undefined;
  return (
    <Page look={LOOKS.view} title={title} way={WAY} tools={tools} isMid heading={heading}>
      {next && yesses && (
        <Yesses.Box
          label="This view waits"
          at={next.at}
          title={<><b><bdi>{nameOf(next.by)}</bdi></b>{` ${isNew ? "made" : "changed"} it, and it waits for ${decides ? "your yes" : "the yes of a person"}.`}</>}
          more={isDraft && [next.reads, next.reads_more?.length && `New is ${next.reads_more.join(", ")}.`].filter(Boolean).join(" ")}
        >
          <Yesses.Acts>
            {isDraft && decides && <Yesses.Press kind="solid" disabled={seen !== next.version || (value?.problems?.length ?? 0) > 0} onClick={() => void yes()}>Approve</Yesses.Press>}
            {isDraft && mayWrite && !line.yours && <Yesses.Press disabled={shownFile?.file === undefined} onClick={() => void keepMine(shownFile?.file)}>Only for me</Yesses.Press>}
            {!isNew && <Yesses.Press aria-expanded={isDraft} onClick={() => setWants(!isDraft)}>{isDraft ? "Show the approved one" : "Look at it"}</Yesses.Press>}
          </Yesses.Acts>
        </Yesses.Box>
      )}
      {isOff && !isDraft ? (
        <p className="soft">It is off, and shows nothing wherever it stands.</p>
      ) : value ? (
        <View
          it={{ ...value, waits: undefined }}
          isAlone
          rest={rest}
          onTurn={(now) => setTurned({ ...turned, ...now })}
          onMore={() => setWhole(true)}
          hidesYours={Boolean(value.yours)}
          onAll={line.yours && !forAll && (approved !== undefined || waits !== undefined) ? () => setForAll(true) : undefined}
          onMine={value.has_mine && !value.yours ? () => setForAll(false) : undefined}
          onOnly={mayWrite && !line.yours && !waitKeeps && shownFile?.file !== undefined ? () => void keepMine(shownFile?.file) : undefined}
          onTake={value.all_changed ? () => void take(allFile?.file) : undefined}
          onKeep={value.all_changed ? () => void take(mineFile?.file) : undefined}
        />
      ) : why === undefined ? (
        <Waiting why={undefined} />
      ) : (
        <p role="alert">{sentence(whyOf(why))}</p>
      )}
    </Page>
  );
}
