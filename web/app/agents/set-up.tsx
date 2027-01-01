import { useEffect, useRef, useState, type ReactNode } from "react";

import type { AgentSetup, StartText } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Paste } from "../../design/paste.tsx";
import { Steps, type Step } from "../../design/steps.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { Handing } from "../handing.tsx";
import { useAskingAgain } from "../harness/index.ts";
import { To } from "../link.tsx";
import { LOOKS } from "../looks.ts";
import { AGENTS, AT_WORK, BEGINNING, BROUGHT, PLUGINS, setupOf, startOf, TODAY } from "../questions.ts";
import { LetIn, type Stage } from "../let-in.tsx";
import { Plain } from "../plain.tsx";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { many, nameOf, setupAddress, whyOf } from "../words.ts";
import { commandOf, costOf, PRICES_OF, stageOf, tokensInWords, type SetupStage } from "./setup.ts";
import "./set-up.css";

/** What its computer tells is no change of a page, so nobody tells it. */
const LOOK_AGAIN = 3_000;
const ADMIN = "agents/admin";

/** The first setup of an agent that works by itself: a Mac, the answers there, and one yes. */
export function SetUp({ agent, part }: { agent: string; part: string }) {
  const { me } = useSpace();
  const { value: setup, why } = useAnswer<AgentSetup>(setupOf(agent));
  useAskingAgain([setupOf(agent)], LOOK_AGAIN);
  const name = nameOf(agent);
  const decides = me.role === "approve" || me.role === "manage";
  const title = part === "window" ? `${name} in your own window` : part === "read" ? `The handbook of ${name}` : `Set up ${name}`;
  return (
    <Page look={LOOKS.agent} title={title} way={[{ name: "Members", to: "/people" }]}>
      <div className="set-up-agent">
        {!setup ? (
          <Waiting why={why} />
        ) : setup.version === null ? (
          <p role="alert">{`There is no agent with the name ${name}.`}</p>
        ) : !decides ? (
          <p>Only who may approve in this space can set up an agent.</p>
        ) : part === "window" ? (
          <InWindow agent={agent} setup={setup} />
        ) : part === "read" ? (
          <Read agent={agent} setup={setup} />
        ) : (
          <InSteps agent={agent} setup={setup} />
        )}
      </div>
    </Page>
  );
}

const Where = ({ hasProfile }: { hasProfile: boolean }) => (
  <b>{hasProfile ? "The pages that it reads are sent to the provider of its profile’s model and worked on there." : "The pages that it reads are sent to DeepSeek and worked on there."}</b>
);
const ToWindow = ({ agent }: { agent: string }) => <To to={setupAddress(agent, "window")}>Let it work in a window of my own</To>;

function InSteps({ agent, setup }: { agent: string; setup: AgentSetup }) {
  const name = nameOf(agent);
  const { go } = useGoing();
  const [letIn, setLetIn] = useState<Stage>("typing");
  const stage = stageOf(setup, letIn === "in");
  const wasReady = useRef(stage !== "works");
  // Whoever said yes in another window goes on here too. Who opens the address later stays, and reads that it works.
  useEffect(() => {
    if (stage === "works" && wasReady.current) go(`/${agent}`);
  }, [stage, agent, go]);
  return (
    <>
      <p>
        {agent === ADMIN ? "admin looks through this space each morning, tells you what needs care, and suggests small repairs." : `${name} does the tasks that you give it.`} Nothing counts before your yes.
      </p>
      {stage === "works" ? (
        <p>
          {name} works by itself already. <To to={`/${agent}`}>Go to its page</To>
        </p>
      ) : (
        <InOrder agent={agent} setup={setup} stage={stage} onLetIn={setLetIn} />
      )}
    </>
  );
}

const ORDER: readonly SetupStage[] = ["mac", "answers", "yes"];

