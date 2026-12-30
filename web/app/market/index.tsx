import { useRef, useState, type ChangeEvent, type ReactNode } from "react";

import type { Agents, Offered, PluginList } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tabs } from "../../design/tabs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { To } from "../link.tsx";
import { LOOKS } from "../looks.ts";
import { Plain } from "../plain.tsx";
import { AGENTS, AT_WORK, OFFERED, PLUGINS, TODAY } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { many, setupAddress, whyOf } from "../words.ts";
import { bring } from "./bring.ts";
import { chosen, found, SAYS, waresOf, type Shelf, type Ware } from "./words.ts";
import "./market.css";

const MARKET = "/marketplace";
const addressOf = ({ id }: Ware): string => `${MARKET}?${new URLSearchParams({ see: id })}`;
const lookOf = ({ kind }: Ware) => (kind === "agent" ? LOOKS.agent : LOOKS.plugin);

/** Agents and plugins that a person can add, and one page for each. */
export function Market({ query }: { query: URLSearchParams }) {
  const offered = useAnswer<Offered>(OFFERED);
  const agents = useAnswer<Agents>(AGENTS);
  const plugins = useAnswer<PluginList>(PLUGINS);
  const see = query.get("see");
  const all = offered.value && agents.value && plugins.value ? waresOf(offered.value, agents.value.agents, plugins.value.plugins) : undefined;
  const one = all?.find(({ id }) => id === see);
  if (one) return <One ware={one} />;
  return (
    <Page look={LOOKS.plugin} title="Marketplace" isWide>
      {!all ? <Waiting why={offered.why ?? agents.why ?? plugins.why} /> : see ? <p role="alert">Nothing with this name comes with Factkeep. <To to={MARKET}>See all</To></p> : <Shelves all={all} />}
    </Page>
  );
}

export function Shelves({ all }: { all: readonly Ware[] }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const [shelf, setShelf] = useState<Shelf>("all");
  const [words, setWords] = useState("");
  const shown = found(all, shelf, words);
  return (
    <div className="market">
      <p className="soft">Agents and plugins for this space. Nothing works before you say yes to it.</p>
      <Tabs
        name="What to show"
        all={[
          { id: "all", name: "All" },
          { id: "agents", name: "Agents", sign: "agent" },
          { id: "plugins", name: "Plugins", sign: "plug" },
        ]}
        at={shelf}
        onChoose={setShelf}
      >
        <input type="search" value={words} placeholder="Search" aria-label="Search the marketplace" onChange={(event) => setWords(event.target.value)} />
      </Tabs>
      <ul className="wares" aria-label="Agents and plugins">
        {shown.map((ware) => {
          const { href, onOpen } = link(addressOf(ware));
          return (
            <li key={ware.id}>
              <a href={href} onClick={onOpen}>
                <Tile look={lookOf(ware)} />
                <b>{ware.name}</b>
                <span className="soft">{ware.about}</span>
                <span className={`stands ${ware.stands}`}>{ware.stands === "new" ? (ware.kind === "agent" ? "Agent" : "Plugin") : SAYS[ware.stands]}</span>
              </a>
            </li>
          );
        })}
      </ul>
      {!shown.length && <p className="soft">Nothing found.</p>}
      {me.role !== "read" && <FromFolder />}
    </div>
  );
}

/** An agent or a plugin that lies on the computer of this person. */
function FromFolder() {
  const space = useSpace();
  const { go } = useGoing();
  const input = useRef<HTMLInputElement>(null);
  const [says, setSays] = useState("");
  const [isSending, setSending] = useState(false);
  const take = async ({ target }: ChangeEvent<HTMLInputElement>) => {
    const one = chosen([...(target.files ?? [])]);
    // The same folder can be chosen again after something in it was put right.
    target.value = "";
    if ("why" in one) return setSays(one.why);
    setSending(true);
    setSays(`${many(one.files.length, "file")} on the way${one.left ? `. ${many(one.left, "file")} stay on your computer, because they are hidden or in node_modules` : ""}.`);
    try {
      await bring(space, one);
      go(`/w/${one.key}`);
    } catch (error) {
      setSays(whyOf(error));
      setSending(false);
    }
  };
  return (
    <section className="own-folder" aria-label="From a folder">
      <h2>From a folder</h2>
      <p className="soft">Somebody gave you an agent or a plugin, or you made one? Choose its folder. You read it before it counts.</p>
      <input ref={input} type="file" multiple hidden aria-hidden="true" tabIndex={-1} {...{ webkitdirectory: "" }} onChange={(event) => void take(event)} />
      <Button disabled={isSending} onClick={() => input.current?.click()}>
        <Sign name="folder" />
        Choose a folder
      </Button>
      <p role="status">{says}</p>
    </section>
  );
}

