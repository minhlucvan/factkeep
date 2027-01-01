import { useState } from "react";

import type { ProviderView, Recipe, VaultView } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Choice } from "../../design/controls.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Label } from "../../design/label.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { VAULT, MODELS, PROFILES } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { customAddBody, entryOfRecipe, generalAddBody, generalKinds, hostsOf, recipeAddBody, savedWords } from "./lines.ts";
import { recipeLook } from "./looks.ts";

type Only = "model" | "service" | "secret" | "value";

const pretty = (address: string): string => address.replace(/^https?:\/\//, "");

/** One of the known recipes, with the field that its key goes in. */
export function ServiceForm({ view, only, initial, provider, onDone, onClose }: { view: VaultView; only?: Only; initial?: string; provider?: Pick<ProviderView, "name" | "protocol" | "base_url">; onDone: () => void; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const providers = only === "service" || only === "secret" || only === "value" ? [] : view.recipes.providers;
  const services = only === "model" ? [] : view.recipes.services;
  const all = [...providers, ...services];
  const isGeneralOnly = only === "secret" || only === "value";
  const first = (): string => {
    if (isGeneralOnly) return "other";
    if (initial && all.some(({ key }) => key === initial)) return initial;
    if (only === "model") return providers[0]?.key ?? "other";
    return services[0]?.key ?? providers[0]?.key ?? "other";
  };
  const [selected, setSelected] = useState(first);
  const [generalKind, setGeneralKind] = useState<"secret" | "value">(only === "value" ? "value" : "secret");
  const [name, setName] = useState("");
  const [value, setValue] = useState("");
  const [hostsWords, setHostsWords] = useState("");
  const [customName, setCustomName] = useState(provider?.name ?? "");
  const [customProtocol, setCustomProtocol] = useState<"anthropic" | "openai">(provider?.protocol === "openai" ? "openai" : "anthropic");
  const [customBase, setCustomBase] = useState(provider?.base_url ?? "");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const recipe: Recipe | undefined = all.find(({ key }) => key === selected);
  const isCustom = recipe?.key === "custom";
  const saved = recipe ? entryOfRecipe(view, recipe.key) : undefined;
  const isSaved = saved?.status === "saved";
  const choose = (key: string) => {
    setSelected(key);
    setValue("");
    setWhy("");
  };
  const send = async () => {
    if (isSending || !value || (isCustom && (!customName.trim() || !customBase.trim()))) return;
    setSending(true);
    setWhy("");
    try {
      if (recipe) {
        await space.act("/v1/do/vault.add", isCustom ? customAddBody(customName, customProtocol, customBase, value) : recipeAddBody(recipe, value), [VAULT, MODELS, PROFILES]);
        say({ says: `${recipe.name} is saved.` });
      } else {
        const body = generalAddBody(generalKind, name, value, hostsOf(hostsWords));
        await space.act("/v1/do/vault.add", body, [VAULT, MODELS, PROFILES]);
        say({ says: `${name.trim()} is saved.` });
      }
      setValue("");
      setCustomName("");
      setCustomBase("");
      setName("");
      setHostsWords("");
      onDone();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const field = recipe?.kind === "model" ? "Key" : "Token";
  const saveWord = recipe ? `${isSaved ? "Replace" : "Save"} ${recipe.kind === "model" ? "key" : "token"}` : `Save ${generalKind}`;
  const ready = isSending || !value || (recipe ? isCustom && (!customName.trim() || !customBase.trim()) : !name.trim());
  const form = recipe ? (
    <div className="access-form">
      <div className="access-form-head">
        <Tile look={recipeLook(recipe)} />
        <div>
          <b>{isCustom ? customName.trim() || "Another provider" : recipe.name}</b>
          <small>{recipe.about}</small>
        </div>
      </div>
      {isCustom && (
        <>
          <Box name="Name" placeholder="My provider" autoComplete="off" maxLength={60} value={customName} onChange={(event) => setCustomName(event.target.value)} />
          <div className="access-field">
            <span>Protocol</span>
            <Choice name="Protocol" all={[{ id: "anthropic", name: "Anthropic Messages" }, { id: "openai", name: "OpenAI" }] as const} at={customProtocol} onChoose={setCustomProtocol} />
          </div>
          <Box name="Base URL" placeholder="https://api.example.com/v1" autoComplete="off" spellCheck={false} maxLength={300} value={customBase} onChange={(event) => setCustomBase(event.target.value)} />
        </>
      )}
      <Box name={field} type="password" autoComplete="off" spellCheck={false} maxLength={4096} value={value} onChange={(event) => setValue(event.target.value)} />
      {recipe.get_at && (
        <p className="soft">
          Make one at <a className="access-link" href={recipe.get_at} target="_blank" rel="noopener noreferrer">{pretty(recipe.get_at)}</a>.
        </p>
      )}
      <div className="access-kv">
        <Label tone="green">{savedWords(view.where)}</Label>
        {recipe.env && <span>Added as <code className="access-code">{recipe.env}</code></span>}
      </div>
      <p className="soft">
        {recipe.kind === "model"
          ? "The router adds this key to model calls; no agent ever sees it."
          : recipe.env
            ? `A profile that grants it gets it as ${recipe.env} in the environment, or only to its tools.`
            : "A profile that grants it gets it in the environment, or only to its tools."}
      </p>
      {why && <p role="alert">{why}</p>}
      <div className="access-actions">
        <Button kind="main" isSubmit disabled={ready}>{saveWord}</Button>
        <Button kind="line" onClick={onClose}>Cancel</Button>
      </div>
    </div>
  ) : (
    <div className="access-form">
      <div className="access-form-head">
        <Tile look={{ sign: generalKind === "secret" ? "lock" : "text", tone: "grey" }} />
        <div>
          <b>{generalKind === "secret" ? "A secret" : "A value"}</b>
          <small>A name and a value for something that Factkeep does not know.</small>
        </div>
      </div>
      {!isGeneralOnly && <Choice name="Kind" all={generalKinds} at={generalKind} onChoose={setGeneralKind} />}
      <Box name="Name" placeholder={generalKind === "secret" ? "SHOP_DB" : "SHOP_BASE_URL"} autoComplete="off" autoCapitalize="characters" spellCheck={false} maxLength={60} value={name} onChange={(event) => setName(event.target.value)} />
      <Box name={generalKind === "secret" ? "Secret" : "Value"} type={generalKind === "secret" ? "password" : "text"} autoComplete="off" spellCheck={false} maxLength={4096} value={value} onChange={(event) => setValue(event.target.value)} />
      <Box name="Hosts (optional)" placeholder="api.example.com, other.example.com" autoComplete="off" spellCheck={false} maxLength={300} value={hostsWords} onChange={(event) => setHostsWords(event.target.value)} />
      <div className="access-kv">
        {name.trim() && <span>Added as <code className="access-code">{name.trim()}</code></span>}
      </div>
      <p className="soft">
        {generalKind === "secret"
          ? "A secret is hidden and never shown again. Its profile decides whether the agent reads it in its environment, or only its tools do."
          : "A value is readable in Settings. A profile gives it to its agent in its environment, or only to its tools."}
      </p>
      {why && <p role="alert">{why}</p>}
      <div className="access-actions">
        <Button kind="main" isSubmit disabled={isSending || !name.trim() || !value}>{saveWord}</Button>
        <Button kind="line" onClick={onClose}>Cancel</Button>
      </div>
    </div>
  );
  const picker = (
    <div className="access-pick-list" role="group" aria-label="Known services">
      {providers.length > 0 && <h4>Models</h4>}
      {providers.map((one) => (
        <button key={one.key} type="button" className="access-pick-item" aria-pressed={selected === one.key} onClick={() => choose(one.key)}>
          <Tile look={recipeLook(one)} />
          {one.name}
          <small>Model provider</small>
        </button>
      ))}
      {services.length > 0 && <h4>Services</h4>}
      {services.map((one) => (
        <button key={one.key} type="button" className="access-pick-item" aria-pressed={selected === one.key} onClick={() => choose(one.key)}>
          <Tile look={recipeLook(one)} />
          {one.name}
          <small>Service</small>
        </button>
      ))}
      {!isGeneralOnly && only !== "model" && (
        <div style={{ marginTop: 8, paddingTop: 8, borderTop: "1px solid var(--line)" }}>
          <button type="button" className="access-pick-other" aria-pressed={selected === "other"} onClick={() => choose("other")}>+ Another service</button>
        </div>
      )}
    </div>
  );
  return (
    <form onSubmit={(event) => { event.preventDefault(); if (value && (recipe || name.trim())) void send(); }}>
      {isGeneralOnly ? form : <div className="access-pick">{picker}{form}</div>}
    </form>
  );
}

/** The dialog that adds or replaces a key, a secret or a value. */
export function AddServiceDialog({ only, initial, provider, onClose }: { only?: Only; initial?: string; provider?: Pick<ProviderView, "name" | "protocol" | "base_url">; onClose: () => void }) {
  const { value: view, why } = useAnswer<VaultView>(VAULT);
  const name = only === "model" ? "Add a provider" : only === "secret" ? "Add a secret" : only === "value" ? "Add a value" : "Add a service";
  const says = only === "model"
    ? "A provider holds the key for model calls. Factkeep adds it through the router; no agent sees it."
    : only === "secret" || only === "value"
      ? "A name and a value for something that Factkeep does not know. It becomes an environment name for its agent."
      : "Factkeep knows these services. Pick one and it fills in where the key goes and how to get it.";
  return (
    <Dialog name={name} says={says} isOpen isWide={only !== "secret" && only !== "value"} onOpen={(isOpen) => !isOpen && onClose()}>
      {view ? <ServiceForm key={`${only ?? "all"} ${initial ?? ""} ${provider?.name ?? ""}`} view={view} only={only} initial={initial} provider={provider} onDone={onClose} onClose={onClose} /> : <Waiting why={why} />}
    </Dialog>
  );
}
