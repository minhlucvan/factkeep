import { useState } from "react";

import type { AgentAccessView, GrantView, VaultView } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button, SignButton } from "../../design/button.tsx";
import { Choice } from "../../design/controls.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Label } from "../../design/label.tsx";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { accessOf, AGENTS, MODELS, VAULT } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { accessChange, agentModelWords, grantHowWords, grantWords, grantedHosts, hostsOf, kindWords, modelChoices, ownHosts } from "./lines.ts";
import { entryLook, grantLook } from "./looks.ts";

/** A dialog that adds one grant: an entry of the vault and how the agent gets it. */
function GrantPickerDialog({ access, vault, onClose }: { access: AgentAccessView; vault: VaultView; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const available = vault.entries.filter(({ key, kind }) => kind !== "model" && !access.grants.some((grant) => grant.entry === key));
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
      const grants = [...access.grants.map(({ entry: key, how: give }) => ({ entry: key, how: give })), { entry: entry.key, how }];
      await space.act("/v1/do/agent.access.set", accessChange(access, { grants }), [accessOf(access.agent), AGENTS, MODELS]);
      say({ says: `${entry.name} is given to ${access.name}.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog name={`Give something to ${access.name}`} says="Choose a service, secret or value. Only what you give here reaches this agent." isOpen isWide={available.length > 6} onOpen={(isOpen) => !isOpen && onClose()}>
      {available.length === 0 ? (
        <>
          <p className="soft">There is nothing in the vault to give yet. Add one in Settings → Access → Vault.</p>
          <div className="access-actions">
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
function GrantEditDialog({ access, grant, onClose }: { access: AgentAccessView; grant: GrantView; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const [how, setHow] = useState<GrantView["how"]>(grant.how);
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const change = async (grants: { entry: string; how: GrantView["how"] }[], said: string) => {
    setSending(true);
    setWhy("");
    try {
      await space.act("/v1/do/agent.access.set", accessChange(access, { grants }), [accessOf(access.agent), AGENTS, MODELS]);
      say({ says: said });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const keep = access.grants.filter((one) => one.entry !== grant.entry).map(({ entry, how: give }) => ({ entry, how: give }));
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
        <Button kind="line" disabled={isSending} onClick={() => void change(keep, `${grant.name} is no longer given to ${access.name}.`)}>Remove from agent</Button>
        <Button kind="quiet" onClick={onClose}>Cancel</Button>
      </div>
    </Dialog>
  );
}

/** A dialog that adds one or more hosts to an agent's access. */
function AddHostDialog({ access, onClose }: { access: AgentAccessView; onClose: () => void }) {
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
      const hosts = [...new Set([...ownHosts(access), ...added])];
      await space.act("/v1/do/agent.access.set", accessChange(access, { hosts }), [accessOf(access.agent), AGENTS, MODELS]);
      say({ says: `${added.join(", ")} is added to ${access.name}.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog name={`Add a host to ${access.name}`} says="A lowercase host name, without a scheme, path or port. Its agent may reach only these and its model." isOpen onOpen={(isOpen) => !isOpen && onClose()}>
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

/** An agent’s Settings → Model & access: its model, the services and secrets it may use, and the hosts it may reach. */
export function ModelAccess({ agent }: { agent: string }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { value: access, why } = useAnswer<AgentAccessView>(accessOf(agent));
  const { value: vault } = useAnswer<VaultView>(VAULT);
  const [addingGrant, setAddingGrant] = useState(false);
  const [editingGrant, setEditingGrant] = useState<GrantView>();
  const [addingHost, setAddingHost] = useState(false);
  const [isSending, setSending] = useState(false);
  if (!access) return <Waiting why={why} />;
  const manager = access.may_manage;
  const grantHosts = grantedHosts(access.grants);
  const own = ownHosts(access);
  const changeModel = async (model: string) => {
    if (isSending) return;
    setSending(true);
    try {
      await space.act("/v1/do/agent.access.set", accessChange(access, { model }), [accessOf(agent), AGENTS, MODELS]);
      const chosen = modelChoices(access).find((one) => one.id === model)?.name ?? model;
      say({ says: `${access.name} uses ${chosen} now.` });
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
      await space.act("/v1/do/agent.access.set", accessChange(access, { hosts: own.filter((one) => one !== host) }), [accessOf(agent), AGENTS, MODELS]);
      say({ says: `${host} is removed from ${access.name}.` });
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
    <section className="its-access" aria-label="Model and access">
      <div className="set-title">Model &amp; access</div>
      <p className="set-intro">What {access.name} may use. It never sees a provider key — Factkeep adds it on the way out. Changes apply the next time {access.name} starts.</p>
      <div className="mrow">
        <div className="mk"><Sign name="bolt" /> Model</div>
        <div className="mv">
          {manager ? (
            <Menu
              trigger={<Button kind="quiet" aria-label="Model"><Sign name="bolt" />{agentModelWords(access)}<Sign name="down" /></Button>}
              groups={[{ name: "Models", items: modelChoices(access).map((one) => ({ ...one, sign: "bolt" as const, isChosen: one.id === access.model })) }]}
              onChoose={(id) => void changeModel(id)}
            />
          ) : (
            <span>{agentModelWords(access)}</span>
          )}
          {!access.key_ready && access.model !== "none" && (
            <p className="yellow small" role="note">A provider in this model has no key yet. Add it in Vault first.</p>
          )}
          <p className="mh">Every agent uses the default model unless it picks another. <span className="soft">Change the default in Settings → Access → Models.</span></p>
        </div>
      </div>
      <div className="mrow">
        <div className="mk"><Sign name="key" /> Services &amp; secrets</div>
        <div className="mv">
          <div className="access-list">
            {access.grants.map(grantRow)}
            {access.grants.length === 0 && <p className="soft small">Nothing is given to this agent yet.</p>}
          </div>
          <p className="mh">Environment: the agent can read it. Tools only: the agent never sees it. {manager && <Button kind="quiet" onClick={() => setAddingGrant(true)}>+ Add a service or secret</Button>}</p>
        </div>
      </div>
      <div className="mrow">
        <div className="mk"><Sign name="shield" /> Hosts</div>
        <div className="mv">
          <div className="access-hosts">
            {access.hosts.map((host) => {
              const from = access.grants.filter((grant) => grant.hosts.includes(host)).map(({ name }) => name);
              return (
                <span className="access-chip" key={host} title={from.length ? `From ${from.join(", ")}` : undefined}>
                  {host}
                  {manager && !grantHosts.includes(host) && <SignButton sign="close" name={`Remove host ${host} from ${access.name}`} disabled={isSending} onClick={() => void removeHost(host)} />}
                </span>
              );
            })}
            {access.hosts.length === 0 && <span className="soft">No host yet</span>}
          </div>
          <p className="mh">A host of a model provider can’t be added here. {manager && <Button kind="quiet" onClick={() => setAddingHost(true)}>+ Add a host</Button>}</p>
        </div>
      </div>
      <div className="s-note big">
        <Sign name="lock" />
        <span><b>The provider key stays in the Vault; the router adds it to model calls.</b> A Tools only secret never reaches {access.name}. Changing access applies at {access.name}’s next start.</span>
      </div>
      {vault && addingGrant && <GrantPickerDialog access={access} vault={vault} onClose={() => setAddingGrant(false)} />}
      {editingGrant && <GrantEditDialog access={access} grant={editingGrant} onClose={() => setEditingGrant(undefined)} />}
      {addingHost && <AddHostDialog access={access} onClose={() => setAddingHost(false)} />}
    </section>
  );
}
