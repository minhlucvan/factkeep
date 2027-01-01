import { Fragment, useRef, useState, type ReactNode } from "react";

import type { AgentLogin, AtWork, ComputerLogin, Keys, Logins as Answer, MadeKey, Role } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Menu } from "../../design/menu.tsx";
import { Secret } from "../../design/secret.tsx";
import { signInLinkTitle } from "../../design/sign-in-link.ts";
import { SignInLink } from "../../design/sign-in-link.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { pageOf } from "../people/index.tsx";
import { AT_WORK, KEYS, LOGINS, MEMBERS } from "../questions.ts";
import { toPage } from "../heights.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { ago, dayWords, isAgent, many, MAY, nameOf, whyOf, wholeTime } from "../words.ts";
import { cameFrom, holdersOf, madeKeyWords, rolesFor, standsOf, type AgentAtWork, type Holder, type Key } from "./logins.ts";
import "./logins.css";

/** What is logged in through whoever looks, and every agent. For who looks after the space, all keys too. */
export function Logins() {
  const { me } = useSpace();
  return (
    <Page look={LOOKS.logins} title="Logins and keys">
      <Yours />
      <All isManager={me.role === "manage"} />
    </Page>
  );
}

const Time = ({ at }: { at: string }) => (
  <time dateTime={at} title={wholeTime(Date.parse(at))}>
    {ago(Date.parse(at), Date.now())}
  </time>
);
const Ends = ({ at }: { at: string | null }) => at && <>, ends on <time dateTime={at} title={wholeTime(Date.parse(at))}>{dayWords(at)}</time></>;

const NO_NAME = "A computer without a name";
/** What someone is about to end. */
type Ending = { id: string; is: "computer" | "agent" | "key" };

export function Yours() {
  const { value, why, isFresh } = useAnswer<Answer>(LOGINS);
  const [ending, setEnding] = useState<Ending>();
  const back = useRef<HTMLElement>(null);
  const space = useSpace();
  const ask = (one: Ending, from: HTMLElement) => {
    back.current = from;
    // An agent can have logged in meanwhile, and no news tells that. Whoever ends a computer reads all that ends with it.
    space.answers.again(LOGINS);
    setEnding(one);
  };
  const all: (AgentLogin & Partial<ComputerLogin>)[] = [...(value?.logins ?? []).flatMap((one) => [one, ...one.agents]), ...(value?.agents ?? [])];
  const wanted = all.find(({ id }) => id === ending?.id);
  return (
    <section className="rest-part" aria-label="Your computers and agents">
      <h2>Your computers and agents</h2>
      {!value ? (
        <Waiting why={why} />
      ) : all.length ? (
        <ul className="logins">
          {value.logins.map((one) => (
            <Computer key={one.id} one={one} ask={ask} />
          ))}
          {value.agents.length > 0 && (
            <li>
              <p>
                <b>With your own key, not through a computer</b>
              </p>
              <Agents all={value.agents} ask={ask} />
            </li>
          )}
        </ul>
      ) : (
        <p className="soft">No computer or agent is logged in through you.</p>
      )}
      {ending && (
        <End
          ending={ending}
          name={wanted ? calledLogin(wanted) : "This login"}
          says={wanted ? "It is refused from now on, until someone logs in there again." : "This login has ended already."}
          below={wanted?.agents ?? []}
          isReady={isFresh && wanted !== undefined}
          back={back}
          onClose={() => setEnding(undefined)}
        />
      )}
    </section>
  );
}

const calledLogin = ({ agents, computer, name }: AgentLogin & Partial<ComputerLogin>): string => (agents ? (computer ?? NO_NAME) : nameOf(name));

type Ask = (one: Ending, from: HTMLElement) => void;

