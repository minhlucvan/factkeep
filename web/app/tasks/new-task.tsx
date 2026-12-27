import { useRef, useState, type KeyboardEvent } from "react";

import type { Agents, Assigned, TaskStory } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Menu, type MenuItem } from "../../design/menu.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import { Search } from "../../design/search.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { taskAddress } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { AGENTS, taskOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { many, nameOf, whyOf } from "../words.ts";
import { begun, changed, isFor, oneLine, pieceAt, sent, typed, without, type Asked, type Piece } from "./asked.ts";
import { Box } from "./task.tsx";
import "./tasks.css";

const WAY = [{ name: "Tasks", to: "/tasks" }];

/** An empty page that becomes a task. `wanted` is an agent from whose page someone came, and `like` a task that they ask
 * for again. */
export function NewTask({ wanted, like }: { wanted: string | null; like: string | null }) {
  const { me } = useSpace();
  const old = useAnswer<TaskStory>(like ? taskOf(like) : null);
  const decides = me.role === "approve" || me.role === "manage";
  if (!decides || (like && !old.value)) {
    return (
      <Page look={LOOKS.tasks} title="New task" way={WAY}>
        {decides ? <Waiting why={old.why} /> : <p>Your key may not ask for tasks here. Ask a person who may say yes in this space.</p>}
      </Page>
    );
  }
  return <Writing before={begun(wanted, like, old.value?.task)} wanted={wanted} />;
}

function Writing({ before: now, wanted }: { before: Asked; wanted: string | null }) {
  // The old task may go on while someone writes, and what stands here must not change with it.
  const [before] = useState(now);
  const [words, type] = useWords("/new", "task");
  const asked = isFor(words, before, wanted);
  const set = (next: Asked) => type(typed(next, before));
  const space = useSpace();
  const { tell, say } = useTelling();
  const { go } = useGoing();
  const [isSending, setSending] = useState(false);
  const { pieces } = asked;

  const start = async () => {
    const unnamed = pieces.findIndex(({ title }) => !oneLine(title));
    if (unnamed >= 0) {
      tell("Say in a few words what should be done.");
      return document.getElementById(`task-${unnamed}`)?.focus();
    }
    setSending(true);
    try {
      const made = await space.act<Assigned>("/v1/do/task.assign", { tasks: sent(asked) }, []);
      type("");
      say({ says: pieces.length > 1 ? `${many(pieces.length, "task")} are made.` : "The task is made." });
      go(taskAddress(made.tasks[0] ?? ""));
    } catch (error) {
      tell(whyOf(error));
      setSending(false);
    }
  };

  const one = (piece: Piece, at: number) => <Words piece={piece} at={at} many={pieces.length} set={(now) => set(changed(asked, at, now))} />;
  const [first, ...others] = pieces;
  if (!first) return null;
  const more: MenuItem[] = [
    { id: "scope", name: "May write in", sign: "folder", says: "It then writes only there and below it", isOff: asked.scope !== null },
    { id: "reads", name: "Reads first", sign: "doc", says: "Pages that belong to the task", isOff: asked.reads !== null },
    { id: "task", name: "One more task", sign: "list", says: "After this one, or together with it" },
  ];
  const add = (id: string) => {
    if (id === "scope") set({ ...asked, scope: "" });
    if (id === "reads") set({ ...asked, reads: "" });
    if (id === "task") set(pieceAt(asked, pieces.length));
  };
  const own: (Property | false)[] = [
    { id: "yes", name: "Needs your yes", sign: "tick", value: <input type="checkbox" className="tick" aria-label="Needs your yes" checked={asked.needsYes} onChange={(event) => set({ ...asked, needsYes: event.target.checked })} /> },
    asked.scope !== null && { id: "scope", name: "May write in", sign: "folder", value: <Box label="May write in" hint="such as prices" words={asked.scope} type={(scope) => set({ ...asked, scope: scope.replace(/\n/g, "") })} /> },
    asked.reads !== null && { id: "reads", name: "Reads first", sign: "doc", value: <Box label="Reads first" hint="reports/weekly, one page in each line" words={asked.reads} type={(reads) => set({ ...asked, reads })} /> },
  ];
  return (
    <Page look={LOOKS.tasks} title="New task" way={WAY} heading={<h1 className="unseen">New task</h1>}>
      <div className="asking">
        {one(first, 0)}
        <Properties all={[whoDoes(first.agent, (agent) => set(changed(asked, 0, { agent }))), ...own.filter((row) => row !== false)]} />
        {others.map((piece, place) => {
          const at = place + 1;
          return (
            <section key={at} aria-label={`Task ${at + 1}`} className="another">
              {one(piece, at)}
              <Properties
                all={[
                  whoDoes(piece.agent, (agent) => set(changed(asked, at, { agent }))),
                  { id: "begins", name: "Begins", sign: "start", value: <Begins piece={piece} choose={(begins) => set(changed(asked, at, { begins }))} /> },
                ]}
              />
              <SignButton sign="close" name={`Take task ${at + 1} out`} onClick={() => set(without(asked, at))} />
            </section>
          );
        })}
        <div className="asking-acts">
          <Button kind="main" disabled={isSending} onClick={() => void start()}>
            {pieces.length > 1 ? `Start these ${pieces.length} tasks` : "Start"}
          </Button>
          <Menu trigger={<Button kind="quiet">+ Add</Button>} groups={[{ items: more }]} onChoose={add} />
        </div>
      </div>
    </Page>
  );
}

/** A title and a text, as on every page. Enter goes from the one to the other. */
function Words({ piece: { title, text }, at, many: count, set }: { piece: Piece; at: number; many: number; set: (now: Partial<Piece>) => void }) {
  const below = useRef<HTMLDivElement>(null);
  const goOn = (event: KeyboardEvent) => {
    if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
    event.preventDefault();
    below.current?.querySelector("textarea")?.focus();
  };
  const which = count > 1 ? `, task ${at + 1}` : "";
  return (
    <>
      <div className="asking-title">
        <Box id={`task-${at}`} label={`What should be done?${which}`} hint="What should be done?" words={title} type={(now) => set({ title: now.replace(/\n/g, " ") })} onKeyDown={goOn} autoFocus {...(at === 0 && { "data-begins": true })} />
      </div>
      <div ref={below} className="asking-text">
        <Box label={`What you need${which}`} hint="Say what you need, in your own words." words={text} type={(now) => set({ text: now })} />
      </div>
    </>
  );
}

function whoDoes(agent: string, choose: (agent: string) => void): Property {
  return { id: "for", name: "Given to", sign: "agent", value: <Who agent={agent} choose={choose} /> };
}

function Who({ agent, choose }: { agent: string; choose: (agent: string) => void }) {
  const { value } = useAnswer<Agents>(AGENTS);
  const known = value?.agents.filter(({ stands }) => stands !== "out") ?? [];
  // A name that is chosen already stays, whether the list knows it or not.
  const names = [...new Set([...known.map((one) => one.agent), ...(agent ? [agent] : [])])].sort();
  const jobs = new Map(known.map((one) => [one.agent, one.job]));
  const all = [
    { id: "anyone", name: "Anyone", sign: "people" as const, says: "Whoever comes first" },
    ...names.map((name) => ({ id: name, name: nameOf(name), sign: "agent" as const, ...(jobs.get(name) && { says: jobs.get(name) }) })),
  ];
  const called = agent ? nameOf(agent) : "Anyone";
  return (
    <Search
      trigger={<button type="button" className="value">{called}</button>}
      name={`Given to ${called}`}
      hint="Search for an agent"
      all={all as Parameters<typeof Search>[0]["all"]}
      chosen={agent || "anyone"}
      onChoose={(id) => choose(id === "anyone" ? "" : id)}
      counted={(found) => many(found, "name")}
    />
  );
}

const BEGINS = { after: "After what stands above", with: "Together with the one above" } as const;

function Begins({ piece: { begins }, choose }: { piece: Piece; choose: (begins: Piece["begins"]) => void }) {
  return (
    <Menu
      trigger={
        <button type="button" className="value" aria-label={`Begins ${BEGINS[begins].toLowerCase()}`}>
          {BEGINS[begins]}
        </button>
      }
      groups={[{ items: (Object.keys(BEGINS) as Piece["begins"][]).map((id) => ({ id, name: BEGINS[id], isChosen: id === begins })) }]}
      onChoose={(id) => choose(id as Piece["begins"])}
    />
  );
}
