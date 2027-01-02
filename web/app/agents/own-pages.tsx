import { useState } from "react";

import type { AgentSetup, Agents, TextFile, Tips } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Note } from "../../design/note.tsx";
import { Table } from "../../design/table.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { PAGES, placeAddress, skillAddress, skillsIn, useFolder, versionOf, type PageId } from "../harness/index.ts";
import { To } from "../link.tsx";
import { useFileText } from "../page/index.tsx";
import { LOOKS } from "../looks.ts";
import { Plain } from "../plain.tsx";
import { useAll } from "../parts.ts";
import { fileOf, setupOf, tipsOf } from "../questions.ts";
import { Reading } from "../reading/index.tsx";
import { Grows } from "../tasks/index.tsx";
import { useAnswer, useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";
import { Beside } from "./yes.tsx";
import { needsYesOf } from "./one-click.ts";
import { knowledgeOf, tipFrom } from "./folder.ts";

type Line = Agents["agents"][number];

/** The pages of an agent that come out of its folder: its handbook, each skill, and what it learned. */
export function ItsPage({ line, title, at, query }: { line: Line; title: string; at: PageId; query: URLSearchParams }) {
  const { agent } = line;
  const folder = useFolder(line);
  const { value: setup } = useAnswer<AgentSetup>(setupOf(agent));
  const id = at === "skill" ? query.get("skill") : null;
  const skill = skillsIn(folder.value).find((one) => one.id === id);
  const waits = needsYesOf(line, setup);
  const waitText = waits ? setup?.handbook ?? undefined : undefined;
  const top = [{ name: "Members", to: "/people" }, { name: title, to: `/${agent}` }];
  const { look, name } = PAGES[at];
  return (
    <Page look={look} title={skill?.name ?? name} way={at === "handbook" ? top : [...top, { name: PAGES.handbook.name, to: placeAddress(agent, "handbook") }]} isWide={at === "learned"}>
      <div className="of-agent">
        {at !== "learned" && <Newer line={line} />}
        {at === "learned" ? (
          <Learned agent={agent} />
        ) : at === "skill" ? (
          skill ? <File line={line} path={skill.path} title={skill.name} /> : folder.value ? <p role="alert">This agent has no such skill.</p> : <Waiting why={folder.why} />
        ) : (
          <>
            <Handbook line={line} title={title} text={waitText} />
            {waits && setup && <Beside agent={agent} beside={setup.beside} version={setup.version} />}
            <Below line={line} />
          </>
        )}
      </div>
    </Page>
  );
}

/** Whoever may write does so right here, in the newest version. The others read the one that counts. */
function File({ line, path, title }: { line: Line; path: string; title: string }) {
  const { me } = useSpace();
  const newest = line.waits ?? line.approved;
  const isMine = me.role !== "read" && line.stands !== "out" && newest !== undefined;
  const { part, why } = useFileText(isMine);
  // Without the editor the text can still be read.
  if (!isMine || why !== undefined) return <ToRead line={line} path={path} title={title} />;
  return part ? <part.FileText key={path} of={line.agent} path={path} version={newest} without={title} /> : <Waiting why={undefined} />;
}

function ToRead({ line, path, title }: { line: Line; path: string; title: string }) {
  const { value, why } = useAnswer<TextFile>(fileOf(line.agent, versionOf(line) ?? 0, path));
  return value ? <Reading file={value} without={title} /> : <Waiting why={why} />;
}

/** What it is for. With `text` it is the words as the server gives them, such as admin's before its yes. */
export function Handbook({ line, title, text }: { line: Line; title: string; text?: string }) {
  return (
    <section aria-label="Handbook">
      {text !== undefined ? (
        <div className="handbook">
          <Plain text={text} />
        </div>
      ) : versionOf(line) === undefined ? (
        <p className="soft">It has no handbook. An agent with a login and no folder was made by hand.</p>
      ) : (
        <div className="handbook">
          <File line={line} path="AGENTS.md" title={title} />
        </div>
      )}
    </section>
  );
}

/** The pages below the handbook. */
function Below({ line }: { line: Line }) {
  const { agent } = line;
  const version = versionOf(line);
  const all = skillsIn(useFolder(line).value);
  const { values } = useAll<TextFile>(all.map(({ path }) => fileOf(agent, version ?? 0, path)));
  const texts = new Map(values.map((file) => [file.path, file]));
  return (
    <section aria-label="Pages">
      <h2>Pages</h2>
      <ul className="its-space">
        {all.map(({ path, id, name }) => (
          <li key={id}>
            <To to={skillAddress(agent, id)}>
              <Tile look={LOOKS.skills} />
              <span>{name}</span>
              <small>
                <bdi>{aboutIn(texts.get(path))}</bdi>
              </small>
            </To>
          </li>
        ))}
        <li>
          <To to={placeAddress(agent, "learned")}>
            <Tile look={PAGES.learned.look} />
            <span>{PAGES.learned.name}</span>
          </To>
        </li>
      </ul>
      {version !== undefined && (
        <p>
          <To to={`/w/${agent}?v=${version}`}>All files of its folder</To>
        </p>
      )}
    </section>
  );
}

/** A version of the folder that waits. The approved words go on to count, and the same button above is the new yes. */
export function Newer({ line: { approved, waits, stands } }: { line: Line }) {
  if (waits === undefined || stands === "out") return null;
  return (
    <Note>
      {approved === undefined
        ? "Nobody has said yes to this agent yet. Its handbook is on this page; the button starts it with your yes."
        : "A new version of its handbook or its skills waits for a yes. Until then the old one counts."}
    </Note>
  );
}

/** What a skill says of itself: its own line for that, or else its first sentence. */
function aboutIn(file: TextFile | undefined): string {
  const all = file?.blocks ?? [];
  const said = all.map(({ text }) => /(?:^|\n)description:\s*(.+)/.exec(text)?.[1]).find(Boolean);
  return said?.replace(/^["']|["']$/g, "") ?? all.find(({ shape, text }) => shape === "paragraph" && text && !/^name:/.test(text))?.text.split(/(?<=[.!?])\s/)[0] ?? "";
}

function useKnowledge(agent: string) {
  const { value, why } = useAnswer<Tips>(tipsOf(""));
  return { tips: value && knowledgeOf(value.tips, agent), why };
}

/** What it learned, and what people wrote for it. */
function Learned({ agent }: { agent: string }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { tips, why } = useKnowledge(agent);
  const { go } = useGoing();
  const [isOpen, setOpen] = useState(false);
  const name = nameOf(agent);
  return (
    <>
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
