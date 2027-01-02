import { useState } from "react";

import type { ModelsView, ProviderView, Recipe, RouteModel, RouteView, VaultView } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Choice } from "../../design/controls.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Label } from "../../design/label.tsx";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { MODELS, VAULT } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { many, whyOf } from "../words.ts";
import { AddServiceDialog } from "./add-service.tsx";
import { addModelTo, asksForYes, defaultModelBody, defaultModelWords, modelWords, modelsOfProvider, providerModels, providersForDoor, routeBody, routeWords, routerWords, statusWords, usageWords } from "./lines.ts";
import { recipeLook } from "./looks.ts";

/** One route: its name, the models in order, where words may go, and a way to edit it. */
export function RouteCard({ route, canManage, onEdit }: { route: RouteView; canManage: boolean; onEdit?: () => void }) {
  return (
    <div className="access-route">
      <div className="access-route-top">
        <b>{route.name}</b>
        {canManage && onEdit && (
          <Button kind="quiet" aria-label={`Edit route ${route.name}`} onClick={onEdit}>Edit</Button>
        )}
        {route.default ? <Label tone="blue">Default model</Label> : <Label tone={route.agents.length ? "blue" : "grey"}>{many(route.agents.length, "agent")}</Label>}
      </div>
      <div className="access-route-chain">
        {route.models.map((model, at) => (
          <span key={`${model.provider} ${model.model} ${at}`}>
            {at > 0 && <span className="access-arrow" aria-hidden="true">→</span>}
            <span className="access-model">
              <Tile look={recipeLook({ key: model.provider, name: model.provider_name })} />
              {modelWords(model)}
            </span>
          </span>
        ))}
      </div>
      <div className="access-route-note">{routeWords(route)}</div>
    </div>
  );
}

