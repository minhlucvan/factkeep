import { useState } from "react";

import type { Agents, GrantView, ModelsView, ProfileView, ProfilesView, VaultView } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button, SignButton } from "../../design/button.tsx";
import { Choice } from "../../design/controls.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Label } from "../../design/label.tsx";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { AGENTS, MODELS, PROFILES, VAULT } from "../questions.ts";
import { useAnswer, useSpace, useTelling, type SettingsPart } from "../using.tsx";
import { many, nameOf, whyOf } from "../words.ts";
import { OpenWithProfile } from "./launch.tsx";
import { RouteCard } from "./models.tsx";
import { grantHowWords, grantWords, grantedHosts, hostsOf, kindWords, ownHosts, profileAddBody, profileChange, profileRouteWords, profileUsedBy, profileUsedCount, programForDoor, routeChoice } from "./lines.ts";
import { entryLook, grantLook } from "./looks.ts";

/** The menu that gives an agent a profile. Only a manager sees it; the server says who may. */
export function ProfileMenu({ at, profiles, canChange, onChoose }: { at: string | undefined; profiles: readonly ProfileView[]; canChange: boolean; onChoose: (key: string) => void }) {
  if (!canChange || profiles.length === 0) return null;
  const now = profiles.find(({ key }) => key === at) ?? profiles.find(({ is_default }) => is_default);
  return (
    <Menu
      trigger={<Button kind="quiet" aria-label={`Profile: ${now?.name ?? "Default"}`}><Sign name="shield" />{now?.name ?? "Default"}<Sign name="down" /></Button>}
      groups={[{ name: "Profiles", items: profiles.map((one) => ({ id: one.key, name: one.name, sign: "shield" as const, says: one.route ? one.route.name : "No model route", isChosen: one.key === now?.key })) }]}
      onChoose={onChoose}
    />
  );
}