export function InOrder({ agent, setup, stage, onLetIn }: { agent: string; setup: AgentSetup; stage: SetupStage; onLetIn: (stage: Stage) => void }) {
  const { place } = useGoing();
  const name = nameOf(agent);
  const at = ORDER.indexOf(stage);
  const step = (index: number, name: string, says: ReactNode, children: ReactNode = null): Step => ({ id: ORDER[index] ?? "", name, says, state: at > index ? "done" : at === index ? "now" : "later", children: at === index ? children : null });
  const command = commandOf(agent, location.origin + place.before);
  const hasProfile = setup.profile !== undefined;
  return (
    <Steps
      name="Three steps"
      all={[
        step(
          0,
          "Choose the Mac",
          at > 0 ? (setup.computer ? <><bdi>{setup.computer}</bdi> is in.</> : "Your Mac is in.") : "Take one that stays on. Open Terminal there, and paste this. Then type the code that it shows.",
          <Handing>
            <Paste text={command} name="The command for your Mac" to="Terminal" />
            <LetIn onStage={onLetIn} by="terminal" />
            <p className="soft">Is that Mac in already? Then it shows no code, and this page follows by itself. It has to be a Mac: on Linux and Windows, {name} works in a window of your own.</p>
            <ToWindow agent={agent} />
          </Handing>,
        ),
        step(
          1,
          "Answer there",
          at > 1
            ? (hasProfile ? `${name} uses its profile${setup.profile_name ? ` ${setup.profile_name}` : ""}, and all walls hold.` : "The key is there, and all walls hold.")
            : at === 1
              ? (hasProfile ? "Go on in Terminal. It asks a few short questions, and this page follows by itself." : "Go on in Terminal. Four short questions, and this page follows by itself.")
              : (hasProfile ? "Its model key is in the vault. If its profile has none yet, it asks for one on that Mac, so this page never sees it." : "It asks for your key on that Mac, so this page never sees it."),
          <Handing>
            <p className="soft">
              {hasProfile
                ? `No model key yet? Add it in Settings → Vault first. Without one, ${name} does not work by itself.`
                : `No key yet? Then ${name} does not work by itself, and nothing is sent to DeepSeek. When you have one, run the same command there again.`}
            </p>
            <ToWindow agent={agent} />
          </Handing>,
        ),
        step(2, "Say yes", at === 2 ? `With this yes you approve the handbook of ${name}, ${agent === ADMIN ? "its round each morning, " : ""}and the program that runs it.` : `You read what ${name} does and what it may use. It starts only after that.`, <Yes agent={agent} setup={setup} />),
      ]}
    />
  );
}

/** So many files stand in the line. All of them are one press away. */
const NAMED = 5;

/** What a yes covers besides the handbook. Whoever may write could have laid a script beside it. */
function Beside({ agent, setup: { beside, version } }: { agent: string; setup: AgentSetup }) {
  if (!beside.length) return <p className="soft">All else in its folder came with Factkeep or has a yes already.</p>;
  const more = beside.length - NAMED;
  return (
    <p>
      This yes also covers {many(beside.length, "file")} that did not come with Factkeep:{" "}
      {beside.slice(0, NAMED).map((name, at) => (
        <span key={name}>
          {at > 0 && ", "}
          <bdi>{name}</bdi>
        </span>
      ))}
      {more > 0 && ` and ${more} more`}. <To to={`/w/${agent}?v=${version}`}>{beside.length === 1 ? "Read it" : "Read them"}</To>
    </p>
  );
}