function Computer({ one, ask }: { one: ComputerLogin; ask: Ask }) {
  const { id, computer, made_at, ends_at, agents } = one;
  return (
    <li>
      <p>
        <b>{computer === null ? NO_NAME : <bdi>{computer}</bdi>}</b>{" "}
        <span className="soft">
          logged in <Time at={made_at} />
          <Ends at={ends_at} />
        </span>
        <Button kind="quiet" aria-label={`End the login of ${calledLogin(one)}`} onClick={(event) => ask({ id, is: "computer" }, event.currentTarget)}>
          End it
        </Button>
      </p>
      {agents.length ? <Agents all={agents} ask={ask} /> : <p className="soft small">No agent is logged in on it.</p>}
    </li>
  );
}

function Agents({ all, ask }: { all: readonly AgentLogin[]; ask: Ask }) {
  return (
    <ul>
      {all.map(({ id, name, made_at }) => (
        <li key={id}>
          <p>
            <bdi>{nameOf(name)}</bdi>{" "}
            <span className="soft">
              logged in <Time at={made_at} />
            </span>
            <Button kind="quiet" aria-label={`End the login of ${nameOf(name)}`} onClick={(event) => ask({ id, is: "agent" }, event.currentTarget)}>
              End it
            </Button>
          </p>
        </li>
      ))}
    </ul>
  );
}

type EndOwn = {
  ending: Ending;
  name: string;
  says: string;
  below: readonly { id: string; name: string }[];
  /** What stands here is what the server says now. */
  isReady: boolean;
  back: React.RefObject<HTMLElement | null>;
  onClose: () => void;
};

/** Asks once more, and names all that ends too. */
function End({ ending: { id, is }, name, says, below, isReady, back, onClose }: EndOwn) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [isSending, setSending] = useState(false);
  const end = async () => {
    setSending(true);
    const touches = [LOGINS, KEYS, AT_WORK, MEMBERS];
    try {
      await space.act(is === "key" ? "/v1/do/key.end" : "/v1/do/login.end", { id }, touches);
      say({ says: `${name} has ended.` });
    } catch (error) {
      for (const one of touches) space.answers.again(one);
      tell(whyOf(error));
    }
    onClose();
    // The row goes away, and the keyboard would go with it.
    toPage();
  };
  return (
    <Dialog name={`End ${is === "key" ? "this key" : `the login of ${name}`}?`} says={says} isOpen onOpen={onClose} back={back}>
      {below.length > 0 && (
        <>
          <p>This ends with it:</p>
          <ul className="ends-too">
            {below.map(({ id, name }) => (
              <li key={id}>
                <bdi>{nameOf(name)}</bdi>
              </li>
            ))}
          </ul>
        </>
      )}
      <div className="acts">
        <Button onClick={onClose}>Keep it</Button>
        <Button kind="main" disabled={!isReady || isSending} onClick={() => void end()}>
          End it
        </Button>
      </div>
    </Dialog>
  );
}

const NOBODY: Omit<Holder, "name"> = { good: [], ended: 0, owner: null, before: 0 };

/** Every agent with its versions and its work, for everyone. Whoever looks after the space has the keys there too. */
export function All({ isManager }: { isManager: boolean }) {
  const { value: work, why } = useAnswer<AtWork>(AT_WORK);
  const { value: keys, isFresh } = useAnswer<Keys>(isManager ? KEYS : null);
  const space = useSpace();
  const [ending, setEnding] = useState<Key>();
  const back = useRef<HTMLElement>(null);
  if (!work) return <Waiting why={why} />;
  const now = Date.now();
  const known = new Map(work.agents.map((one) => [one.key, one]));
  const holders = new Map(holdersOf(keys?.keys ?? [], new Map(work.agents.map(({ key, owner }) => [key, owner])), now).map((one) => [one.name, one]));
  const all = [...new Set([...holders.keys(), ...known.keys()])].sort();
  const ask = (one: Key, from: HTMLElement) => {
    back.current = from;
    space.answers.again(KEYS);
    setEnding(one);
  };
  const part = (label: string, names: string[]) =>
    names.length > 0 && (
      <section className="rest-part" aria-label={label}>
        <h2>{label}</h2>
        <ul className="logins">
          {names.map((name) => (
            <OneHolder key={name} one={holders.get(name) ?? { ...NOBODY, name }} agent={known.get(name)} yours={keys?.yours} ask={ask} />
          ))}
        </ul>
      </section>
    );
  return (
    <>
      {isManager && (
        <div className="rest-part">
          <New names={work.agents.map(({ key }) => key)} />
        </div>
      )}
      {part("Agents", all.filter(isAgent))}
      {part("People", all.filter((name) => !isAgent(name)))}
      {ending && keys && (
        <End
          ending={{ id: ending.id, is: "key" }}
          name={`The key ${ending.id}`}
          says={`${nameOf(ending.name)} is refused with the key ${ending.id} from now on. This cannot be undone.`}
          below={cameFrom(ending.id, keys.keys, now).map(({ id, name, kind, computer }) => ({ id, name: kind === "computer" ? (computer ?? NO_NAME) : name }))}
          isReady={isFresh}
          back={back}
          onClose={() => setEnding(undefined)}
        />
      )}
    </>
  );
}

