import { useState, type FormEvent } from "react";

import type { Agents, KindDoes, KindShown, MandateList } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Switch } from "../../design/controls.tsx";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { AGENTS, MANDATES } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { taskAddress } from "../journal/index.tsx";
import { mandateAddress, mandateName, nameOf } from "../words.ts";
import type { KindActs } from "./acts.ts";
import { Locked } from "./has.tsx";
import { doesNow } from "./words.ts";

type Own = { kind: KindShown; acts: KindActs; writes: boolean };

/** What a kind does, each in one sentence, and who works with it. */
export function Does({ kind, acts, writes }: Own) {
  const { say } = useTelling();
  const { me } = useSpace();
  const canApprove = me.role === "approve" || me.role === "manage";
  const [words, setWords] = useState("");
  const add = async (event: FormEvent) => {
    event.preventDefault();
    const sentence = words.trim();
    if (sentence && (await acts.does({ does: sentence }))) setWords("");
  };
  const off = async ({ id, words }: KindDoes) => {
    const done = await acts.does({ take_sentence: { id } });
    if (done) say({ says: "It does that no more.", undo: () => void acts.does({ does: words }, done.kind?.saw) });
  };
  return (
    <>
      <ul className="kind-lines" aria-label="What it does">
        {kind.does.map((one) => {
          const { says, hasSwitch } = doesNow(one);
          return (
            <li key={one.id} className="kr">
              <Sign name={one.stands === "note" ? "pen" : "bolt"} />
              <span className="kind-says">
                {one.words}
                {says && <small className="soft">{says}</small>}
                {one.last_task && <LastTask at={one.last_task} />}
              </span>
              {one.stands === "waits" && canApprove && <Button onClick={() => void acts.approve(one.id)}>Yes, do this</Button>}
              {one.stands === "note" && writes && kind.version != null && <AskFor one={one} acts={acts} />}
              {hasSwitch && <Switch name={one.words} isOn={one.on} disabled={!writes} onTurn={(on) => void acts.does({ switch: { id: one.id, on } })} />}
              {one.locked ? <Locked name="It always does this" /> : writes && <SignButton sign="close" name={`Take away: ${one.words}`} onClick={() => void off(one)} />}
            </li>
          );
        })}
      </ul>
      {!kind.does.length && !writes && <p className="soft">Nothing by itself.</p>}
      {writes && (
        <form className="kr" onSubmit={(event) => void add(event)}>
          <Sign name="plus" />
          <input aria-label="What it does" placeholder="Say it in your words: when …, then …" maxLength={400} value={words} onChange={(event) => setWords(event.target.value)} />
          {words.trim() && <Button isSubmit>Add</Button>}
        </form>
      )}
      <Works kind={kind} acts={acts} writes={writes} />
    </>
  );
}

function LastTask({ at }: { at: string }) {
  const { link } = useGoing();
  const { href, onOpen } = link(taskAddress(at));
  return (
    <small className="soft">
      <a href={href} onClick={onOpen}>
        The last task it made
      </a>
    </small>
  );
}

/** An agent can make a rule of a sentence. Until then nothing happens by itself. */
function AskFor({ one, acts }: { one: KindDoes; acts: KindActs }) {
  const { say } = useTelling();
  const [isOpen, setOpen] = useState(false);
  const { value } = useAnswer<Agents>(isOpen ? AGENTS : null);
  const items = (value?.agents ?? []).filter(({ stands }) => stands !== "out").map(({ agent }) => ({ id: agent, name: nameOf(agent), sign: "agent" as const }));
  const ask = async (agent: string) => {
    if (agent && (await acts.ask(agent, one))) say({ says: `${nameOf(agent)} is asked. Its rule will wait here for a yes.` });
  };
  return <Menu trigger={<Button kind="quiet">Ask an agent</Button>} groups={[{ name: "Make a rule of it", items: items.length ? items : [{ id: "", name: value ? "There is no agent" : "Opening…", isOff: true }] }]} onOpen={setOpen} onChoose={(id) => void ask(id)} />;
}

/** The agents and mandates that work with this kind. It gives them no right that they do not have. */
function Works({ kind, acts, writes }: Own) {
  const { link } = useGoing();
  const [isOpen, setOpen] = useState(false);
  const { value: agents } = useAnswer<Agents>(isOpen ? AGENTS : null);
  const { value: mandates } = useAnswer<MandateList>(isOpen ? MANDATES : null);
  const isNew = (key: string) => !kind.works.some((one) => one.key === key);
  const groups = [
    { name: "Agents", items: (agents?.agents ?? []).filter(({ agent }) => isNew(agent)).map(({ agent }) => ({ id: agent, name: nameOf(agent), sign: "agent" as const })) },
    { name: "Mandates", items: (mandates?.mandates ?? []).filter(({ mandate, approved }) => approved !== undefined && isNew(mandate)).map(({ mandate, title }) => ({ id: mandate, name: mandateName(mandate, title), sign: "seal" as const })) },
  ].filter(({ items }) => items.length);
  return (
    <section aria-label="Who works with it">
      <h2 className="kind-more">Who works with it</h2>
      <ul className="kind-lines">
        {kind.works.map(({ key, title, mandate }) => {
          const { href, onOpen } = link(mandate ? mandateAddress(key) : `/${key}`);
          const name = mandate ? title : nameOf(key);
          return (
            <li key={key} className="kr">
              <Sign name={mandate ? "seal" : "agent"} />
              <b>
                <a href={href} onClick={onOpen}>
                  <bdi>{name}</bdi>
                </a>
              </b>
              <span className="soft">{mandate ? "Mandate" : "Agent"}</span>
              {writes && <SignButton sign="close" name={`Take off ${name}`} onClick={() => void acts.does({ take_works: key })} />}
            </li>
          );
        })}
      </ul>
      {!kind.works.length && <p className="soft">Nobody yet.</p>}
      {writes && <Menu trigger={<Button kind="quiet"><Sign name="plus" />Agent or mandate</Button>} groups={groups.length ? groups : [{ items: [{ id: "", name: agents && mandates ? "There is no other one" : "Opening…", isOff: true }] }]} onOpen={setOpen} onChoose={(id) => void acts.does({ works: id })} />}
    </section>
  );
}

