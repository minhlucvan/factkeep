import { useEffect, useRef, useState } from "react";

import type { Stage, TaskIs, TaskLine, TaskStory, Tasks as Part, Today } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import type { SignName } from "../../design/signs.tsx";
import { Views } from "../../design/views.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { useAll, useParts } from "../parts.ts";
import { taskOf, tasksOf, TODAY } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { nameOf, wayName } from "../words.ts";
import { NewWork } from "./giving.tsx";
import { TaskCard, TaskItem } from "./item.tsx";
import { useTaskActs, type TaskActs } from "./moving.ts";
import { useNames } from "./names.ts";
import { byPage, byPerson, COLUMNS, movesOf, STANDS, whereIs } from "./people.ts";
import { behind, countOf, isStage, isWanted, STAGES } from "./says.ts";
import { TaskWindow } from "./window.tsx";
import "./tasks.css";

/** What one can choose, by its name in the address, with its name on the server. */
const CHOICES = { state: "stage", for: "for", by: "asked_by", scope: "scope" } as const;
type Choice = keyof typeof CHOICES;
const ALL = Object.keys(CHOICES) as Choice[];
type View = "person" | "page" | "board";
type Shown = { chosen: ReadonlyMap<Choice, string>; view: View };

/** All tasks: by who does them, by the page where they stand, or on a board. The address says what is chosen, so it can be
 * shared. */
export function Tasks({ query }: { query: URLSearchParams }) {
  const { link } = useGoing();
  const chosen: ReadonlyMap<Choice, string> = new Map(ALL.flatMap((name) => (query.get(name) ? [[name, query.get(name) ?? ""] as const] : [])));
  const asked = query.get("view");
  const view: View = asked === "board" || asked === "page" ? asked : "person";
  const one = (id: View, name: string, sign: SignName) => ({ name, sign, isShown: view === id, ...link(addressWith(chosen, id)) });
  const heading = (
    <div className="title-row">
      <h1>Tasks</h1>
      <NewWork isOpen={query.has("new")} />
    </div>
  );
  return (
    <Page look={LOOKS.tasks} title="Tasks" heading={heading} isWide>
      <div className="coll">
        <p className="soft under">All tasks of all pages</p>
        <Views all={[one("person", "By person", "person"), one("page", "By page", "doc"), one("board", "Board", "board")]}>
          <Bar chosen={chosen} view={view} />
        </Views>
        <Chosen chosen={chosen} view={view} />
        {/* Another choice is another list, which begins at its top. */}
        <List key={String(new URLSearchParams([...chosen]))} chosen={chosen} view={view} />
      </div>
    </Page>
  );
}

const askedOf = (chosen: ReadonlyMap<Choice, string>) => Object.fromEntries([...chosen].map(([name, value]) => [CHOICES[name], value]));

/** How many there are, and the way to narrow them. It stays when the list changes, so that the new number is said and the
 * keyboard is where it was. */
function Bar({ chosen, view }: Shown) {
  const { value } = useAnswer<Part>(tasksOf(askedOf(chosen)));
  return (
    <>
      <p role="status" className="unseen">
        {value && countOf(value.total)}
      </p>
      <Filter chosen={chosen} view={view} first={value} />
    </>
  );
}

