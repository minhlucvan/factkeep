import { useRef, useState, type ReactNode } from "react";

import { choose, chosen } from "../../client/kept.ts";
import type { Reviewed, Standing as Stands } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Choice, Setting, Switch } from "../../design/controls.tsx";
import { Window } from "../../design/window.tsx";
import { SignOut, useSignOut } from "../frame/index.tsx";
import { coloursNow, setColours, type Colours } from "../look.ts";
import { New, pageOf, Right, Standing, useEveryone } from "../people/index.tsx";
import { All, Yours } from "../logins/index.tsx";
import { FOLDER_RULES, reviewOf } from "../questions.ts";
import { useAnswer, useSpace, useTelling, type SettingsPart } from "../using.tsx";
import { isAgent, lastPart, MAY, nameOf } from "../words.ts";
import { loginLine } from "../coming-in.ts";
import { Models, Profiles, Vault } from "../access/index.ts";
import { Plugins } from "./plugins.tsx";
import { Way, type Goes } from "./way.tsx";
import "./settings.css";

export { Invite } from "./invite.tsx";

type Own = {
  at: SettingsPart;
  onChoose: (part: SettingsPart) => void;
  onClose: () => void;
  /** The profile that is open inside Profiles, from an address such as `?show=profile&profile=coder`. */
  profile?: string;
  onProfile: (profile: string | undefined) => void;
};

/** All that can be set, in one window: a part for this person, and one for the space. */
export function Settings({ at, onChoose, onClose, profile, onProfile }: Own) {
  const { me } = useSpace();
  const groups = [
    {
      name: "You",
      items: [
        { id: "look", name: "Look", sign: "sun" },
        { id: "account", name: "Your account", sign: "person" },
        { id: "computers", name: "Your computers", sign: "screen" },
      ],
    },
    {
      name: me.title,
      items: [
        { id: "space", name: "Space", sign: "home" },
        { id: "members", name: "Members", sign: "people" },
        { id: "agents", name: "Agents", sign: "agent" },
        { id: "plugins", name: "Plugins", sign: "plug" },
        { id: "safety", name: "Safety", sign: "lock" },
      ],
    },
    {
      name: "Access",
      items: [
        { id: "vault", name: "Vault", sign: "key" },
        { id: "models", name: "Models", sign: "bolt" },
        { id: "profiles", name: "Profiles", sign: "shield" },
      ],
    },
  ] as const;
  const choosePart = (next: SettingsPart) => {
    onProfile(undefined);
    onChoose(next);
  };
  const parts: Partial<Record<SettingsPart, ReactNode>> = {
    look: <Look />,
    account: <YourAccount />,
    computers: <Computers />,
    space: <ThisSpace onGo={onClose} />,
    members: <Everyone isAgents={false} onGo={onClose} />,
    agents: <Everyone isAgents onGo={onClose} />,
    plugins: <Plugins onGo={onClose} />,
    safety: <Safety onGo={onClose} />,
    vault: <Vault />,
    models: <Models />,
    profiles: <Profiles at={profile} onProfile={onProfile} onPart={choosePart} />,
  };
  const hasOwnHeading = at === "vault" || at === "models" || at === "profiles";
  return (
    <Window name="Settings" groups={groups} at={at} onChoose={choosePart} heading={hasOwnHeading ? null : undefined} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      {parts[at]}
    </Window>
  );
}

const COLOURS = [
  { id: "system", name: "System" },
  { id: "light", name: "Light" },
  { id: "dark", name: "Dark" },
] as const;

function Look() {
  const [now, setNow] = useState<Colours>(coloursNow);
  const [hasLetters, setLetters] = useState(() => chosen("letters") !== "off");
  return (
    <>
      <Setting name="Colours" says="Only for you, in this browser">
        <Choice
          name="Colours"
          all={COLOURS}
          at={now}
          onChoose={(next) => {
            setNow(next);
            setColours(next);
          }}
        />
      </Setting>
      <Setting name="Single letters as keys" says="Such as Y for yes. Arrows, Enter, Esc and ⌘K always work">
        <Switch
          name="Single letters as keys"
          isOn={hasLetters}
          onTurn={(isOn) => {
            setLetters(isOn);
            choose("letters", isOn ? undefined : "off");
          }}
        />
      </Setting>
    </>
  );
}

function YourAccount() {
  const { me } = useSpace();
  const button = useRef<HTMLButtonElement>(null);
  const [isAsking, setAsking] = useState(false);
  const signOut = useSignOut(() => setAsking(true));
  return (
    <>
      <Setting name="Name" says="How others see you">
        <span>{nameOf(me.name)}</span>
      </Setting>
      <Setting name="What you may do" says="Who looks after the space can change it">
        <span>{MAY[me.role]}</span>
      </Setting>
      <Setting name="Signed in" says="In this browser">
        <button ref={button} type="button" className="button line" onClick={signOut.first}>
          Sign out
        </button>
      </Setting>
      <SignOut back={button} isOpen={isAsking} onClose={() => setAsking(false)} onOut={signOut.now} />
    </>
  );
}