function Yes({ agent, setup }: { agent: string; setup: AgentSetup }) {
  const limit = setup.uses?.tokens_per_day ?? 0;
  const hasProfile = setup.profile !== undefined;
  const facts: [string, ReactNode][] = [
    ["Works on", <><bdi>{setup.computer ?? "Your Mac"}</bdi>, as long as it is on</>],
    ...(hasProfile ? [["Profile", <bdi>{setup.profile_name ?? "Default"}</bdi>] as [string, ReactNode]] : []),
    ["Reads", <>All pages of this space. <Where hasProfile={hasProfile} /></>],
    ["Key", hasProfile ? "In Factkeep’s vault; the runner reads it for its profile. The agent never holds it." : "On that Mac only. Factkeep does not have it"],
    ["In a day", `${tokensInWords(limit)} tokens, at most ${costOf(limit)} at the prices of ${PRICES_OF}. A round used about 2 cents in our trial`],
    ...(agent === ADMIN ? [["Comes", "At once, and then each morning at 06:00 UTC"] as [string, ReactNode]] : []),
  ];
  return (
    <>
      <dl>
        {facts.map(([name, value]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
      <Beside agent={agent} setup={setup} />
      <div className="acts">
        <Start agent={agent} setup={setup} />
        <To to={setupAddress(agent, "read")}>Read its handbook</To>
        <ToWindow agent={agent} />
      </div>
    </>
  );
}

/** Sends one word about this version of the agent, and says why if it is refused. */
function useWord(agent: string, version: number | null) {
  const space = useSpace();
  const [isSending, setSending] = useState(false);
  const [why, setWhy] = useState("");
  const send = async (path: string): Promise<boolean> => {
    setSending(true);
    setWhy("");
    try {
      await space.act(path, { agent, saw: version }, [setupOf(agent), AGENTS, AT_WORK, BEGINNING, BROUGHT, PLUGINS, TODAY]);
      return true;
    } catch (error) {
      setWhy(whyOf(error));
      return false;
    } finally {
      setSending(false);
    }
  };
  return { isSending, why, send };
}

function Start({ agent, setup }: { agent: string; setup: AgentSetup }) {
  const { isSending, why, send } = useWord(agent, setup.version);
  const { go } = useGoing();
  const start = async () => {
    if (await send("/v1/do/agent.begin")) go(`/${agent}`);
  };
  return (
    <>
      <Button kind="main" disabled={isSending} onClick={() => void start()}>
        Yes, start {nameOf(agent)}
      </Button>
      {why && <p role="alert">{why}</p>}
    </>
  );
}

function Read({ agent, setup }: { agent: string; setup: AgentSetup }) {
  return (
    <>
      <p className="soft">{stageOf(setup, false) === "works" ? "You said yes to it." : "Waits for your yes."} You can change every word, now and later.</p>
      <Plain text={setup.handbook ?? ""} />
      {stageOf(setup, false) === "yes" && <Beside agent={agent} setup={setup} />}
      <div className="acts">
        {stageOf(setup, false) === "yes" && <Start agent={agent} setup={setup} />}
        <To to={setupAddress(agent)}>Back</To>
      </div>
    </>
  );
}

function InWindow({ agent, setup }: { agent: string; setup: AgentSetup }) {
  const name = nameOf(agent);
  const { value: start, why } = useAnswer<StartText>(startOf(agent));
  const word = useWord(agent, setup.version);
  const [stage, setStage] = useState<Stage>("typing");
  if (setup.runs) {
    return (
      <>
        <p>{name} works by itself on a Mac now. In a window of your own, no runner starts it any more. What it reads then goes to the maker of the program in that window, and not to DeepSeek.</p>
        <Beside agent={agent} setup={setup} />
        <div className="acts">
          <Button kind="main" disabled={word.isSending} onClick={() => void word.send("/v1/do/agent.window")}>
            Let it work in my window
          </Button>
          <To to={`/${agent}`}>Leave it as it is</To>
        </div>
        {word.why && <p role="alert">{word.why}</p>}
      </>
    );
  }
  return (
    <div className="told">
      <p>Open Claude Code in the folder of your project, and paste this. There is no key in it.</p>
      {/* While a computer asks, and after a yes, there is nothing to paste. */}
      {stage !== "asked" && stage !== "in" && (start ? <Paste text={start.text} name={`The text for ${name}`} /> : <Waiting why={why} />)}
      <LetIn onStage={setStage} />
      <p>It works as long as that window is open. What it reads goes to the maker of the program in that window, and not to DeepSeek.</p>
      <p>
        <To to={setupAddress(agent)}>Let it work by itself instead</To>
      </p>
    </div>
  );
}
