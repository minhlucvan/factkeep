import { useLayoutEffect, useRef, type FocusEvent } from "react";

import type { TaskStory } from "../../client/shapes.ts";
import { taskAddress } from "../journal/index.tsx";
import { useGoing } from "../using.tsx";
import { plainTitle } from "../words.ts";
import { drawn, SIZE } from "./chain.ts";
import { labelOf, stageOf, whoHas } from "../task-says.ts";

/** More boxes than these are no picture any more, and then their names stand there. */
const MOST = 60;
/** So many letters fit into a box. */
const LONGEST = 22;
/** The words below it are smaller. */
const MOST_BELOW = 26;

const cut = (text: string, most = LONGEST): string => {
  const letters = [...text];
  return letters.length > most ? `${letters.slice(0, most - 1).join("")}…` : text;
};

/** A tab goes to a box that is half in sight without moving it there. A finger must not move it either. */
const showWhole = ({ currentTarget: box }: FocusEvent<Element>) => {
  if (box.matches(":focus-visible")) box.scrollIntoView({ block: "nearest", inline: "nearest" });
};

/** The tasks before and after this one, with an arrow from each to those that wait for it. */
export function Chain({ story }: { story: TaskStory }) {
  const { link } = useGoing();
  const { line, above, below, beside, beside_more: more, arrows } = story;
  const lines = [...above, line, ...below, ...beside];
  const { boxes, lines: drawnArrows, width, height } = drawn(lines.map(({ key }) => key), arrows);
  const own = boxes.get(line.key);
  const box = useRef<HTMLDivElement>(null);
  const middle = (own?.x ?? 0) + SIZE.wide / 2;
  useLayoutEffect(() => {
    if (box.current) box.current.scrollLeft = middle - box.current.clientWidth / 2;
  }, [middle]);
  const left = (
    <>
      {more > 0 && <p className="soft small">{`and ${more.toLocaleString("en-GB")} more that the tasks after this one also wait for.`}</p>}
      {story.cut && <p className="soft small">The chain is very long. A part of it is left out.</p>}
    </>
  );
  if (lines.length > MOST) {
    return (
      <>
        <p className="soft small">{`${lines.length} tasks are too many for a picture.`}</p>
        <ul className="chain-names">
          {lines.map((one) => {
            const { href, onOpen } = link(taskAddress(one.key));
            return (
              <li key={one.key}>
                <a href={href} onClick={onOpen}>
                  <bdi>{plainTitle(one.title)}</bdi>
                </a>{" "}
                <span className="soft">{`${whoHas(one)} · ${labelOf(one).words}`}</span>
              </li>
            );
          })}
        </ul>
        {left}
      </>
    );
  }
  return (
    <>
      <div ref={box} className="chain" role="group" aria-label="The tasks before and after this one">
        <svg viewBox={`0 0 ${width} ${height}`} width={width} height={height}>
          <defs>
            <marker id="arrow-head" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="7" markerHeight="7" orient="auto">
              <path d="M0 0L8 4L0 8z" />
            </marker>
          </defs>
          {drawnArrows.map(({ from, to, at }) => {
            const half = (from.x + to.x) / 2;
            return <path key={at} className={arrows[at]?.asked ? "arrow asked" : "arrow"} d={`M${from.x} ${from.y}C${half} ${from.y} ${half} ${to.y} ${to.x - 2} ${to.y}`} markerEnd="url(#arrow-head)" />;
          })}
          {lines.map((one) => {
            const { x, y } = boxes.get(one.key) ?? { x: 0, y: 0 };
            const isOwn = one.key === line.key;
            const { href, onOpen } = link(taskAddress(one.key));
            const [title, who, { words }] = [plainTitle(one.title), whoHas(one), labelOf(one)];
            return (
              <a key={one.key} href={href} className={`node ${stageOf(one)}${isOwn ? " own" : ""}`} aria-label={`${title}, ${who}, ${words}${isOwn ? ", this task" : ""}`} aria-current={isOwn || undefined} onClick={onOpen} onFocus={showWhole}>
                <title>{`${title}, ${who}`}</title>
                <rect x={x} y={y} width={SIZE.wide} height={SIZE.tall} rx="9" />
                <text x={x + 11} y={y + 23} className="node-title">
                  {cut(title)}
                </text>
                <text x={x + 11} y={y + 42}>
                  {`${cut(who, MOST_BELOW - words.length)} · ${words}`}
                </text>
              </a>
            );
          })}
        </svg>
      </div>
      {arrows.some(({ asked }) => asked) && <p className="soft small">A dashed arrow means that the work of one task asked for the other.</p>}
      {left}
    </>
  );
}