function Way({ to, children }: { to: string; children: ReactNode }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a href={href} onClick={onOpen}>
      {children}
    </a>
  );
}

/** `hasKeys` says that its keys stand below, and each of them tells how it was made. */
export function OneAgent({ agent, hasKeys = false }: { agent: AgentAtWork; hasKeys?: boolean }) {
  const { me } = useSpace();
  const { key, version, owner, by_hand, works, works_total } = agent;
  const { says, compare } = standsOf(agent);
  const cared = owner ? ` ${owner === me.name ? "You look" : `${nameOf(owner)} looks`} after it.` : by_hand && !hasKeys ? " Its key was made by hand." : "";
  return (
    <>
      <p className="soft">
        {says}
        {compare !== null && (
          <>
            {" "}
            <Way to={`/w/${key}?since=${compare}&side=1`}>Compare them</Way>
          </>
        )}
        {cared}
        {!works_total && " It works on nothing now."}
      </p>
      {works_total > 0 && (
        <p className="running">
          <span>
            Works on {many(works_total, "task")}
            {works.map(({ task, title, instance, agent: own }, at) => (
              <Fragment key={task + instance}>
                {at ? ", " : ": "}
                <Way to={`/t/${task.replace(/^sys\/tasks\//, "")}`}>
                  <bdi>{title}</bdi>
                </Way>
                {own && own.version !== version && ` with version ${own.version}`}
              </Fragment>
            ))}
            {works_total > works.length && ` and ${works_total - works.length} more`}
          </span>
        </p>
      )}
    </>
  );
}

type HolderOwn = { one: Holder; agent: AgentAtWork | undefined; yours: string | undefined; ask: (one: Key, from: HTMLElement) => void };

/** One name, and if `yours` is known, the keys that it has. */
function OneHolder({ one: { name, good, ended, owner, before }, agent, yours, ask }: HolderOwn) {
  const { me } = useSpace();
  const from = ({ kind, owner, computer }: Key): ReactNode =>
    kind === "hand" ? "made by hand" : kind === "computer" ? <>the login of <bdi>{computer ?? "a computer without a name"}</bdi>, made</> : <>logged in through {owner ? <bdi>{nameOf(owner)}</bdi> : "someone"}</>;
  return (
    <li aria-label={nameOf(name)}>
      <p>
        <b>
          <Way to={pageOf(name)}>
            <bdi>{nameOf(name)}</bdi>
          </Way>
        </b>
      </p>
      {agent && isAgent(name) && <OneAgent agent={agent} hasKeys={good.length > 0} />}
      {before > 0 && owner && (
        <div className="yellow" role="note">
          <p>
            {many(before, "key")} from before {owner === me.name ? "you" : <bdi>{nameOf(owner)}</bdi>} took this name still {before === 1 ? "works" : "work"}. Until you end {before === 1 ? "it" : "them"}, someone else can work under this name.
          </p>
        </div>
      )}
      {good.length > 0 && (
        <ul>
          {good.map((key) => (
            <li key={key.id}>
              <p>
                <code>{key.id}</code>{" "}
                <span className="soft">
                  {MAY[key.role]}, {from(key)} <Time at={key.made_at} />
                  <Ends at={key.ends_at} />
                </span>
                {key.id === yours ? (
                  <span className="soft">. You are signed in with it.</span>
                ) : (
                  <Button kind="quiet" aria-label={`End the key ${key.id}`} onClick={(event) => ask(key, event.currentTarget)}>
                    End it
                  </Button>
                )}
              </p>
            </li>
          ))}
        </ul>
      )}
      {yours !== undefined && !good.length && <p className="soft small">No key works.</p>}
      {ended > 0 && <p className="soft small">{many(ended, "key")} ended.</p>}
    </li>
  );
}

