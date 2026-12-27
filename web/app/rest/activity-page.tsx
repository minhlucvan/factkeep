import type { Head } from "../../client/shapes.ts";
import { Page, Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { ACTIVITY } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { ago, wholeTime } from "../words.ts";
import { did } from "./activity.ts";
import "./rest.css";

/** So many letters of what someone said stand in a line. */
const LONGEST = 300;
const start = (words: string): string => {
  const letters = [...words];
  return letters.length > LONGEST ? `${letters.slice(0, LONGEST).join("")}…` : words;
};

/** The last change of each thing, for whoever wants to see all that is stored. */
export function Activity() {
  const { value, why } = useAnswer<Head>(ACTIVITY);
  const { link } = useGoing();
  return (
    <Page look={LOOKS.activity} title="Activity">
      <p className="soft">The last change of each thing, the newest first. New ones appear by themselves.</p>
      {!value ? (
        <Waiting why={why} />
      ) : value.changed.length ? (
        <ol className="activity" aria-label="What changed">
          {value.changed.map((one) => {
            const { who, act, name, to } = did(one);
            const { href, onOpen } = link(to);
            const at = Date.parse(one.at);
            return (
              <li key={one.key} data-key={one.key}>
                <p>
                  <b>
                    <bdi>{who}</bdi>
                  </b>{" "}
                  {act}{" "}
                  <a href={href} onClick={onOpen}>
                    <bdi>{name}</bdi>
                  </a>{" "}
                  <time className="soft" dateTime={one.at} title={wholeTime(at)}>
                    {ago(at, Date.now())}
                  </time>
                </p>
                {one.words && (
                  <p className="soft small">
                    <bdi>{start(one.words)}</bdi>
                  </p>
                )}
              </li>
            );
          })}
        </ol>
      ) : (
        <p className="soft">Nothing has happened yet.</p>
      )}
      {value && value.total > value.changed.length && <p className="soft small">{`The newest ${value.changed.length} of ${value.total.toLocaleString("en-GB")} are shown.`}</p>}
    </Page>
  );
}
