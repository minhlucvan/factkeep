import { useState } from "react";

import type { VaultEntry, VaultView } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Label } from "../../design/label.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { VAULT, MODELS, PROFILES } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { AddServiceDialog } from "./add-service.tsx";
import { entrySub, entryUsers, keptWords, kindWords, statusWords, vaultIntro, vaultNote, vaultScope } from "./lines.ts";
import { entryLook } from "./looks.ts";

type Only = "secret" | "value";

const recipesIn = (vault: VaultView, entry: VaultEntry) => [...vault.recipes.providers, ...vault.recipes.services].find(({ key }) => key === entry.recipe);

/** What a manager may do with one entry, and what everybody sees about it. */
export function EntryDetail({ entry, vault, value, onValue, onSave, onAskRemove, onRemove, onCancelRemove, isAskingRemove, isSending, why }: {
  entry: VaultEntry;
  vault: VaultView;
  value: string;
  onValue: (value: string) => void;
  onSave: () => void;
  onAskRemove: () => void;
  onRemove: () => void;
  onCancelRemove: () => void;
  isAskingRemove: boolean;
  isSending: boolean;
  why: string;
}) {
  const recipe = recipesIn(vault, entry);
  const manager = vault.may_manage;
  const field = entry.kind === "model" ? "New key" : entry.kind === "service" ? "New token" : entry.kind === "secret" ? "New secret" : "Value";
  const saveWord = entry.kind === "model" ? "Replace key" : entry.kind === "service" ? "Replace token" : entry.kind === "secret" ? "Replace secret" : "Save value";
  return (
    <>
      <p className="soft">{kindWords(entry.kind)}</p>
      <div className="access-kv">
        <Label tone={entry.status === "saved" ? "green" : "grey"}><span className={entry.status === "saved" ? "access-state" : "access-state not-set"}>{statusWords(entry)}</span></Label>
        {entry.env && <span>Added as <code className="access-code">{entry.env}</code></span>}
      </div>
      <dl className="properties access-setup">
        <div><dt>Used by</dt><dd>{entryUsers(entry)}</dd></div>
        {entry.hosts && entry.hosts.length > 0 && <div><dt>Hosts</dt><dd>{entry.hosts.join(", ")}</dd></div>}
        <div><dt>Kept in</dt><dd>{keptWords(vault.where)}</dd></div>
      </dl>
      {recipe?.get_at && (
        <p className="soft">
          Get a key at <a className="access-link" href={recipe.get_at} target="_blank" rel="noopener noreferrer">{recipe.get_at.replace(/^https?:\/\//, "")}</a>.
        </p>
      )}
      {entry.kind === "value" && entry.value !== undefined && manager && (
        <p className="soft small">The value now: <code className="access-code">{entry.value}</code></p>
      )}
      {entry.kind === "value" && !manager && (
        <p className="soft small">Only managers can see this value.</p>
      )}
      {manager ? (
        <form onSubmit={(event) => { event.preventDefault(); if (value) onSave(); }}>
          <Box name={field} type={entry.kind === "value" ? "text" : "password"} autoComplete="off" spellCheck={false} maxLength={4096} value={value} onChange={(event) => onValue(event.target.value)} />
          {why && <p role="alert">{why}</p>}
          {isAskingRemove ? (
            <div className="yellow" role="note">
              <p>Remove {entry.name}? Its secret is gone with it, and cannot be brought back.</p>
              <div className="acts">
                <Button kind="main" disabled={isSending} onClick={onRemove}>Remove it</Button>
                <Button onClick={onCancelRemove}>Keep it</Button>
              </div>
            </div>
          ) : (
            <div className="access-actions">
              <Button kind="main" isSubmit disabled={isSending || !value}>{saveWord}</Button>
              {entry.profiles.length === 0 ? (
                <Button kind="line" disabled={isSending} onClick={onAskRemove}>Remove</Button>
              ) : (
                <span className="soft small">Remove it from {entry.profiles.join(", ")} first.</span>
              )}
            </div>
          )}
        </form>
      ) : (
        <p className="soft small">Only managers can change the vault.</p>
      )}
    </>
  );
}

/** The dialog for one entry: replace its secret, edit a plain value, or remove it when no profile uses it. */
export function VaultEntryDialog({ entry, vault, onClose }: { entry: VaultEntry; vault: VaultView; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const [value, setValue] = useState(entry.kind === "value" && entry.value !== undefined ? entry.value : "");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const [isAskingRemove, setAsking] = useState(false);
  const save = async () => {
    if (isSending || !value) return;
    setSending(true);
    setWhy("");
    try {
      if (entry.recipe !== undefined) {
        await space.act("/v1/do/vault.add", { kind: entry.kind, recipe: entry.recipe, value }, [VAULT, MODELS, PROFILES]);
      } else {
        await space.act("/v1/do/vault.replace", { key: entry.key, value }, [VAULT, MODELS, PROFILES]);
      }
      setValue("");
      say({ says: entry.kind === "value" ? `${entry.name} is saved.` : `${entry.name} is replaced. It takes effect at the next start of its profiles.` });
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
      await space.act("/v1/do/vault.remove", { key: entry.key }, [VAULT, MODELS, PROFILES]);
      say({ says: `${entry.name} is removed.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
      setAsking(false);
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog name={entry.name} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      <EntryDetail entry={entry} vault={vault} value={value} onValue={setValue} onSave={() => void save()} onAskRemove={() => setAsking(true)} onRemove={() => void remove()} onCancelRemove={() => setAsking(false)} isAskingRemove={isAskingRemove} isSending={isSending} why={why} />
    </Dialog>
  );
}

/** Settings → Vault: the known services, the providers and the general secrets and values. */
export function Vault() {
  const { value, why } = useAnswer<VaultView>(VAULT);
  const [adding, setAdding] = useState<"service" | Only | undefined>();
  const [open, setOpen] = useState<string>();
  if (!value) return <Waiting why={why} />;
  const manager = value.may_manage;
  const entry = value.entries.find(({ key }) => key === open);
  const services = value.entries.filter(({ kind }) => kind === "model" || kind === "service");
  const others = value.entries.filter(({ kind }) => kind === "secret" || kind === "value");
  const row = (one: VaultEntry) => (
    <button key={one.key} type="button" className="access-row" onClick={() => setOpen(one.key)}>
      <Tile look={entryLook(one)} />
      <span className="access-row-main">
        <span className="access-row-name">
          <bdi>{one.name}</bdi>
          <Label tone={one.status === "saved" ? "green" : "grey"}><span className={one.status === "saved" ? "access-state" : "access-state not-set"}>{statusWords(one)}</span></Label>
        </span>
        <span className="access-row-sub">{entrySub(manager ? one : { ...one, value: undefined })}</span>
      </span>
      <span className="access-row-end"><Sign name="open" /></span>
    </button>
  );
  return (
    <>
      <div className="access-head">
        <h2>Vault</h2>
        <span className="access-scope"><Sign name="key" /> {vaultScope(value.where)}</span>
      </div>
      <p className="soft access-intro">{vaultIntro(value.where)}</p>
      <div className="access-sec">
        <h3>Services</h3>
        {manager && <Button kind="quiet" onClick={() => setAdding("service")}>+ Add a service</Button>}
      </div>
      <div className="access-list">
        {services.map(row)}
        {services.length === 0 && <p className="soft small">No service or provider is saved yet.</p>}
      </div>
      <div className="access-sec">
        <h3>Other secrets &amp; values</h3>
        {manager && (
          <span className="access-buttons">
            <Button kind="quiet" onClick={() => setAdding("secret")}>+ Add a secret</Button>
            <Button kind="quiet" onClick={() => setAdding("value")}>+ Add a value</Button>
          </span>
        )}
      </div>
      <div className="access-list">
        {others.map(row)}
        {others.length === 0 && <p className="soft small">No secret or value is saved yet.</p>}
      </div>
      <p className="access-note"><Sign name="shield" /><span>{vaultNote(value.where, manager)}</span></p>
      {adding && <AddServiceDialog only={adding === "service" ? undefined : adding} onClose={() => setAdding(undefined)} />}
      {entry && <VaultEntryDialog entry={entry} vault={value} onClose={() => setOpen(undefined)} />}
    </>
  );
}