const DAYS = [
  ["", "Never ends"],
  ["7", "Ends in 7 days"],
  ["30", "Ends in 30 days"],
  ["365", "Ends in a year"],
] as const;

/** A key made by hand, for whoever cannot log in. */
function New({ names }: { names: readonly string[] }) {
  const space = useSpace();
  const [isOpen, setOpen] = useState(false);
  const [name, setName] = useState("");
  const [role, setRole] = useState<Role>("work");
  const [days, setDays] = useState("");
  const [made, setMade] = useState<MadeKey>();
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const roles = rolesFor(name);
  // What was chosen for a person may be more than an agent can have.
  const given = roles.includes(role) ? role : "work";
  const madeWords = made && madeKeyWords(made.key.name, location.origin);
  const close = () => {
    setOpen(false);
    setMade(undefined);
    setName("");
    setRole("work");
    setDays("");
    setWhy("");
  };
  const make = async () => {
    if (!name.trim()) return setWhy("Say who it is for, such as people/ana.");
    setSending(true);
    setWhy("");
    try {
      setMade(await space.act<MadeKey>("/v1/do/key.add", { name: name.trim(), role: given, ...(days && { days: Number(days) }) }, [KEYS, AT_WORK, MEMBERS]));
    } catch (error) {
      setWhy(whyOf(error));
    }
    setSending(false);
  };
  return (
    <Dialog
      trigger={<Button>Make a key</Button>}
      name={madeWords ? madeWords.title : "Make a key"}
      says={madeWords ? madeWords.says : "For an agent or a computer. A person gets a sign-in link to send privately."}
      isOpen={isOpen}
      onOpen={(next) => (next ? setOpen(true) : close())}
      isHeld={made !== undefined}
    >
      {made ? (
        <MadeKeyShown name={made.key.name} secret={made.secret} from={location.origin} onDone={close} />
      ) : (
        <form
          onSubmit={(event) => {
            event.preventDefault();
            void make();
          }}
        >
          <Box name="Who it is for" placeholder="agents/writer" list="key-names" autoComplete="off" autoCapitalize="none" spellCheck={false} value={name} onChange={(event) => setName(event.target.value)} says={why || undefined} isWrong={why !== ""} />
          <datalist id="key-names">
            {names.map((one) => (
              <option key={one} value={one} />
            ))}
          </datalist>
          <p className="key-choices">
            <Menu trigger={<Button aria-label={`${MAY[given]}. Choose what it may do`}>{MAY[given]}</Button>} groups={[{ items: roles.map((one) => ({ id: one, name: MAY[one], isChosen: one === given })) }]} onChoose={(id) => setRole(id as Role)} />
            <Menu
              trigger={<Button aria-label={`${DAYS.find(([id]) => id === days)?.[1]}. Choose how long it is good`}>{DAYS.find(([id]) => id === days)?.[1]}</Button>}
              groups={[{ items: DAYS.map(([id, name]) => ({ id, name, isChosen: id === days })) }]}
              onChoose={setDays}
            />
          </p>
          <Button kind="main" isSubmit disabled={isSending}>
            Make the key
          </Button>
        </form>
      )}
    </Dialog>
  );
}

/** The key that was just made. */
export function MadeKeyShown({ name, secret, from, onDone }: { name: string; secret: string; from: string; onDone: () => void }) {
  return isAgent(name) ? (
    <Secret name="The new key" words={secret} onDone={onDone} />
  ) : (
    <SignInLink name={signInLinkTitle(nameOf(name))} from={from} words={secret} onDone={onDone} />
  );
}