/** A dialog that makes a profile with a name, a description and, if chosen, a route. */
function NewProfileDialog({ onMade, onClose }: { onMade: (key: string) => void; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const { value: models } = useAnswer<ModelsView>(MODELS);
  const routes = models?.routes ?? [];
  const [name, setName] = useState("");
  const [about, setAbout] = useState("");
  const [route, setRoute] = useState("");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const chosen = routes.find(({ key }) => key === route);
  const send = async () => {
    if (isSending || !name.trim()) return;
    setSending(true);
    setWhy("");
    try {
      const { key } = await space.act<{ key: string }>("/v1/do/profile.add", profileAddBody(name, about, route || null), [PROFILES, MODELS, VAULT]);
      say({ says: `${name.trim()} is added.` });
      onMade(key);
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog name="New profile" says="A profile is one model route, the services it may use, and the hosts it may reach." isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      <form onSubmit={(event) => { event.preventDefault(); void send(); }}>
        <Box name="Name" placeholder="Coder" autoComplete="off" maxLength={60} value={name} onChange={(event) => setName(event.target.value)} />
        <Box name="What it is for" placeholder="Code, files and GitHub." autoComplete="off" maxLength={200} value={about} onChange={(event) => setAbout(event.target.value)} />
        <div className="access-field">
          <span>Model</span>
          <Menu
            trigger={<Button kind="quiet" aria-label="Model"><Sign name="bolt" />{chosen?.name ?? "No model route"}<Sign name="down" /></Button>}
            groups={[{ name: "Routes", items: routeChoice(routes).map((one) => ({ id: one.id, name: one.name, sign: "bolt" as const, isChosen: (route || "") === one.id })) }]}
            onChoose={setRoute}
          />
          {routes.length === 0 && <p className="soft small">Add a route in Models first.</p>}
        </div>
        {why && <p role="alert">{why}</p>}
        <div className="access-actions">
          <Button kind="main" isSubmit disabled={isSending || !name.trim()}>Add profile</Button>
          <Button kind="line" onClick={onClose}>Cancel</Button>
        </div>
      </form>
    </Dialog>
  );
}

/** A dialog that changes the name, description and route of a profile, or removes it when no agent uses it. */
function EditProfileDialog({ profile, onClose }: { profile: ProfileView; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const { value: models } = useAnswer<ModelsView>(MODELS);
  const routes = models?.routes ?? [];
  const [name, setName] = useState(profile.name);
  const [about, setAbout] = useState(profile.about);
  const [route, setRoute] = useState(profile.route?.key ?? "");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const [isAskingRemove, setAsking] = useState(false);
  const chosen = routes.find(({ key }) => key === route);
  const save = async () => {
    if (isSending || !name.trim()) return;
    setSending(true);
    setWhy("");
    try {
      await space.act("/v1/do/profile.change", profileChange(profile, { name: name.trim(), about: about.trim(), route: route || null }), [PROFILES, MODELS, VAULT]);
      say({ says: `${name.trim()} is saved.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const remove = async () => {
    if (isSending) return;
    setSending(true);
    setWhy("");
    try {
      await space.act("/v1/do/profile.remove", { key: profile.key }, [PROFILES, MODELS, VAULT, AGENTS]);
      say({ says: `${profile.name} is removed.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
      setAsking(false);
    } finally {
      setSending(false);
    }
  };
  const usedBy = profileUsedBy(profile.agents);
  return (
    <Dialog name={`Edit ${profile.name}`} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      <form onSubmit={(event) => { event.preventDefault(); void save(); }}>
        <Box name="Name" autoComplete="off" maxLength={60} value={name} onChange={(event) => setName(event.target.value)} />
        <Box name="What it is for" autoComplete="off" maxLength={200} value={about} onChange={(event) => setAbout(event.target.value)} />
        <div className="access-field">
          <span>Model</span>
          <Menu
            trigger={<Button kind="quiet" aria-label="Model"><Sign name="bolt" />{chosen?.name ?? "No model route"}<Sign name="down" /></Button>}
            groups={[{ name: "Routes", items: routeChoice(routes).map((one) => ({ id: one.id, name: one.name, sign: "bolt" as const, isChosen: (route || "") === one.id })) }]}
            onChoose={setRoute}
          />
          {profileRouteWords(profile) !== "No model route" && <p className="soft small">Now: {profileRouteWords(profile)}.</p>}
        </div>
        {why && <p role="alert">{why}</p>}
        {isAskingRemove ? (
          <div className="yellow" role="note">
            <p>Remove {profile.name}? Its grants and hosts are gone with it. No agent uses it.</p>
            <div className="acts">
              <Button kind="main" disabled={isSending} onClick={() => void remove()}>Remove it</Button>
              <Button onClick={() => setAsking(false)}>Keep it</Button>
            </div>
          </div>
        ) : (
          <div className="access-actions">
            <Button kind="main" isSubmit disabled={isSending || !name.trim()}>Save profile</Button>
            <Button kind="line" onClick={onClose}>Cancel</Button>
            {profile.is_default ? (
              <span className="soft small">Default cannot be removed.</span>
            ) : usedBy === "used by no agent" ? (
              <Button kind="line" disabled={isSending} onClick={() => setAsking(true)}>Remove profile</Button>
            ) : (
              <span className="soft small">{profileUsedBy(profile.agents)}; it cannot be removed until they use another profile.</span>
            )}
          </div>
        )}
      </form>
    </Dialog>
  );
}

/** A dialog that adds one grant: an entry of the vault and how the agent gets it. */
function GrantPickerDialog({ profile, vault, onClose, onPart }: { profile: ProfileView; vault: VaultView; onClose: () => void; onPart: (part: SettingsPart) => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const available = vault.entries.filter(({ key, kind }) => kind !== "model" && !profile.grants.some((grant) => grant.entry === key));
  const [selected, setSelected] = useState("");
  const [how, setHow] = useState<GrantView["how"]>("environment");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const entry = available.find(({ key }) => key === selected);
  const send = async () => {
    if (isSending || !entry) return;
    setSending(true);
    setWhy("");
    try {
      const grants = [...profile.grants.map(({ entry: key, how: give }) => ({ entry: key, how: give })), { entry: entry.key, how }];
      await space.act("/v1/do/profile.change", profileChange(profile, { grants }), [PROFILES, MODELS, VAULT]);
      say({ says: `${entry.name} is given to ${profile.name}.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog name={`Give something to ${profile.name}`} says="Choose a service, secret or value. The profile can then give it to its agents." isOpen isWide={available.length > 6} onOpen={(isOpen) => !isOpen && onClose()}>
      {available.length === 0 ? (
        <>
          <p className="soft">There is nothing in the vault to give yet.</p>
          <div className="access-actions">
            <Button kind="main" onClick={() => { onPart("vault"); onClose(); }}>Go to Vault</Button>
            <Button kind="line" onClick={onClose}>Cancel</Button>
          </div>
        </>
      ) : (
        <form onSubmit={(event) => { event.preventDefault(); void send(); }}>
          <div className="access-list" role="group" aria-label="What to give">
            {available.map((one) => (
              <button key={one.key} type="button" className="access-row" aria-pressed={selected === one.key} onClick={() => { setSelected(one.key); setWhy(""); }}>
                <Tile look={entryLook(one)} />
                <span className="access-row-main">
                  <span className="access-row-name"><bdi>{one.name}</bdi>{one.env && <code className="access-code">{one.env}</code>}</span>
                  <span className="access-row-sub">{kindWords(one.kind)}{one.kind === "service" ? " · its hosts come with it" : ""}</span>
                </span>
              </button>
            ))}
          </div>
          <div className="access-field">
            <span>How the agent gets it</span>
            <Choice name="How the agent gets it" all={[{ id: "environment", name: "Environment: the agent can read it" }, { id: "tools", name: "Tools only: the agent never sees it" }] as const} at={how} onChoose={setHow} />
            <p className="soft small">{entry ? grantWords({ kind: entry.kind === "service" ? "service" : entry.kind === "secret" ? "secret" : "value", env: entry.env ?? entry.name, how, hosts: entry.hosts ?? [] }) : "Choose one above."}</p>
          </div>
          {why && <p role="alert">{why}</p>}
          <div className="access-actions">
            <Button kind="main" isSubmit disabled={isSending || !entry}>Give it</Button>
            <Button kind="line" onClick={onClose}>Cancel</Button>
          </div>
        </form>
      )}
    </Dialog>
  );
}

/** A dialog that changes how one grant is given, or takes it away. */
function GrantEditDialog({ profile, grant, onClose }: { profile: ProfileView; grant: GrantView; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const [how, setHow] = useState<GrantView["how"]>(grant.how);
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const change = async (grants: { entry: string; how: GrantView["how"] }[], said: string) => {
    setSending(true);
    setWhy("");
    try {
      await space.act("/v1/do/profile.change", profileChange(profile, { grants }), [PROFILES, MODELS, VAULT]);
      say({ says: said });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const keep = profile.grants.filter((one) => one.entry !== grant.entry).map(({ entry, how: give }) => ({ entry, how: give }));
  return (
    <Dialog name={grant.name} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      <p className="soft">{grant.kind === "service" ? "Service" : grant.kind === "secret" ? "Secret" : "Value"} · <code className="access-code">{grant.env}</code></p>
      <p>{grantWords(grant)}</p>
      <div className="access-field">
        <span>How the agent gets it</span>
        <Choice name="How the agent gets it" all={[{ id: "environment", name: "Environment: the agent can read it" }, { id: "tools", name: "Tools only: the agent never sees it" }] as const} at={how} onChoose={setHow} />
      </div>
      {why && <p role="alert">{why}</p>}
      <div className="access-actions">
        <Button kind="main" disabled={isSending} onClick={() => void change([...keep, { entry: grant.entry, how }], `${grant.name} is saved.`)}>Save</Button>
        <Button kind="line" disabled={isSending} onClick={() => void change(keep, `${grant.name} is no longer given to ${profile.name}.`)}>Remove from profile</Button>
        <Button kind="quiet" onClick={onClose}>Cancel</Button>
      </div>
    </Dialog>
  );
}

/** A dialog that adds one or more hosts to a profile. */
function AddHostDialog({ profile, onClose }: { profile: ProfileView; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const [words, setWords] = useState("");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const save = async () => {
    const added = hostsOf(words);
    if (isSending || added.length === 0) return;
    setSending(true);
    setWhy("");
    try {
      const hosts = [...new Set([...ownHosts(profile), ...added])];
      await space.act("/v1/do/profile.change", profileChange(profile, { hosts }), [PROFILES, MODELS, VAULT]);
      say({ says: `${added.join(", ")} is added to ${profile.name}.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog name={`Add a host to ${profile.name}`} says="A lowercase host name, without a scheme, path or port. Its agent may reach only these and its model." isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      <form onSubmit={(event) => { event.preventDefault(); void save(); }}>
        <Box name="Host" placeholder="api.example.com" autoComplete="off" spellCheck={false} maxLength={400} value={words} onChange={(event) => setWords(event.target.value)} />
        {why && <p role="alert">{why}</p>}
        <div className="access-actions">
          <Button kind="main" isSubmit disabled={isSending || hostsOf(words).length === 0}>Add host</Button>
          <Button kind="line" onClick={onClose}>Cancel</Button>
        </div>
      </form>
    </Dialog>
  );
}

/** One profile: its route, grants, hosts and the agents that use it. */
export function ProfileDetail({ profile, mayManage, onBack, onPart }: { profile: ProfileView; mayManage: boolean; onBack: () => void; onPart: (part: SettingsPart) => void }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { value: agentsAnswer } = useAnswer<Agents>(AGENTS);
  const [editing, setEditing] = useState(false);
  const [addingGrant, setAddingGrant] = useState(false);
  const [editingGrant, setEditingGrant] = useState<GrantView>();
  const [addingHost, setAddingHost] = useState(false);
  const [isSending, setSending] = useState(false);
  const { value: vault } = useAnswer<VaultView>(VAULT);
  const manager = mayManage;
  const agents = agentsAnswer?.agents ?? [];
  const grantHosts = grantedHosts(profile.grants);
  const own = ownHosts(profile);
  const program = profile.route ? programForDoor(profile.route.door) : undefined;
  const assign = async (agent: string) => {
    if (isSending) return;
    setSending(true);
    try {
      await space.act("/v1/do/agent.profile.set", { agent, profile: profile.key }, [AGENTS, PROFILES]);
      say({ says: `${nameOf(agent)} uses ${profile.name} now.` });
    } catch (error) {
      tell(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const removeHost = async (host: string) => {
    if (isSending) return;
    setSending(true);
    try {
      await space.act("/v1/do/profile.change", profileChange(profile, { hosts: own.filter((one) => one !== host) }), [PROFILES, MODELS, VAULT]);
      say({ says: `${host} is removed from ${profile.name}.` });
    } catch (error) {
      tell(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const grantRow = (grant: GrantView) => {
    const look = grantLook(grant);
    const content = (
      <>
        <span className="access-grant-ico"><Sign name={look.sign} /></span>
        <span className="access-grant-main">
          <span className="access-grant-name">
            <bdi>{grant.name}</bdi>
            <Label>{grant.kind === "service" ? "Service" : grant.kind === "secret" ? "Secret" : "Value"}</Label>
            <Label tone={grant.how === "environment" ? "orange" : "grey"}>{grantHowWords(grant.how)}</Label>
          </span>
          <span className="access-grant-sub">{grantWords(grant)}</span>
        </span>
      </>
    );
    return manager ? (
      <button key={grant.entry} type="button" className="access-grant" onClick={() => setEditingGrant(grant)} aria-label={`${grant.name}: how it is given`}>
        {content}
        <span className="access-row-end"><Sign name="open" /></span>
      </button>
    ) : (
      <div key={grant.entry} className="access-grant">{content}</div>
    );
  };
  return (
    <>
      <div className="access-actions">
        <Button kind="quiet" onClick={onBack}><Sign name="back" /> All profiles</Button>
      </div>
      <div className="access-head">
        <h2>{profile.name}</h2>
        {manager && <Button kind="quiet" aria-label={`Edit profile ${profile.name}`} onClick={() => setEditing(true)}>Edit</Button>}
        <span className="access-scope"><Sign name="shield" /> {profile.is_default ? "Default profile" : "Profile"} · {profileUsedCount(profile.agents)}</span>
      </div>
      <p className="soft access-intro">{profile.about || (profile.is_default ? "A model only. For agents that need nothing else." : "")}</p>
      <div className="access-sec">
        <h3>Model</h3>
        <Button kind="quiet" onClick={() => onPart("models")}>Change in Models</Button>
      </div>
      {profile.route ? (
        <>
          <RouteCard route={profile.route} canManage={false} />
          <p className="soft small">Words may go only where this route says. Provider keys are added by the router; no agent holds them.</p>
          {!profile.key_ready && <p className="yellow small" role="note">A provider in this route has no key yet. Add it in Vault first.</p>}
        </>
      ) : (
        <p className="soft">No model route yet.{manager ? " Edit the profile to choose one." : ""}</p>
      )}
      <div className="access-sec">
        <h3>Services &amp; secrets</h3>
        {manager && <Button kind="quiet" onClick={() => setAddingGrant(true)}>+ Add</Button>}
      </div>
      <div className="access-list">
        {profile.grants.map(grantRow)}
        {profile.grants.length === 0 && <p className="soft small">Nothing is given to this profile yet.</p>}
      </div>
      <div className="access-sec">
        <h3>Hosts</h3>
        {manager && <Button kind="quiet" onClick={() => setAddingHost(true)}>+ Add a host</Button>}
      </div>
      <div className="access-hosts">
        {profile.hosts.map((host) => {
          const from = profile.grants.filter((grant) => grant.hosts.includes(host)).map(({ name }) => name);
          return (
            <span className="access-chip" key={host} title={from.length ? `From ${from.join(", ")}` : undefined}>
              {host}
              {manager && !grantHosts.includes(host) && <SignButton sign="close" name={`Remove host ${host} from ${profile.name}`} disabled={isSending} onClick={() => void removeHost(host)} />}
            </span>
          );
        })}
        {profile.hosts.length === 0 && <span className="soft">No host yet</span>}
      </div>
      <p className="soft small">Only these and the model are reachable from its runner agents. A window agent is outside the wall: its hosts are a promise, not a fence.</p>
      <div className="access-sec">
        <h3>Agents using it</h3>
        {manager && (
          <Menu
            trigger={<Button kind="quiet" aria-label="Assign an agent">Assign an agent</Button>}
            groups={[{ name: "Agents", items: agents.map((one) => ({ id: one.agent, name: nameOf(one.agent), sign: "agent" as const, says: one.profile_name ?? "Default", isChosen: profile.agents.includes(one.agent) })) }]}
            foot={agents.length === 0 ? "There is no agent here yet." : undefined}
            onChoose={(id) => void assign(id)}
          />
        )}
      </div>
      <div className="access-agents">
        {profile.agents.map((agent) => (
          <span className="access-chip" key={agent}><Sign name="agent" /> {nameOf(agent)}</span>
        ))}
        {profile.agents.length === 0 && <span className="soft">No agent uses it yet.</span>}
        {profile.route && profile.key_ready && program && <OpenWithProfile profile={profile.key} name={profile.name} program={program} kind={manager ? "main" : "line"} />}
      </div>
      {editing && <EditProfileDialog profile={profile} onClose={() => setEditing(false)} />}
      {vault && addingGrant && <GrantPickerDialog profile={profile} vault={vault} onClose={() => setAddingGrant(false)} onPart={onPart} />}
      {editingGrant && <GrantEditDialog profile={profile} grant={editingGrant} onClose={() => setEditingGrant(undefined)} />}
      {addingHost && <AddHostDialog profile={profile} onClose={() => setAddingHost(false)} />}
    </>
  );
}

/** Settings → Profiles: the cards, and one profile when its card is chosen. */
export function Profiles({ at, onProfile, onPart }: { at?: string; onProfile: (key: string | undefined) => void; onPart: (part: SettingsPart) => void }) {
  const { value, why } = useAnswer<ProfilesView>(PROFILES);
  const [isAdding, setAdding] = useState(false);
  if (!value) return <Waiting why={why} />;
  const manager = value.may_manage;
  const one = at ? value.profiles.find(({ key }) => key === at) : undefined;
  if (at) {
    if (one) return <ProfileDetail profile={one} mayManage={manager} onBack={() => onProfile(undefined)} onPart={onPart} />;
    return (
      <>
        <div className="access-actions"><Button kind="quiet" onClick={() => onProfile(undefined)}><Sign name="back" /> All profiles</Button></div>
        <div className="access-head"><h2>Profiles</h2></div>
        <p role="alert">There is no profile with that name.</p>
      </>
    );
  }
  return (
    <>
      <div className="access-head">
        <h2>Profiles</h2>
        <span className="access-scope"><Sign name="shield" /> What an agent gets</span>
      </div>
      <p className="soft access-intro">A profile is one model route, the services it may use, and the hosts it may reach. Give one to each agent once.</p>
      <div className="access-sec">
        <h3>{many(value.profiles.length, "profile")}</h3>
        {manager && <Button kind="main" onClick={() => setAdding(true)}>New profile</Button>}
      </div>
      <div className="access-cards">
        {value.profiles.map((profile) => (
          <button key={profile.key} type="button" className="access-card" onClick={() => onProfile(profile.key)} aria-label={`Profile ${profile.name}`}>
            <span className="access-card-top">
              <b>{profile.name}</b>
              <Label tone="grey">{profileUsedBy(profile.agents)}</Label>
            </span>
            {profile.about && <span className="access-card-desc">{profile.about}</span>}
            <span className="access-card-row">
              <span className="access-label">Model</span>
              {profile.route ? <Label tone="blue">{profile.route.name}</Label> : <span className="soft">None</span>}
              {profile.route && !profile.key_ready && <Label tone="orange">Key not saved</Label>}
            </span>
            <span className="access-card-row">
              <span className="access-label">Services</span>
              {profile.grants.length > 0 ? profile.grants.map((grant) => <Label key={grant.entry}>{grant.name}</Label>) : <span className="soft">None</span>}
            </span>
          </button>
        ))}
      </div>
      {value.profiles.length === 0 && <p className="soft">There is no profile here yet.</p>}
      <p className="access-footnote">Agents get only their profile’s route and grants. No key is ever shown to an agent.</p>
      <p className="access-note"><Sign name="shield" /><span>Give a profile in an agent’s Settings or when it is created. Changing a profile changes every agent that uses it; it never changes a handbook or widens the limits of a computer.</span></p>
      {isAdding && <NewProfileDialog onMade={(key) => onProfile(key)} onClose={() => setAdding(false)} />}
    </>
  );
}