/** A dialog that makes or changes one route. A new provider on a used route needs a second yes. */
export function RouteDialog({ route, providers, recipes, onClose }: { route?: RouteView; providers: readonly ProviderView[]; recipes: readonly Recipe[]; onClose: () => void }) {
  const space = useSpace();
  const { say } = useTelling();
  const [name, setName] = useState(route?.name ?? "");
  const [door, setDoor] = useState<RouteView["door"]>(route?.door ?? "anthropic");
  const [draft, setDraft] = useState<RouteModel[]>(route?.models ?? []);
  const [providerKey, setProviderKey] = useState("");
  const [modelName, setModelName] = useState("");
  const [needsYes, setNeedsYes] = useState("");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const [isAskingRemove, setAsking] = useState(false);
  const allowed = providersForDoor(providers, recipes, door);
  const provider = allowed.find((one) => one.key === providerKey) ?? allowed[0];
  const suggested = provider ? modelsOfProvider(provider) : [];
  const model = suggested.length > 0 ? (suggested.includes(modelName) ? modelName : (suggested[0] ?? "")) : modelName.trim();
  const lookOfProvider = (one: ProviderView) => recipeLook({ key: one.recipe || one.key, name: one.name });
  const send = async (allow = false) => {
    if (isSending || !name.trim() || draft.length === 0) return;
    setSending(true);
    setWhy("");
    setNeedsYes("");
    try {
      const body = routeBody(name, door, draft, allow);
      if (route) await space.act("/v1/do/route.change", { key: route.key, ...body }, [MODELS]);
      else await space.act("/v1/do/route.add", body, [MODELS]);
      say({ says: route ? `${name.trim()} is saved.` : `${name.trim()} is added.` });
      onClose();
    } catch (error) {
      if (asksForYes(error)) setNeedsYes(error instanceof Error ? error.message : "This adds a provider to a model that agents use. Allow it?");
      else setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const remove = async () => {
    if (!route || isSending) return;
    setSending(true);
    setWhy("");
    try {
      await space.act("/v1/do/route.remove", { key: route.key }, [MODELS]);
      say({ says: `${route.name} is removed.` });
      onClose();
    } catch (error) {
      setWhy(whyOf(error));
      setAsking(false);
    } finally {
      setSending(false);
    }
  };
  const move = (at: number, by: -1 | 1) => {
    const to = at + by;
    if (to < 0 || to >= draft.length) return;
    const next = [...draft];
    const [one] = next.splice(at, 1);
    if (one) next.splice(to, 0, one);
    setDraft(next);
    setNeedsYes("");
  };
  return (
    <Dialog name={route ? `Edit ${route.name}` : "Another model"} isOpen isWide onOpen={(isOpen) => !isOpen && onClose()}>
      <p className="soft">A model tries its routes in order. It uses one door, and every model in it speaks that door.</p>
      <form onSubmit={(event) => { event.preventDefault(); if (needsYes) return; void send(); }}>
        <Box name="Name" placeholder="Fast" autoComplete="off" maxLength={60} value={name} onChange={(event) => { setName(event.target.value); setNeedsYes(""); }} />
        <div className="access-field">
          <span>Door</span>
          <Choice name="Door" all={[{ id: "anthropic", name: "Anthropic Messages" }, { id: "openai", name: "OpenAI" }] as const} at={door} onChoose={(next) => { setDoor(next); setNeedsYes(""); }} />
        </div>
        <div className="access-field">
          <span>Models, in the order that they are tried</span>
          {draft.length === 0 && <p className="soft small">No model yet. Add one below.</p>}
          {draft.length > 0 && (
            <ol className="access-list">
              {draft.map((one, at) => (
                <li className="access-row" key={`${one.provider} ${one.model} ${at}`}>
                  <span className="access-row-main">
                    <span className="access-row-name"><Tile look={recipeLook({ key: one.provider, name: one.provider_name })} />{modelWords(one)}</span>
                    <span className="access-row-sub">{at === 0 ? "Tried first" : "Tried if the one before fails"}</span>
                  </span>
                  <span className="access-row-end">
                    <Button kind="quiet" aria-label={`Move ${modelWords(one)} up`} disabled={at === 0} onClick={() => move(at, -1)}><Sign name="back" /></Button>
                    <Button kind="quiet" aria-label={`Move ${modelWords(one)} down`} disabled={at === draft.length - 1} onClick={() => move(at, 1)}><Sign name="forward" /></Button>
                    <Button kind="quiet" aria-label={`Remove ${modelWords(one)}`} onClick={() => { setDraft(draft.filter((_, index) => index !== at)); setNeedsYes(""); }}><Sign name="close" /></Button>
                  </span>
                </li>
              ))}
            </ol>
          )}
        </div>
        {providers.length === 0 ? (
          <p className="soft">Add a provider in Vault first.</p>
        ) : (
          <div className="access-field">
            <span>Add a model</span>
            <div className="access-actions">
              <Menu
                trigger={<Button kind="quiet" aria-label="Provider"><Tile look={provider ? lookOfProvider(provider) : { sign: "key", tone: "grey" }} />{provider?.name ?? "No provider"}<Sign name="down" /></Button>}
                groups={[{ name: "Providers", items: allowed.map((one) => ({ id: one.key, name: one.name, sign: "key" as const, says: one.status === "saved" ? "Key saved" : "Key not set", isChosen: provider?.key === one.key })) }]}
                onChoose={(id) => { setProviderKey(id); setModelName(""); }}
              />
              {suggested.length > 0 ? (
                <Menu
                  trigger={<Button kind="quiet" aria-label="Model">{model || "No model"}<Sign name="down" /></Button>}
                  groups={[{ name: "Models", items: suggested.map((one) => ({ id: one, name: one, isChosen: model === one })) }]}
                  onChoose={(id) => setModelName(id)}
                />
              ) : (
                <Box name="Model" placeholder="The name that the provider knows" autoComplete="off" maxLength={100} value={modelName} onChange={(event) => setModelName(event.target.value)} />
              )}
              <Button disabled={!provider || !model || isSending} onClick={() => { if (provider && model) { setDraft(addModelTo(draft, provider, model)); setModelName(""); setNeedsYes(""); } }}>+ Add model</Button>
            </div>
          </div>
        )}
        {needsYes && (
          <div className="yellow" role="note">
            <p>{needsYes}</p>
            <div className="acts">
              <Button kind="main" disabled={isSending} onClick={() => void send(true)}>Allow and save</Button>
              <Button onClick={() => setNeedsYes("")}>Not now</Button>
            </div>
          </div>
        )}
        {why && <p role="alert">{why}</p>}
        {isAskingRemove ? (
          <div className="yellow" role="note">
            <p>Remove {route?.name}? The agents that use it keep their grants, and use the default model until another is chosen.</p>
            <div className="acts">
              <Button kind="main" disabled={isSending} onClick={() => void remove()}>Remove it</Button>
              <Button onClick={() => setAsking(false)}>Keep it</Button>
            </div>
          </div>
        ) : (
          <div className="access-actions">
            <Button kind="main" isSubmit disabled={isSending || !name.trim() || draft.length === 0 || draft.length > 8}>{route ? "Save route" : "Add model"}</Button>
            <Button kind="line" onClick={onClose}>Cancel</Button>
            {route && (route.default ? (
              <span className="soft small">It is the default model; choose another default first.</span>
            ) : route.agents.length === 0 ? (
              <Button kind="line" disabled={isSending} onClick={() => setAsking(true)}>Remove model</Button>
            ) : (
              <span className="soft small">Used by {route.agents.join(", ")}; give those agents another model first.</span>
            ))}
          </div>
        )}
      </form>
    </Dialog>
  );
}

/** Settings → Models: the default model, another model, providers and today’s use. */
export function Models() {
  const { value, why } = useAnswer<ModelsView>(MODELS);
  const { value: vault } = useAnswer<VaultView>(VAULT);
  const space = useSpace();
  const { say, tell } = useTelling();
  const [editing, setEditing] = useState<RouteView | "new">();
  const [addingProvider, setAddingProvider] = useState<{ recipe?: string }>();
  if (!value) return <Waiting why={why} />;
  const manager = value.may_manage;
  const recipes = vault?.recipes.providers ?? [];
  const usage = value.usage;
  const defaultRoute = value.default_model;
  const changeDefault = async (route: string | null) => {
    try {
      await space.act("/v1/do/model.default.set", defaultModelBody(route), [MODELS]);
      say({ says: route === null ? "The default model is DeepSeek · deepseek-flash." : `The default model is ${value.routes.find((one) => one.key === route)?.name ?? route}.` });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  return (
    <>
      <div className="access-head">
        <h2>Models</h2>
        <span className="access-scope"><Sign name="bolt" /> {routerWords(value.router)}</span>
      </div>
      <p className="soft access-intro">One door to the models your agents use. Factkeep adds the provider key; an agent only knows the model it was given.</p>
      <div className="access-sec">
        <h3>Model</h3>
        {manager && <Button kind="quiet" onClick={() => setEditing("new")}>+ Another model</Button>}
      </div>
      <div className="access-route">
        <div className="access-route-top">
          <b>Default model</b>
          {manager && (
            <Menu
              trigger={<Button kind="quiet" aria-label="Change the default model">Change <Sign name="down" /></Button>}
              groups={[{ name: "Default model", items: [
                { id: "", name: "DeepSeek · deepseek-flash", says: "The built-in default", isChosen: defaultRoute?.key === "default" },
                ...value.routes.map((one) => ({ id: one.key, name: one.name, says: routeWords(one), isChosen: defaultRoute?.key === one.key })),
              ] }]}
              onChoose={(id) => void changeDefault(id === "" ? null : id)}
            />
          )}
        </div>
        <div className="access-route-chain">
          {(defaultRoute?.models ?? []).map((model, at) => (
            <span key={`${model.provider} ${model.model} ${at}`}>
              {at > 0 && <span className="access-arrow" aria-hidden="true">→</span>}
              <span className="access-model">
                <Tile look={recipeLook({ key: model.provider, name: model.provider_name })} />
                {modelWords(model)}
              </span>
            </span>
          ))}
        </div>
        <div className="access-route-note">{defaultRoute ? routeWords(defaultRoute) : defaultModelWords(undefined)} Every agent uses it unless it picks another.</div>
      </div>
      {value.routes.length > 0 && (
        <>
          <div className="access-sec">
            <h3>Another model</h3>
            <span className="soft small">A model an agent may pick instead of the default</span>
          </div>
          <div className="access-list">
            {value.routes.map((route) => (
              <RouteCard key={route.key} route={route} canManage={manager} onEdit={() => setEditing(route)} />
            ))}
          </div>
        </>
      )}
      <div className="access-sec">
        <h3>Providers</h3>
        {manager && <Button kind="quiet" onClick={() => setAddingProvider({})}>+ Add a provider</Button>}
      </div>
      <div className="access-list">
        {value.providers.map((provider) => {
          const content = (
            <>
              <Tile look={recipeLook({ key: provider.recipe || provider.key, name: provider.name })} />
              <span className="access-row-main">
                <span className="access-row-name">
                  <bdi>{provider.name}</bdi>
                  <Label tone={provider.status === "saved" ? "green" : "grey"}><span className={provider.status === "saved" ? "access-state" : "access-state not-set"}>{statusWords({ kind: "model", status: provider.status })}</span></Label>
                </span>
                <span className="access-row-sub">{providerModels(provider)}</span>
              </span>
              {manager && <span className="access-row-end"><Sign name="open" /></span>}
            </>
          );
          return manager ? (
            <button key={provider.key} type="button" className="access-row" onClick={() => setAddingProvider({ recipe: provider.recipe || provider.key })} aria-label={`${provider.name} provider`}>{content}</button>
          ) : (
            <div key={provider.key} className="access-row">{content}</div>
          );
        })}
        {value.providers.length === 0 && <p className="soft small">No provider is saved yet. Add one in Vault.</p>}
      </div>
      <p className="access-footnote">
        Provider keys never reach an agent. A route falls back when a model fails or runs out. Today: {usageWords(usage)}. Limits stay with the computer or account.
      </p>
      {(usage.by_route.length > 0 || usage.by_agent.length > 0) && (
        <ul className="access-usage" aria-label="Today’s use by route and agent">
          {usage.by_route.map((line) => <li key={`route ${line.name}`}>Route {line.name}: {usageWords(line)}</li>)}
          {usage.by_agent.map((line) => <li key={`agent ${line.name}`}>Agent {line.name}: {usageWords(line)}</li>)}
        </ul>
      )}
      {editing && (
        <RouteDialog key={editing === "new" ? "new" : editing.key} route={editing === "new" ? undefined : editing} providers={value.providers} recipes={recipes} onClose={() => setEditing(undefined)} />
      )}
      {addingProvider && <AddServiceDialog only="model" {...(addingProvider.recipe && { initial: addingProvider.recipe })} onClose={() => setAddingProvider(undefined)} />}
    </>
  );
}
