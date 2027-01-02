import { useEffect, useRef, useState } from "react";

import type { Agents, Offered } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { Paste } from "../../design/paste.tsx";
import { Properties } from "../../design/properties.tsx";
import { Sign } from "../../design/signs.tsx";
import { Page } from "../frame/index.tsx";
import { agentLine } from "../coming-in.ts";
import { LetIn, type Stage } from "../let-in.tsx";
import { To } from "../link.tsx";
import { LOOKS } from "../looks.ts";
import { bring } from "../bring.ts";
import { AGENTS, AT_WORK, OFFERED, PLUGINS, TODAY } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { OWN_AGENT, whyOf } from "../words.ts";
import { filesOf, keyOf, PRESETS, programOfWith, WITH_CHOICES, type Draft } from "./new.ts";
import { WITH, type WithId } from "./one-click.ts";
import "./new-agent.css";

const HINT = "Add an agent";
const WAY = [{ name: "Members", to: "/people" }];

/** Someone new who is no person: the small form, or the line for one that is there already. */
export function NewAgent({ has }: { has: boolean }) {
  const { me } = useSpace();
  if (me.role === "read") {
    return (
      <Page look={LOOKS.agent} title={HINT} way={WAY}>
        <p>You only read here. Somebody who may write in this space can bring in an agent.</p>
      </Page>
    );
  }
  return has ? <Have /> : <Empty />;
}

/** A small form: a name, what it takes care of, and With. Presets are one click. Admin is already here. */
function Empty() {
  const space = useSpace();
  const { go } = useGoing();
  const { tell } = useTelling();
  const [name, setName] = useWords("new-agent", "name");
  const [about, setAbout] = useWords("new-agent", "about");
  const [withId, setWith] = useState<WithId>("built-in");
  const [isSending, setSending] = useState(false);
  const [why, setWhy] = useState("");
  const text = useRef<HTMLTextAreaElement>(null);
  const { value: agents } = useAnswer<Agents>(AGENTS);
  const { value: offered } = useAnswer<Offered>(OFFERED);
  const taken = new Set((agents?.agents ?? []).map((one) => one.agent));
  const offers = new Set((offered?.offers ?? []).map((one) => one.name));
  const presets = PRESETS.filter((preset) => offers.has(preset.id) && !taken.has(`agents/${preset.id}`));
  const chosen = WITH_CHOICES.find((one) => one.id === withId)!;
  const draft: Draft = { name: name.trim(), about: about.trim(), with: withId };
  const canAdd = draft.name !== "" && draft.about !== "" && !isSending;
  useEffect(() => document.querySelector<HTMLElement>("#title")?.focus(), []);
  // A title in one line grows with its words, and so does this in browsers that cannot do it themselves.
  useEffect(() => {
    const own = text.current;
    if (!own || CSS.supports("field-sizing", "content")) return;
    own.style.height = "auto";
    own.style.height = `${own.scrollHeight}px`;
  }, [about]);

  const once = async (what: () => Promise<void>) => {
    if (isSending) return;
    setSending(true);
    setWhy("");
    try {
      await what();
    } catch (error) {
      setWhy(whyOf(error));
      setSending(false);
    }
  };
  // A preset is one click: it comes with its handbook and its With as Built-in, and lands on its page.
  const addPreset = (id: string) =>
    once(async () => {
      await space.act("/v1/do/offer.take", { offer: id }, [AT_WORK, AGENTS, OFFERED, PLUGINS, TODAY]);
      go(`/agents/${id}`, "instead");
    });
  const add = () =>
    once(async () => {
      const key = keyOf(draft);
      await bring(space, { key, files: filesOf(draft) }, "Choose another name.");
      const program = programOfWith(withId);
      try {
        if (program) await space.act("/v1/do/collection.change", { in: key, what: { page: { program } } }, [AGENTS]);
      } catch (error) {
        tell(whyOf(error));
      }
      setName("");
      setAbout("");
      go(`/${key}`, "instead");
    });

  return (
    <Page look={LOOKS.agent} title={HINT} way={WAY}>
      <div className="new-agent">
        <p className="soft">An agent takes care of part of this space. It joins your team, and starts with one click when you say yes.</p>
        <p className="soft">admin is already in every space — it is not added a second time.</p>
        <section aria-label="Start from a preset">
          <h2>Start from a preset — one click adds it</h2>
          <ul className="presets">
            {presets.map((preset) => (
              <li key={preset.id}>
                <div>
                  <b>{preset.name}</b> <small className="soft">Adds as Built-in</small>
                  <span className="soft">{preset.about}</span>
                </div>
                <Button kind="main" disabled={isSending} onClick={() => void addPreset(preset.id)}>
                  {`Add ${preset.id}`}
                </Button>
              </li>
            ))}
            {!presets.length && <li className="soft">All three presets are here already.</li>}
          </ul>
        </section>
        <section aria-label="Or add your own">
          <h2>or add your own</h2>
          <Box name="Name of the agent" autoComplete="off" maxLength={60} value={name} onChange={(event) => setName(event.target.value)} />
          <textarea ref={text} className="takes-care" rows={2} aria-label="What should it take care of?" placeholder="What should it take care of?" readOnly={isSending} value={about} onChange={(event) => setAbout(event.target.value)} />
          <Properties
            all={[
              {
                id: "with",
                name: "With",
                sign: "chip",
                value: (
                  <Menu
                    trigger={
                      <Button kind="quiet" aria-label={`With: ${chosen.name}`}>
                        <Sign name={WITH[withId].sign} />
                        {chosen.name}
                        <Sign name="down" />
                      </Button>
                    }
                    groups={[{ items: WITH_CHOICES.map(({ id, name, says }) => ({ id, name, says, isChosen: id === withId })) }]}
                    onChoose={(id) => setWith(id as WithId)}
                  />
                ),
              },
            ]}
          />
          <p className="soft small">Model: DeepSeek · deepseek-flash</p>
          {why && <p role="alert">{why}</p>}
          <div className="acts">
            <Button kind="main" disabled={!canAdd} onClick={() => void add()}>
              Add agent
            </Button>
            <To to="/people">Cancel</To>
          </div>
        </section>
        <p>
          <To to={OWN_AGENT}>One that I already have</To>
        </p>
      </div>
    </Page>
  );
}

/** One that works somewhere already. It gets a line to paste, and shows a code that a person types here. */
function Have() {
  const { me } = useSpace();
  const [stage, setStage] = useState<Stage>("typing");
  return (
    <Page look={{ sign: "window", tone: "grey" }} title="One that you already have" way={[...WAY, { name: HINT, to: "/people?new" }]}>
      <div className="new-agent">
        {stage !== "asked" && stage !== "in" && (
          <>
            <p>
              <b>Paste this into the window where it works</b>
            </p>
            <Paste text={agentLine(location.origin, me.workspace)} name="The line for your agent" to="your agent" />
          </>
        )}
        <LetIn onStage={setStage} />
      </div>
    </Page>
  );
}