function List({ chosen, view }: Shown) {
  const { me } = useSpace();
  const asked = askedOf(chosen);
  const { parts, why, more, isAsking } = useParts<Part>((next) => tasksOf(asked, next));
  const isWhole = !chosen.has("state");
  const waiting = useAnswer<Part>(isWhole ? tasksOf({ ...asked, stage: "waiting" }) : null);
  // Work that is done and needs a yes waits for a person too. The list of tasks cannot ask for it, but Today names it.
  const today = useAnswer<Today>(isWhole ? TODAY : null);
  const undecided = [...new Set((today.value?.yes?.list ?? []).flatMap(({ task }) => task ?? []))];
  const { values, isAsking: isLooking } = useAll<TaskStory>(undecided.map(taskOf));
  const yes = values.map(({ line }) => line).filter((line) => line.decide?.length && isWanted(line, asked));
  // A task that moved while someone scrolled may come twice.
  const lines = new Map([...(waiting.value?.lines ?? []), ...yes, ...(parts?.flatMap((part) => part.lines) ?? [])].map((line) => [line.key, line]));
  const all = [...lines.values()];
  const acts = useTaskActs([tasksOf(asked), ...(isWhole ? [tasksOf({ ...asked, stage: "waiting" })] : [])]);
  const called = useNames(all.flatMap(({ page, made = [] }) => [...(page ? [page] : []), ...made.map(({ key }) => key)]));
  const [open, setOpen] = useState<string>();
  const onOpen = (line: TaskLine) => setOpen(line.key);
  const [first] = parts ?? [];
  const lost = parts?.reduce((sum, { unreadable = [] }) => sum + unreadable.length, 0) ?? 0;
  // All at once, so that nothing moves away under a finger.
  if (!first || (isWhole && (!waiting.value || !today.value || isLooking))) return <Waiting why={why ?? waiting.why ?? today.why} />;
  const left = behind(today.value?.yes);
  return (
    <>
      {left && <p className="soft small">{left}</p>}
      {view === "board" ? (
        <Board all={all} isWhole={!more} called={called} acts={acts} onOpen={onOpen} />
      ) : all.length > 0 ? (
        (view === "page" ? byPage(all).map(({ page, lines }) => ({ id: page ?? "", name: page === null ? "On no page" : called(page), lines, here: page ?? undefined })) : byPerson(all, me.name).map(({ who, name, lines }) => ({ id: who ?? "", name, lines, here: undefined }))).map((group) => (
          <section key={group.id} aria-label={group.name}>
            <h2 className="s">
              <bdi>{group.name}</bdi>
            </h2>
            <ul className="tls">
              {group.lines.map((line) => (
                <TaskItem key={line.key} line={line} called={called} acts={acts} onOpen={onOpen} {...(group.here !== undefined && { here: group.here })} />
              ))}
            </ul>
          </section>
        ))
      ) : (
        <p className="soft">{chosen.size ? "No task fits this choice." : "Nobody asked for anything yet. Say what you want with \"New task\"."}</p>
      )}
      {open !== undefined && <TaskWindow key={open} name={open} acts={acts} called={called} onClose={() => setOpen(undefined)} />}
      {more && <More isAsking={isAsking} onMore={more} />}
      {lost > 0 && <p className="soft small">{`${lost} ${lost === 1 ? "task" : "tasks"} cannot be read.`}</p>}
    </>
  );
}

const says = (name: Choice, value: string): string => {
  if (name === "state") return isStage(value) ? STAGES[value].words : value;
  if (name === "scope") return `in ${wayName(value)}`;
  return `${name === "for" ? "for" : "asked by"} ${nameOf(value)}`;
};

const addressWith = (chosen: ReadonlyMap<Choice, string>, view: View): string => {
  const query = new URLSearchParams([...(view === "person" ? [] : [["view", view]]), ...chosen]);
  return `/tasks${query.size ? `?${query}` : ""}`;
};
const addressOf = ({ chosen, view }: Shown, name: Choice, value: string | null): string => {
  const next = new Map(chosen);
  if (value === null) next.delete(name);
  else next.set(name, value);
  return addressWith(next, view);
};

/** What the list is narrowed to. A press takes it away. */
function Chosen(own: Shown) {
  const { go } = useGoing();
  if (!own.chosen.size) return null;
  return (
    <div className="fbar">
      {[...own.chosen].map(([name, value]) => (
        <button type="button" key={name} aria-label={`Only ${says(name, value)}. Take this away`} onClick={() => go(addressOf(own, name, null))}>
          <bdi>{says(name, value)}</bdi> ×
        </button>
      ))}
    </div>
  );
}