function Computers() {
  const { me } = useSpace();
  const { say, tell } = useTelling();
  const line = loginLine(location.origin, me.workspace);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(line);
      say({ says: "The line is copied. Paste it into a terminal on that computer." });
    } catch {
      tell(`The browser did not allow it. The line is ${line}`);
    }
  };
  return (
    <>
      <div className="settings-own">
        <Yours />
      </div>
      <Setting name="Add a computer" says="Copy one line, paste it there, and allow it here">
        <Button kind="main" onClick={() => void copy()}>
          Copy the line
        </Button>
      </Setting>
    </>
  );
}

function ThisSpace({ onGo }: Goes) {
  const { me } = useSpace();
  const { value: rules } = useAnswer<{ keys: string[] }>(FOLDER_RULES);
  return (
    <>
      <Setting name="Name" says="At the head of the side list">
        <span>{me.title}</span>
      </Setting>
      <Setting name="Handbook" says="What everybody reads first, people and agents">
        <Way to="/pages/handbook" onGo={onGo}>
          Open
        </Way>
      </Setting>
      <Setting name="All pages" says="Everything in this space, in one table">
        <Way to="/pages" onGo={onGo}>
          Open
        </Way>
      </Setting>
      <Setting name="Bring in notes" says="A copy of Markdown notes from a folder">
        <Way to="/bring-in" onGo={onGo}>
          Open
        </Way>
      </Setting>
      {rules?.keys.map((key) => <FolderLine key={key} rule={key} onGo={onGo} />)}
      {me.role === "manage" && (
        <Setting name="Create a space" says="A new space, on your own or with an assistant's plan">
          <Way to="/create-space" onGo={onGo}>
            Open
          </Way>
        </Setting>
      )}
    </>
  );
}

const STANDS: Partial<Record<Stands, string>> = { approved: "In step with a folder on a computer", refused: "Somebody said no. Nothing of it comes in" };
/** A folder on a computer of which something comes in, and whether somebody said yes to that. */
function FolderLine({ rule, onGo }: Goes & { rule: string }) {
  const { value } = useAnswer<Pick<Reviewed, "standing">>(reviewOf(rule));
  return (
    <Setting name={<bdi>{`The folder “${lastPart(rule)}”`}</bdi>} says={value ? (STANDS[value.standing] ?? "What comes in waits for a yes") : ""}>
      <Way to={`/w/${rule}`} onGo={onGo}>
        Open
      </Way>
    </Setting>
  );
}

function Everyone({ isAgents, onGo }: Goes & { isAgents: boolean }) {
  const { me } = useSpace();
  const { all, hasAdmin } = useEveryone();
  if (!all) return <p className="soft">Opening…</p>;
  const shown = all.filter(({ name }) => isAgent(name) === isAgents);
  return (
    <>
      {shown.map((one) => (
        <Setting key={one.name} name={<bdi>{nameOf(one.name)}</bdi>} says={isAgents ? one.line?.job : one.name === me.name && "you"}>
          {isAgents ? <Standing one={one} hasAdmin={hasAdmin} /> : me.role === "manage" && one.role ? <Right name={one.name} role={one.role} isMe={one.name === me.name} /> : <span className="soft">{one.role ? MAY[one.role] : ""}</span>}
          {isAgents && (
            <Way to={pageOf(one.name)} onGo={onGo}>
              Open
            </Way>
          )}
        </Setting>
      ))}
      {!shown.length && <p className="soft">{isAgents ? "There is no agent here yet." : "There is nobody here yet."}</p>}
      <div className="settings-new">
        <New />
      </div>
      {isAgents && (
        <Setting name="Tips" says="What agents learned at their work">
          <Way to="/tips" onGo={onGo}>
            Open
          </Way>
        </Setting>
      )}
    </>
  );
}

function Safety({ onGo }: Goes) {
  const { me } = useSpace();
  const [areShown, setShown] = useState(false);
  return (
    <>
      <Setting name="What agents may do alone" says="Each mandate says who may change what, and how far">
        <Way to="/trust?mandates" onGo={onGo}>
          Mandates
        </Way>
      </Setting>
      <Setting name="What happened" says="Each thing that a person or an agent did here">
        <Way to="/activity" onGo={onGo}>
          Activity
        </Way>
      </Setting>
      <Setting name="Logins and keys" says="Everybody who can come in, and with what">
        <Button aria-expanded={areShown} onClick={() => setShown(!areShown)}>
          {areShown ? "Hide them" : "Show them"}
        </Button>
      </Setting>
      {areShown && <All isManager={me.role === "manage"} />}
    </>
  );
}