/** What the files of a plugin do not say in a line. */
const PLUGIN_FACTS: Record<string, [string, ReactNode][]> = {
  "plugins/dsh": [
    ["Reads", <>What its agents may read. <b>That is sent to DeepSeek and worked on there.</b></>],
    ["Writes", "Nothing by itself. Its agents write what their own rights allow"],
    ["Works on", "A Mac of yours that stays on. It is downloaded there, about 750 MB, when you set up an agent"],
    ["Costs", "What DeepSeek takes for your key"],
  ],
  "plugins/care": [
    ["Reads", <>All pages of this space, through admin. <b>What admin reads is sent to DeepSeek and worked on there.</b></>],
    ["Writes", "One page with its answer. admin may suggest small repairs, and they wait for your yes"],
    ["Works on", "The Mac where admin works. Without admin it does nothing"],
    ["Costs", "What admin uses for one round a day"],
  ],
};

/** What a person reads before they add it. */
export function One({ ware }: { ware: Ware }) {
  const { id, kind, name, about, stands, writes, files, handbook } = ware;
  const isAdmin = id === "agents/admin";
  const facts: [string, ReactNode][] =
    kind === "agent"
      ? [
          ["Reads", <>All pages of this space. <b>What it reads is sent to DeepSeek and worked on there.</b></>],
          ["Writes", writes ? "It suggests pages and changes. They wait for your yes" : "Nothing. It answers, and names the pages behind its answer"],
          ["Starts", isAdmin ? "Each morning, when you write to it, and for a task" : writes ? "When you write to it, and for a task" : "When you write to it"],
          ["Works on", "A Mac of yours that stays on, or in a window of your own"],
          ["Costs", "What DeepSeek takes for your key. You set a limit for each day on that Mac"],
        ]
      : [
          ["Brings", files?.join(", ")],
          ...(PLUGIN_FACTS[id] ?? []),
        ];
  return (
    <Page look={lookOf(ware)} title={name} way={[{ name: "Marketplace", to: MARKET }]}>
      <div className="ware">
        <p>{about}.</p>
        <Adding ware={ware} />
        <dl>
          {facts.map(([name, value]) => (
            <div key={name}>
              <dt>{name}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
        {handbook && stands === "new" && (
          <section aria-label="Its handbook">
            <h2>Its handbook</h2>
            <p className="soft">You can change every word of it later.</p>
            <Plain text={handbook} />
          </section>
        )}
      </div>
    </Page>
  );
}

function Adding({ ware: { id, kind, name, stands } }: { ware: Ware }) {
  const space = useSpace();
  const { go, link } = useGoing();
  const [isSending, setSending] = useState(false);
  const [why, setWhy] = useState("");
  // An agent that waits goes on with its setup, where its one yes is.
  const place = kind === "plugin" ? `/w/${id}` : stands === "here" ? `/${id}` : setupAddress(id);
  if (stands !== "new") {
    const { href, onOpen } = link(place);
    return (
      <div className="acts">
        <a className="button line" href={href} onClick={onOpen}>
          {stands === "here" ? `Open ${name}` : kind === "agent" ? `Set up ${name}` : "Read it and decide"}
        </a>
        <span className="soft">{SAYS[stands]}</span>
      </div>
    );
  }
  if (space.me.role === "read") return <p className="soft">You only read here. Somebody who may write in this space can add it.</p>;
  const add = async () => {
    setSending(true);
    try {
      await space.act("/v1/do/offer.take", { offer: kind === "agent" ? id.slice("agents/".length) : id }, [AT_WORK, AGENTS, PLUGINS, TODAY]);
      go(place);
    } catch (error) {
      setWhy(whyOf(error));
      setSending(false);
    }
  };
  return (
    <>
      <div className="acts">
        <Button kind="main" disabled={isSending} onClick={() => void add()}>
          Add {name}
        </Button>
        <span className="soft">{kind === "agent" ? "Then you choose its Mac. It starts only after your yes." : "It waits for your yes, and does nothing before."}</span>
      </div>
      {why && <p role="alert">{why}</p>}
    </>
  );
}