/** The same tasks, a column for each state. One can move them with the mouse, and with the menu of each card. What is dropped
 * is no column, but says how many there are. */
export function Board({ all, isWhole, called, acts, onOpen }: { all: readonly TaskLine[]; isWhole: boolean; called: (key: string) => string; acts: TaskActs; onOpen: (line: TaskLine) => void }) {
  const { me } = useSpace();
  const [over, setOver] = useState<TaskIs>();
  const held = useRef<TaskLine>(undefined);
  const drop = (to: TaskIs) => {
    const line = held.current;
    held.current = undefined;
    setOver(undefined);
    if (line && whereIs(line) !== to && movesOf(line, me).includes(to)) void acts.move(line, to);
  };
  return (
    // It can be wider than the page. Whoever has only keys moves it with the arrows.
    <div className="board" role="region" aria-label="Tasks" tabIndex={0}>
      {COLUMNS.map((column) => {
        const own = all.filter((line) => whereIs(line) === column);
        const { words, tone } = STANDS[column];
        return (
          <section
            key={column}
            className={over === column ? "bcol over" : "bcol"}
            aria-label={words}
            onDragOver={(event) => {
              if (!held.current || !movesOf(held.current, me).includes(column)) return;
              event.preventDefault();
              setOver(column);
            }}
            onDragLeave={() => setOver(undefined)}
            onDrop={() => drop(column)}
          >
            <h3>
              <Label tone={tone}>{words}</Label> {isWhole && <span className="soft">{own.length.toLocaleString("en-GB")}</span>}
            </h3>
            <ul>
              {own.map((line) => (
                <TaskCard key={line.key} line={line} called={called} acts={acts} onOpen={onOpen} onHold={() => (held.current = line)} />
              ))}
            </ul>
          </section>
        );
      })}
    </div>
  );
}

function Filter({ chosen, view, first }: Shown & { first: Part | undefined }) {
  const { go } = useGoing();
  const items = (name: Choice, all: readonly string[], called: (value: string) => string) => all.map((value) => ({ id: `${name} ${value}`, name: called(value), isChosen: chosen.get(name) === value }));
  const howMany = (stage: string) => (first?.counts[stage as Stage] ?? 0).toLocaleString("en-GB");
  // The server counts for the others only what is not over. A press shows all, so a number there would be wrong.
  const groups: MenuGroup[] = [
    { name: "How far they are", items: items("state", Object.keys(STAGES), (stage) => `${says("state", stage)} (${howMany(stage)})`) },
    { name: "Given to", items: items("for", Object.keys(first?.agents ?? {}), nameOf) },
    { name: "Asked by", items: items("by", Object.keys(first?.askers ?? {}), nameOf) },
    { name: "May write in", items: items("scope", Object.keys(first?.scopes ?? {}), wayName) },
  ];
  const choose = (id: string) => {
    const at = id.indexOf(" ");
    const [name, value] = [id.slice(0, at) as Choice, id.slice(at + 1)];
    go(addressOf({ chosen, view }, name, chosen.get(name) === value ? null : value));
  };
  return <Menu trigger={
        <button type="button" className="sp">
          Filter
        </button>
      } groups={groups.filter((group) => group.items.length > 0)} onChoose={choose} />;
}

/** More come when a person nears the end. The button is for whoever does not scroll. */
export function More({ isAsking, onMore }: { isAsking: boolean; onMore: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  const last = useRef(onMore);
  useEffect(() => {
    last.current = onMore;
  });
  useEffect(() => {
    if (isAsking || !box.current) return;
    // It watches anew after each part, because the end can still be in sight then.
    const watcher = new IntersectionObserver((found) => found.some((one) => one.isIntersecting) && last.current(), { root: document.getElementById("scroll"), rootMargin: "600px" });
    watcher.observe(box.current);
    return () => watcher.disconnect();
  }, [isAsking]);
  return (
    <div ref={box}>
      <Button kind="quiet" disabled={isAsking} onClick={onMore}>
        Show more
      </Button>
    </div>
  );
}
