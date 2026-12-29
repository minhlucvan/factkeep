import { useState } from "react";

import { Paste } from "../../design/paste.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { To } from "../link.tsx";
import { LOOKS } from "../looks.ts";
import { WAYS_TO_START } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { LetIn, type Stage } from "../let-in.tsx";
import { filled, type StartWays } from "./start.ts";

/** Where a person types the code that a computer shows, and the text that begins the work of an agent in a project. An
 * agent and the program send people here. */
export function Start() {
  const { me } = useSpace();
  const { place } = useGoing();
  const { value, why } = useAnswer<StartWays>(WAYS_TO_START);
  const [chosen, setChosen] = useState("begin");
  const [stage, setStage] = useState<Stage>("typing");
  const way = value?.ways.find(({ name }) => name === chosen) ?? value?.ways[0];
  return (
    <Page look={LOOKS.logins} title="Let a computer in">
      <div className="told">
      <p className="soft">Your agent shows a code of eight letters. Type it here, once for each computer.</p>
      <LetIn onStage={setStage} />
      {stage === "in" && (
        <p className="soft">
          What it makes appears in <To to="/today">Today</To>. You can end this login at any time in <To to="/agents">Logins and keys</To>.
        </p>
      )}
      <h2>No code yet?</h2>
      <p>Paste this into your AI agent, such as Claude Code or Codex, in the folder of your project. The agent does the rest.</p>
      {me.role === "read" && <p className="soft">You can only read here, so an agent that works for you can only read too.</p>}
      {way && value ? (
        <>
          <Paste text={filled(way.text, location.origin + place.before)} name="The text for your agent" />
          <details>
            <summary>It should do something else</summary>
            {value.ways.map(({ name, title, about }) => (
              <p key={name}>
                <label>
                  <input type="radio" name="way" checked={name === way.name} onChange={() => setChosen(name)} /> <b>{title}</b>
                </label>{" "}
                <span className="soft">{about}</span>
              </p>
            ))}
          </details>
        </>
      ) : (
        <Waiting why={why} />
      )}
      <details>
        <summary>It does not work</summary>
        <ul>
          <li>
            <b>The program factkeep is missing.</b> It is installed once on each computer. Ask the person who runs this server.
          </li>
          <li>
            <b>You see no code.</b> Say to your agent: “Show me the code that factkeep login printed.” If it shows none, your computer is in already.
          </li>
          <li>
            <b>The code is not taken.</b> It works for 10 minutes. Say to your agent: “Log in again.”
          </li>
          <li>
            <b>The agent asks before it does something.</b> That is right. Read what it wants before you allow it.
          </li>
          <li>
            <b>The agent has no network.</b> Codex, for example, has none in its usual setting. Allow it for this.
          </li>
        </ul>
      </details>
      </div>
    </Page>
  );
}
