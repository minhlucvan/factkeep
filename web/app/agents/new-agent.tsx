import { useEffect, useRef, useState } from "react";

import type { Agents, Face, Offered, ProfilesView } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { Paste } from "../../design/paste.tsx";
import { Properties } from "../../design/properties.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Title } from "../../design/title.tsx";
import { ProfileMenu } from "../access/index.ts";
import { agentLine } from "../coming-in.ts";
import { Page } from "../frame/index.tsx";
import { LetIn, type Stage } from "../let-in.tsx";
import { To } from "../link.tsx";
import { lookOfAgent, LOOKS, PROGRAMS } from "../looks.ts";
import { bring } from "../bring.ts";
import { ADMIN, useEveryone } from "../people/index.tsx";
import { AGENTS, AT_WORK, OFFERED, PROFILES, TODAY } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { nameOf, OWN_AGENT, setupAddress, whyOf } from "../words.ts";
import { sent, useFaceOf } from "./face.tsx";
import { filesOf, keyOf, type ProgramId } from "./new.ts";
import "./new-agent.css";

const HINT = "New agent";
const WAY = [{ name: "Members", to: "/people" }];
const IN_WINDOW = "Works while its window is open";
const CHOICES = [
  { id: "claude-code", says: IN_WINDOW },
  { id: "codex", says: IN_WINDOW },
  { id: "plugins/dsh", says: "Works by itself on your Mac" },
] as const satisfies readonly { id: ProgramId; says: string }[];
const OTHER = "other";

/** Someone new who is no person: an empty page, or the line for one that is there already. */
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

