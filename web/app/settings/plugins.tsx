import { useState } from "react";

import type { PluginLine, PluginList } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Setting } from "../../design/controls.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { PLUGINS } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { ago, many, nameOf, placeName } from "../words.ts";
import { pluginCard } from "./lines.ts";
import { Way, type Goes } from "./way.tsx";

/** What the team brought in, as cards. One that is pressed says what it may read, who used it, and where it runs. */
export function Plugins({ onGo }: Goes) {
  const { value, why } = useAnswer<PluginList>(PLUGINS);
  const [words, setWords] = useState("");
  const [open, setOpen] = useState<string>();
  if (!value) return <Waiting why={why} />;
  const one = value.plugins.find(({ key }) => key === open);
  if (one) return <OnePlugin line={one} onBack={() => setOpen(undefined)} onGo={onGo} />;
  const asked = words.trim().toLowerCase();
  const shown = value.plugins.map((line) => ({ key: line.key, card: pluginCard(line) })).filter(({ card }) => `${card.name} ${card.says}`.toLowerCase().includes(asked));
  return (
    <>
      <p className="soft">Bring in what your team already uses. You choose what each one may see.</p>
      {value.plugins.length > 0 && <input className="plugin-find" type="search" value={words} placeholder="Search plugins" aria-label="Search plugins" onChange={(event) => setWords(event.target.value)} />}
      <div className="plugins">
        {shown.map(({ key, card }) => (
          <button key={key} type="button" onClick={() => setOpen(key)}>
            <Tile look={LOOKS.plugin} />
            <b>
              <bdi>{card.name}</bdi>
            </b>
            <span className="soft">{card.says}</span>
            <span className={card.isOn ? "ready" : "act"}>{card.isOn ? "Connected" : card.waits ? "Waits for a yes" : "Not connected"}</span>
          </button>
        ))}
      </div>
      {!shown.length && <p className="soft">{asked ? "Nothing found. " : "There is no plugin here yet. "}An agent can build one: give it a task and say what it should do.</p>}
    </>
  );
}

function OnePlugin({ line, onBack, onGo }: Goes & { line: PluginLine; onBack: () => void }) {
  const card = pluginCard(line);
  const users = [...new Set(line.last.map(({ asked_by }) => nameOf(asked_by)))];
  return (
    <>
      <Button onClick={onBack}>
        <Sign name="back" />
        All plugins
      </Button>
      <h3 className="plugin-name">
        <Tile look={LOOKS.plugin} />
        <bdi>{card.name}</bdi>
      </h3>
      <p>{card.says}</p>
      <Setting name="Connected" says={card.waits ? "A version waits for a yes. Read its files first." : "Only a version that a person said yes to answers"}>
        <span>{card.isOn ? "Yes" : "No"}</span>
        <Way to={`/w/${line.key}`} onGo={onGo}>
          {card.waits ? "Read it and decide" : "See its files"}
        </Way>
      </Setting>
      <Setting name="May read" says="The pages that it gets with each question">
        <span>{card.reads.map((key) => placeName(key)).join(", ") || "Nothing"}</span>
      </Setting>
      <Setting name="May write" says="It only answers. Whoever asked does the rest.">
        <span>Nothing</span>
      </Setting>
      <Setting name="Who used it" says={`It answered ${many(line.answered, "question")}${line.failed ? `, and ${line.failed} failed` : ""}`}>
        <span>{users.join(", ") || "Nobody lately"}</span>
      </Setting>
      <Setting name="Runs on" says="Only where a person allowed it">
        <span>{line.seen ? `The computer of ${nameOf(line.seen.by)}, ${ago(Date.parse(line.seen.at), Date.now())}` : "No computer yet"}</span>
      </Setting>
    </>
  );
}
