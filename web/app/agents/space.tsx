import { useState, type ReactNode } from "react";

import type { Agents, Journal, Reviewed, Task, TaskStory, Tasks, TextFile, Tips } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Note } from "../../design/note.tsx";
import { Sign } from "../../design/signs.tsx";
import { Table } from "../../design/table.tsx";
import { Tile } from "../../design/tile.tsx";
import { Views } from "../../design/views.tsx";
import { inOneLine } from "../apart.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { rowsOf, TONES } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { useAll, useParts } from "../parts.ts";
import type { One } from "../people/index.tsx";
import { calledOf, fileOf, journalOf, reviewOf, taskOf, tasksOf, tipsOf } from "../questions.ts";
import { Reading } from "../reading/index.tsx";
import { Grows, stageOf } from "../tasks/index.tsx";
import { useAnswer, useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { ago, daysAgo, large, many, nameOf, plainTitle, wayName, whyOf } from "../words.ts";
import { knowledgeOf, skillsIn, tipFrom, type SkillFile } from "./folder.ts";
import { isOff, pageAddressOf, placeAddress, PLACES, standOf, useJob, type BroughtPage, type Harnessed, type PlaceId } from "../harness/index.ts";
import { ItsSpace } from "./its-space.tsx";
import { ByStage, TaskRowLine } from "./its-tasks.tsx";
import { withoutWho } from "./made.ts";
import { rowOf } from "./rows.ts";

type Line = Agents["agents"][number];
type Own = { agent: string; line: Line; one: One; harnessed: Harnessed; page: BroughtPage };

const named = (id: PlaceId) => PLACES.find((one) => one.id === id) ?? PLACES[0];

/** The folder of an agent. What counts is the approved version of it, and a newer one waits in sight. */
export function AgentSpace({ at, query, ...own }: Own & { at: PlaceId; query: URLSearchParams }) {
  const { agent, page } = own;
  const name = nameOf(agent);
  const root = `Space of ${name}`;
  const top = [
    { name: page.title, to: pageAddressOf(page) },
    { name, to: `/${agent}` },
  ];
  const way = [...top, { name: root, to: placeAddress(agent, "space") }];
  const skill = at === "skills" ? query.get("skill") : null;
  if (skill) return <OneSkill {...own} id={skill} way={[...way, { name: "Skills", to: placeAddress(agent, "skills") }]} />;
  if (at === "space")
    return (
      <Page look={LOOKS.agent} title={root} way={top}>
        <Root {...own} />
      </Page>
    );
  const { name: title, look } = named(at);
  return (
    <Page look={look} title={title} way={way} isWide={at === "tasks" || at === "knowledge"}>
      <div className="of-agent">
        {at === "tasks" && <ItsTasks {...own} isBoard={query.get("view") === "board"} />}
        {at === "skills" && <Skills {...own} />}
        {at === "knowledge" && <Knowledge {...own} />}
        {at === "drafts" && <Drafts {...own} />}
        {at === "journal" && <ItsJournal agent={agent} />}
      </div>
    </Page>
  );
}

const versionOf = ({ approved, waits }: Line): number | undefined => approved ?? waits;

/** The approved folder, with its files and the decision about it. */
function useFolder(line: Line): { value: Reviewed | undefined; why: unknown } {
  const version = versionOf(line);
  return useAnswer<Reviewed>(version === undefined ? null : reviewOf(line.agent, version));
}

/** The tasks that were given to it, and those that it took. */
function useTasks({ agent, one }: Own) {
  const { parts, why, more, isAsking } = useParts<Tasks>((next) => tasksOf({ for: agent }, next));
  const listed = parts?.flatMap(({ lines }) => lines) ?? [];
  const known = new Set(listed.map(({ key }) => key));
  const taken = (one.works?.works ?? []).map(({ task }) => task).filter((task) => !known.has(task));
  const { values } = useAll<TaskStory>(taken.map(taskOf));
  const lines = [...new Map([...values.map(({ line }) => line), ...listed].map((line) => [line.key, line])).values()];
  return { lines: parts && lines, why, more, isAsking };
}

/** The results that wait for a yes: the drafts of its tasks that have no place yet. */
function useDrafts(own: Own) {
  const { lines, why } = useTasks(own);
  const open = lines?.filter(({ decide, state }) => decide?.length || typeof state === "object") ?? [];
  const { values, isAsking } = useAll<TaskStory>(open.map(({ key }) => taskOf(key)));
  const drafts = values.flatMap(({ task, line }) => (task.drafts ?? []).filter(({ stands }) => !stands).map((draft) => ({ ...draft, title: plainTitle(line.title) })));
  const names = useAnswer<{ names: Record<string, string> }>(calledOf(drafts.map(({ key }) => key)));
  return { drafts: lines && !isAsking ? drafts.map((draft) => ({ ...draft, name: names.value?.names[draft.key] ?? `A draft for ${draft.title}` })) : undefined, why };
}

function useKnowledge(agent: string) {
  const { value, why } = useAnswer<Tips>(tipsOf(""));
  return { tips: value && knowledgeOf(value.tips, agent), why };
}

const firstAnd = (names: readonly string[], none = "none yet"): string => (names.length ? `${names[0]}${names.length > 1 ? `, and ${names.length - 1} more` : ""}` : none);

function Root(own: Own) {
  const { agent, line, harnessed } = own;
  const { me } = useSpace();
  const { link } = useGoing();
  const folder = useFolder(line);
  const { lines } = useTasks(own);
  const { drafts } = useDrafts(own);
  const { tips } = useKnowledge(agent);
  const journal = useAnswer<Journal>(journalOf(agent, null, 1));
  const stand = standOf(harnessed, me.name, Date.now());
  const job = useJob(harnessed, stand);
  const inWork = lines?.filter((one) => stageOf(one) === "claimed").length ?? 0;
  const next = lines?.filter((one) => ["ready", "blocked", "waiting"].includes(stageOf(one))).length ?? 0;
  const [last] = rowsOf(journal.value?.entries ?? [], me.name, false);
  const says: Record<Exclude<PlaceId, "space">, string> = {
    tasks: lines ? (inWork || next ? [inWork && `${inWork} in work`, next && `${next} next`].filter(Boolean).join(", ") : "none now") : "",
    skills: folder.value ? firstAnd(skillsIn(folder.value).map(({ name }) => name)) : "",
    knowledge: tips ? firstAnd(tips.map(({ tip }) => tip.title)) : "",
    drafts: drafts ? firstAnd(drafts.map(({ name }) => name), "none now") : "",
    journal: last ? `last entry ${daysAgo(Date.parse(last.at), Date.now()).toLowerCase()}` : journal.value ? "nothing yet" : "",
  };
  const by = folder.value?.decision?.act === "approve" ? folder.value.decision.by : null;
  const write = link(`/${agent}`);
  return (
    <div className="of-agent">
      <p className="deep-state soft">
        {by && (
          <span>
            <i className="light" aria-hidden="true" />
            Handbook approved by <bdi>{by === me.name ? "you" : nameOf(by)}</bdi>
          </span>
        )}
        <span>
          <Sign name="folder" /> {agent}
        </span>
      </p>
      <div className="deep-at">
        <Sign name="agent" />
        <span>
          <b>{stand.words}.</b> <bdi>{job?.name}</bdi>
        </span>
        <a className="button line" href={write.href} onClick={write.onOpen}>
          {me.role === "read" || isOff(stand) ? `Open ${nameOf(agent)}` : "Write to it"}
        </a>
      </div>
      <Newer line={line} />
      <ul className="places" aria-label="In this folder">
        {PLACES.filter(({ id }) => id !== "space").map(({ id, name, look }) => {
          const { href, onOpen } = link(placeAddress(agent, id));
          return (
            <li key={id}>
              <a href={href} onClick={onOpen}>
                <Tile look={look} />
                <span>
                  <b>{name}</b>
                  <small>
                    <bdi>{says[id as Exclude<PlaceId, "space">]}</bdi>
                  </small>
                </span>
              </a>
            </li>
          );
        })}
      </ul>
      <ItsSpace agent={agent} />
      <Handbook line={line} title={nameOf(agent)} />
    </div>
  );
}

/** A version of the folder that waits. The approved words go on to count. */
function Newer({ line: { agent, approved, waits } }: { line: Line }) {
  const { me } = useSpace();
  const { href, onOpen } = useGoing().link(`/w/${agent}`);
  if (waits === undefined) return null;
  return (
    <Note
      action={
        <a className="button line" href={href} onClick={onOpen}>
          {me.role === "approve" || me.role === "manage" ? "Read it and decide" : "Read it"}
        </a>
      }
    >
      {approved === undefined ? "Nobody said yes to this folder yet, so the agent does not start." : "Other words for its handbook or its skills wait for a yes. Until then the old ones count."}
    </Note>
  );
}

function Handbook({ line, title }: { line: Line; title: string }) {
  const version = versionOf(line);
  const { value, why } = useAnswer<TextFile>(version === undefined ? null : fileOf(line.agent, version, "AGENTS.md"));
  return (
    <section aria-label="Handbook">
      <h2>Handbook</h2>
      {version === undefined ? <p className="soft">It has no handbook.</p> : value ? <div className="handbook"><Reading file={value} without={title} /></div> : <Waiting why={why} />}
    </section>
  );
}

const GROUPS = [
  { name: "Works on it", stages: ["claimed"] },
  { name: "Waits for a person", stages: ["waiting"] },
  { name: "Next", stages: ["ready", "blocked"] },
  { name: "Done", stages: ["done", "dropped"] },
] as const;

/** The same tasks as on the page of all tasks. */
function ItsTasks({ isBoard, ...own }: Own & { isBoard: boolean }) {
  const { agent } = own;
  const { me } = useSpace();
  const { link } = useGoing();
  const { lines, why, more, isAsking } = useTasks(own);
  const row = (one: NonNullable<typeof lines>[number]) => rowOf(one, me.name);
  return (
    <>
      <p>What {nameOf(agent)} works on, and what comes next. These are the same tasks as in Team.</p>
      <Views
        all={[
          { name: "List", sign: "list", isShown: !isBoard, ...link(placeAddress(agent, "tasks"), "beside") },
          { name: "Board", sign: "board", isShown: isBoard, ...link(placeAddress(agent, "tasks", { view: "board" }), "beside") },
        ]}
      />
      {!lines ? (
        <Waiting why={why} />
      ) : !lines.length ? (
        <p className="soft">It has no tasks yet.</p>
      ) : isBoard ? (
        <ByStage rows={lines.map(row)} isWhole={!more} />
      ) : (
        GROUPS.map(({ name, stages }) => {
          const some = lines.filter((one) => (stages as readonly string[]).includes(stageOf(one)));
          return (
            some.length > 0 && (
              <section key={name} aria-label={name}>
                <h2>{name}</h2>
                <ul className="lst">
                  {some.map((one) => (
                    <TaskRowLine key={one.key} row={row(one)} />
                  ))}
                </ul>
              </section>
            )
          );
        })
      )}
      {more && (
        <Button kind="quiet" disabled={isAsking} onClick={more}>
          Show more
        </Button>
      )}
    </>
  );
}

const skillAddress = (agent: string, id: string) => placeAddress(agent, "skills", { skill: id });

function Skills({ agent, line }: Own) {
  const folder = useFolder(line);
  const { go } = useGoing();
  const { link } = useGoing();
  const all = skillsIn(folder.value);
  const version = versionOf(line) ?? 0;
  const { values } = useAll<TextFile>(all.map(({ path }) => fileOf(agent, version, path)));
  const texts = new Map(values.map((file) => [file.path, file]));
  return (
    <>
      <p>How {nameOf(agent)} does a kind of work. It gets the approved version before each start.</p>
      <Newer line={line} />
      {!folder.value ? (
        <Waiting why={folder.why} />
      ) : all.length ? (
        <Table
          name="Skills"
          first="Name"
          columns={[{ id: "about", name: "What it is for", sign: "text" }]}
          rows={all.map(({ path, id, name }) => ({ id, look: LOOKS.skills, name, href: link(skillAddress(agent, id)).href, cells: { about: <bdi>{aboutIn(texts.get(path))}</bdi> } }))}
          onOpen={(id, event) => {
            if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
            event.preventDefault();
            go(skillAddress(agent, id));
          }}
        />
      ) : (
        <p className="soft">It has no skills yet. They lie in its folder, below “skills”.</p>
      )}
    </>
  );
}

/** What a skill says of itself: its own line for that, or else its first sentence. */
function aboutIn(file: TextFile | undefined): string {
  const all = file?.blocks ?? [];
  const said = all.map(({ text }) => /(?:^|\n)description:\s*(.+)/.exec(text)?.[1]).find(Boolean);
  return said?.replace(/^["']|["']$/g, "") ?? all.find(({ shape, text }) => shape === "paragraph" && text && !/^name:/.test(text))?.text.split(/(?<=[.!?])\s/)[0] ?? "";
}

function OneSkill({ agent, line, id, way }: Own & { id: string; way: { name: string; to: string }[] }) {
  const folder = useFolder(line);
  const skill: SkillFile | undefined = skillsIn(folder.value).find((one) => one.id === id);
  const text = useAnswer<TextFile>(skill ? fileOf(agent, versionOf(line) ?? 0, skill.path) : null);
  const title = skill?.name ?? "Skill";
  return (
    <Page look={LOOKS.skills} title={title} way={way}>
      <div className="of-agent">
        <Newer line={line} />
        {folder.value && !skill ? <p role="alert">This agent has no such skill.</p> : text.value ? <Reading file={text.value} without={title} /> : <Waiting why={folder.why ?? text.why} />}
      </div>
    </Page>
  );
}

/** What it learned, and what people wrote for it. */
function Knowledge({ agent }: Own) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { tips, why } = useKnowledge(agent);
  const { go } = useGoing();
  const [isOpen, setOpen] = useState(false);
  const name = nameOf(agent);
  return (
    <>
      <p>What {name} learned while it worked. You can write here, too.</p>
      {me.role !== "read" && (isOpen ? <Teach agent={agent} onClose={() => setOpen(false)} /> : <div className="acts"><Button onClick={() => setOpen(true)}>New</Button></div>)}
      {!tips ? (
        <Waiting why={why} />
      ) : tips.length ? (
        <Table
          name="Knowledge"
          first="Name"
          columns={[
            { id: "when", name: "When", sign: "text" },
            { id: "helped", name: "Helped", sign: "number" },
            { id: "by", name: "From", sign: "person" },
            { id: "gets", name: "Who gets it", sign: "people" },
          ]}
          rows={tips.map(({ key, version, tip, helped, judged, by, reach }) => ({
            id: `/w/${key}?v=${version}`,
            look: LOOKS.knowledge,
            name: <bdi>{tip.title}</bdi>,
            href: link(`/w/${key}?v=${version}`).href,
            cells: {
              when: <bdi>{tip.when}</bdi>,
              helped: judged ? `${helped} of ${judged}` : "Not judged yet",
              by: by && <bdi>{by === me.name ? "You" : nameOf(by)}</bdi>,
              gets: <Label tone={reach === "proven" && !key.startsWith(`${agent}/`) ? "green" : "grey"}>{reach === "proven" && !key.startsWith(`${agent}/`) ? "Every agent" : `Only ${name}`}</Label>,
            },
          }))}
          onOpen={(to, event) => {
            if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
            event.preventDefault();
            go(to);
          }}
        />
      ) : (
        <p className="soft">Nothing yet.</p>
      )}
    </>
  );
}

/** A person writes plain words, and no form. */
function Teach({ agent, onClose }: { agent: string; onClose: () => void }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [words, type] = useWords(agent, "knowledge");
  const [isSending, setSending] = useState(false);
  const name = nameOf(agent);
  const save = async () => {
    setSending(true);
    try {
      const { key, tip } = tipFrom(agent, words, space.me.name);
      await space.act("/v1/team/push", { artifacts: [{ key, artifact: { _tip: tip } }] }, [tipsOf("")]);
      type("");
      say({ says: `${name} gets this with its next task.` });
      onClose();
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return (
    <div className="write">
      <Grows label={`What should ${name} know?`} hint={`What should ${name} know? The first line is the title.`} words={words} type={type} autoFocus maxLength={2_000} />
      <div className="acts">
        <small className="soft">Only {name} gets this, with every task from now on.</small>
        <Button kind="quiet" onClick={onClose}>
          Leave it
        </Button>
        <Button kind="main" disabled={isSending || !words.trim()} onClick={() => void save()}>
          Save
        </Button>
      </div>
    </div>
  );
}

const whereOf = ({ place, stays }: NonNullable<Task["drafts"]>[number]): string => (stays ? "The steps or a person decide where it goes" : `It goes to ${wayName(place)}`);

function Drafts(own: Own) {
  const { drafts, why } = useDrafts(own);
  return (
    <>
      <p>What {nameOf(own.agent)} handed in and nobody approved yet. A draft goes to its place when somebody says yes.</p>
      {!drafts ? (
        <Waiting why={why} />
      ) : drafts.length ? (
        <ul className="rows" aria-label="Drafts">
          {drafts.map((draft) => (
            <Row key={draft.key} look={lookOf(draft.key, {})} name={draft.name} to={`/w/${draft.key}`} says={whereOf(draft)} />
          ))}
        </ul>
      ) : (
        <p className="soft">Nothing here right now.</p>
      )}
    </>
  );
}

function Row({ look, name, to, says }: { look: Parameters<typeof Tile>[0]["look"]; name: string; to: string; says: string }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <li>
      <a className="ln" href={href} onClick={onOpen}>
        <Tile look={look} />
        <b>
          <bdi>{name}</bdi>
        </b>
        <span className="x soft">
          <bdi>{says}</bdi>
        </span>
      </a>
    </li>
  );
}

/** What it did, learned and asked. It is worked out from what is stored, so nobody writes here. */
export function ItsJournal({ agent, most }: { agent: string; most?: number }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { parts, why, more, isAsking } = useParts<Journal>((next) => journalOf(agent, next));
  const all = rowsOf(parts?.flatMap(({ entries }) => entries) ?? [], me.name, !more);
  const rows = all.slice(0, most);
  const now = Date.now();
  const days = new Map<string, typeof rows>();
  for (const row of rows) {
    const day = daysAgo(Date.parse(row.at), now);
    days.set(day, [...(days.get(day) ?? []), row]);
  }
  const list = (some: typeof rows): ReactNode => (
    <ul className="rows">
      {some.map(({ id, kind, sentence, at, to }) => {
        const { href, onOpen } = link(to);
        return (
          <li key={id}>
            <a className="ln" href={href} onClick={onOpen}>
              <Label tone={TONES[kind]}>{kind}</Label>
              <span className="x">{inOneLine(withoutWho(sentence, agent))}</span>
              <time className="soft r" dateTime={at}>
                {ago(Date.parse(at), now)}
              </time>
            </a>
          </li>
        );
      })}
    </ul>
  );
  return (
    <>
      {most === undefined && <p>What {nameOf(agent)} did, learned and asked. It writes itself, so nobody can change it.</p>}
      {!parts ? (
        <Waiting why={why} />
      ) : !rows.length ? (
        <p className="soft">Nothing yet.</p>
      ) : most !== undefined ? (
        list(rows)
      ) : (
        [...days].map(([day, some]) => (
          <section key={day} aria-label={large(day)}>
            <h2>{large(day)}</h2>
            {list(some)}
          </section>
        ))
      )}
      {most === undefined && more && (
        <Button kind="quiet" disabled={isAsking} onClick={more}>
          Show more
        </Button>
      )}
    </>
  );
}

/** How many skills and how much knowledge it has, for its own page. */
export function InItsSpace(own: Own) {
  const folder = useFolder(own.line);
  const { tips } = useKnowledge(own.agent);
  const skills = skillsIn(folder.value);
  return (
    <ul className="rows" aria-label="In its space">
      <Row look={LOOKS.skills} name="Skills" to={placeAddress(own.agent, "skills")} says={skills.length ? `${many(skills.length, "skill")}: ${skills.map(({ name }) => name).join(", ")}` : "none yet"} />
      <Row look={LOOKS.knowledge} name="Knowledge" to={placeAddress(own.agent, "knowledge")} says={tips?.length ? tips.map(({ tip }) => tip.title).join(", ") : "none yet"} />
    </ul>
  );
}