function Empty() {
  const space = useSpace();
  const { go } = useGoing();
  const { say, tell } = useTelling();
  const [name, setName] = useWords("new-agent", "name");
  const [about, setAbout] = useWords("new-agent", "about");
  const [program, setProgram] = useState<ProgramId | undefined>("claude-code");
  const [look, setLook] = useState<Face>({});
  const [isSending, setSending] = useState(false);
  const [why, setWhy] = useState("");
  const text = useRef<HTMLTextAreaElement>(null);
  const { all, hasAdmin } = useEveryone();
  const { value: agents } = useAnswer<Agents>(AGENTS);
  const { value: offered } = useAnswer<Offered>(OFFERED);
  const { value: profiles } = useAnswer<ProfilesView>(PROFILES);
  const [picked, setPicked] = useState<string>();
  const profileList = profiles?.profiles ?? [];
  const defaultProfile = profileList.find((one) => one.is_default);
  const chosen = profileList.find((one) => one.key === picked) ?? defaultProfile;
  const draft = { name, about, program };
  const agent = keyOf(draft);
  const shown = program && PROGRAMS[program];
  const face = useFaceOf(look, lookOfAgent({ agent, look, seat: {}, ...(program && { program }) }), shown, async (now) => {
    setLook(sent(now));
    return true;
  });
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
      setName("");
      setAbout("");
    } catch (error) {
      setWhy(whyOf(error));
      setSending(false);
    }
  };
  const bringIn = () =>
    once(async () => {
      await bring(space, { key: agent, files: filesOf(draft) }, "Choose another name.");
      // It is there from now on, also if one of these does not come through. Both can be chosen on its page.
      try {
        if (program && program !== "plugins/dsh") await space.act("/v1/do/collection.change", { in: agent, what: { page: { program } } }, [AGENTS]);
        if (Object.keys(look).length) await space.act("/v1/do/page.look", { key: agent, was: {}, now: look }, [AGENTS]);
        if (profiles?.may_manage === true && chosen && chosen.key !== defaultProfile?.key) await space.act("/v1/do/agent.profile.set", { agent, profile: chosen.key }, [AGENTS, PROFILES]);
      } catch (error) {
        tell(whyOf(error));
      }
      go(program === "plugins/dsh" ? setupAddress(agent) : `/${agent}`, "instead");
    });
  const askAdmin = () =>
    once(async () => {
      const called = name.trim() ? `\n\nCall it ${agent}.` : "";
      const goal = `Prepare an agent that takes care of this:\n\n${about.trim()}${called}\n\nWrite its handbook. A person reads it and decides whether it comes in.`;
      await space.act("/v1/do/task.assign", { tasks: [{ name: "prepare-an-agent", title: `Prepare an agent: ${about.trim().replace(/\s+/g, " ").slice(0, 100)}`, goal, for: ADMIN }] }, [AT_WORK, TODAY]);
      go("/people", "instead");
      say({ says: hasAdmin ? "admin prepares it. Its handbook then waits for your yes." : "It waits for admin, which does not work now. Start admin on its page." });
    });

  const admin = all?.find((one) => one.name === ADMIN)?.line;
  const decides = space.me.role === "approve" || space.me.role === "manage";
  // Behind its wall admin can hand in texts and no folder, and a handbook is a folder.
  const canPrepare = decides && admin?.approved !== undefined && admin.stands !== "out" && !admin.seat.runs;
  const isEmpty = !about.trim();
  const ready = agents && offered ? offered.offers.filter((offer) => !agents.agents.some((one) => one.agent === `agents/${offer.name}`)) : [];
  return (
    <Page
      {...face}
      title={name.trim() || HINT}
      way={WAY}
      heading={<Title hint={HINT} name="Name of the agent" title={name || HINT} writes={!isSending} onTitle={setName} onEnter={() => text.current?.focus()} />}
    >
      <div className="new-agent">
        <Properties
          all={[
            {
              id: "with",
              name: "With",
              sign: "chip",
              value: (
                <Menu
                  trigger={
                    <Button kind="quiet" aria-label={`With: ${shown?.name ?? "Another program"}`}>
                      <Sign name={shown?.sign ?? "window"} />
                      {shown?.name ?? "Another program"}
                      <Sign name="down" />
                    </Button>
                  }
                  groups={[{ items: [...CHOICES.map(({ id, says }) => ({ id: id as string, says, name: PROGRAMS[id].name, sign: PROGRAMS[id].sign, isChosen: id === program })), { id: OTHER, name: "Another program", says: "Anything that can run a command or use MCP", sign: "window" as const, isChosen: program === undefined }] }]}
                  onChoose={(id) => setProgram(id === OTHER ? undefined : (id as ProgramId))}
                />
              ),
            },
            ...(profiles && profileList.length > 0
              ? [
                  {
                    id: "profile",
                    name: "Profile",
                    sign: "shield" as const,
                    value: profiles.may_manage ? (
                      <ProfileMenu at={chosen?.key} profiles={profileList} canChange onChoose={setPicked} />
                    ) : (
                      <span>{chosen?.name ?? "Default"}</span>
                    ),
                  },
                ]
              : []),
          ]}
        />
        <textarea ref={text} className="takes-care" rows={2} aria-label="What it takes care of" placeholder="What should it take care of?" readOnly={isSending} value={about} onChange={(event) => setAbout(event.target.value)} />
        {isEmpty ? (
          <ul className="or" aria-label="Or begin with one of these">
            {ready.map((offer) => (
              <li key={offer.name}>
                <To to={`/marketplace?${new URLSearchParams({ see: `agents/${offer.name}` })}`}>
                  <Tile look={LOOKS.agent} />
                  {nameOf(`agents/${offer.name}`)}
                </To>
              </li>
            ))}
            <li>
              <To to={OWN_AGENT}>
                <Tile look={{ sign: "window", tone: "grey" }} />
                One that I already have
              </To>
            </li>
          </ul>
        ) : (
          <div className="acts">
            <Button kind="main" disabled={isSending} onClick={() => void bringIn()}>
              Bring it in
            </Button>
            {canPrepare && (
              <Button disabled={isSending} onClick={() => void askAdmin()}>
                Let admin write its handbook
              </Button>
            )}
          </div>
        )}
        {why && <p role="alert">{why}</p>}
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
