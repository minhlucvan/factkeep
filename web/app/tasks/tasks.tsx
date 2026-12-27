import { useEffect, useRef } from "react";

import type { Stage, TaskStory, Tasks as Part, Today } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Line, Lines } from "../../design/line.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { taskAddress } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { useAll, useParts } from "../parts.ts";
import { taskOf, tasksOf, TODAY } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { ago, nameOf, wayName, wholeTime } from "../words.ts";
import { behind, countOf, isStage, isWanted, rowOf, STAGES, type TaskRow } from "./says.ts";
import { Written } from "./words.tsx";
import "./tasks.css";

/** What one can choose, by its name in the address, with its name on the server. */
const CHOICES = { state: "stage", for: "for", by: "asked_by", scope: "scope" } as const;
type Choice = keyof typeof CHOICES;
const ALL = Object.keys(CHOICES) as Choice[];

/** All tasks, and first of them those that wait for a person. The address says what is chosen, so it can be shared. */
export function Tasks({ query }: { query: URLSearchParams }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const decides = me.role === "approve" || me.role === "manage";
  const chosen = new Map(ALL.flatMap((name) => (query.get(name) ? [[name, query.get(name) ?? ""]] : [])));
  const make = link(`/new${chosen.has("for") ? `?${new URLSearchParams({ for: chosen.get("for") ?? "" })}` : ""}`);
  return (
    <Page look={LOOKS.tasks} title="Tasks" isWide>
      <div className="tasks-bar">
        <Bar chosen={chosen as ReadonlyMap<Choice, string>} />
        {decides && (
          <a className="button main" href={make.href} onClick={make.onOpen}>
            New task
          </a>
        )}
      </div>
      {/* Another choice is another list, which begins at its top. */}
      <List key={String(query)} chosen={chosen as ReadonlyMap<Choice, string>} />
    </Page>
  );
}

const askedOf = (chosen: ReadonlyMap<Choice, string>) => Object.fromEntries([...chosen].map(([name, value]) => [CHOICES[name], value]));

/** How many there are, what they are narrowed to, and the way to narrow them. It stays when the list changes, so that the
 * new number is said and the keyboard is where it was. */
function Bar({ chosen }: { chosen: ReadonlyMap<Choice, string> }) {
  const { value } = useAnswer<Part>(tasksOf(askedOf(chosen)));
  return (
    <>
      <p role="status">{value && countOf(value.total)}</p>
      <Chosen chosen={chosen} />
      <Filter chosen={chosen} first={value} />
    </>
  );
}

function List({ chosen }: { chosen: ReadonlyMap<Choice, string> }) {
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
  const rows = [...lines.values()].map((line) => rowOf(line, me.name));
  const [first] = parts ?? [];
  const lost = parts?.reduce((sum, { unreadable = [] }) => sum + unreadable.length, 0) ?? 0;
  // All at once, so that nothing moves away under a finger.
  if (!first || (isWhole && (!waiting.value || !today.value || isLooking))) return <Waiting why={why ?? waiting.why ?? today.why} />;
  const left = behind(today.value?.yes);
  return (
    <>
      {left && <p className="soft small">{left}</p>}
      {rows.length > 0 ? (
        <Lines label="Tasks">
          {rows.map((row) => (
            <Row key={row.id} row={row} />
          ))}
        </Lines>
      ) : (
        <p className="soft">{chosen.size ? "No task fits this choice." : "Nobody asked for anything yet. A new task is a page: say on it what you need."}</p>
      )}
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

const addressOf = (chosen: ReadonlyMap<Choice, string>, name: Choice, value: string | null): string => {
  const next = new Map(chosen);
  if (value === null) next.delete(name);
  else next.set(name, value);
  return `/tasks${next.size ? `?${new URLSearchParams([...next])}` : ""}`;
};

/** What the list is narrowed to. A press takes it away. */
function Chosen({ chosen }: { chosen: ReadonlyMap<Choice, string> }) {
  const { go } = useGoing();
  return [...chosen].map(([name, value]) => (
    <Button key={name} aria-label={`Only ${says(name, value)}. Take this away`} onClick={() => go(addressOf(chosen, name, null))}>
      <bdi>{says(name, value)}</bdi>
      <Sign name="close" />
    </Button>
  ));
}

function Filter({ chosen, first }: { chosen: ReadonlyMap<Choice, string>; first: Part | undefined }) {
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
    go(addressOf(chosen, name, chosen.get(name) === value ? null : value));
  };
  return <Menu trigger={<Button kind="quiet">Filter</Button>} groups={groups.filter((group) => group.items.length > 0)} onChoose={choose} />;
}

function Row({ row }: { row: TaskRow }) {
  const { link } = useGoing();
  const at = Date.parse(row.at);
  return (
    <Line
      look={LOOKS.tasks}
      name={<Written words={row.name} />}
      {...link(taskAddress(row.id))}
      beside={
        <>
          <Label tone={row.label.tone}>{row.label.words}</Label>
          {row.says.map((words) => (
            <bdi key={words} className="soft">
              {words}
            </bdi>
          ))}
          <time className="soft" dateTime={row.at} title={wholeTime(at)}>
            {ago(at, Date.now())}
          </time>
        </>
      }
      says={
        row.asks && (
          <p className="small task-asks">
            <bdi>{row.asks}</bdi>
          </p>
        )
      }
    />
  );
}

/** More come when a person nears the end. The button is for whoever does not scroll. */
function More({ isAsking, onMore }: { isAsking: boolean; onMore: () => void }) {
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
