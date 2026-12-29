import { useId, useMemo, useRef, useState, type PointerEvent, type RefObject } from "react";

import type { KindShown } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { KIND } from "../folder/index.tsx";
import { folderAddress } from "../questions.ts";
import { useGoing } from "../using.tsx";
import { mandateAddress, nameOf } from "../words.ts";
import { lookIn } from "./has.tsx";
import { heightOf, linesOf, placesOf, sizeOf, type Spot } from "./map.ts";
import { kindName } from "./words.ts";

/** So far the hand moves before it moves a card. Less is a click. */
const STILL = 5;
type Held = { key: string; from: Spot; x: number; y: number; isMoving: boolean };

/** All kinds as cards, and what leads from one to another. */
export function KindMap({ kinds, onMove }: { kinds: readonly KindShown[]; onMove?: ((key: string, to: Spot) => void) | undefined }) {
  const head = useId();
  /** Where this person put a card, until everybody sees it there. */
  const [moved, setMoved] = useState<ReadonlyMap<string, Spot>>(new Map());
  const held = useRef<Held>(undefined);
  const wasMoved = useRef(false);
  const homes = useMemo(() => placesOf(kinds), [kinds]);
  const places = new Map([...homes, ...moved]);
  const { wide, high } = sizeOf(kinds, places);
  const down = (event: PointerEvent, key: string) => {
    wasMoved.current = false;
    const from = places.get(key);
    if (!onMove || event.button || !from) return;
    held.current = { key, from, x: event.clientX, y: event.clientY, isMoving: false };
  };
  const move = (event: PointerEvent<HTMLElement>) => {
    const now = held.current;
    if (!now) return;
    const [byX, byY] = [event.clientX - now.x, event.clientY - now.y];
    if (!now.isMoving && Math.hypot(byX, byY) < STILL) return;
    if (!now.isMoving) event.currentTarget.setPointerCapture(event.pointerId);
    now.isMoving = true;
    setMoved(new Map(moved).set(now.key, [Math.max(0, Math.round(now.from[0] + byX)), Math.max(0, Math.round(now.from[1] + byY))]));
  };
  const up = () => {
    const now = held.current;
    held.current = undefined;
    if (!now?.isMoving) return;
    wasMoved.current = true;
    const to = moved.get(now.key);
    if (to) onMove?.(now.key, to);
  };
  const cancel = () => {
    const now = held.current;
    held.current = undefined;
    if (now?.isMoving) setMoved(new Map([...moved].filter(([key]) => key !== now.key)));
  };
  return (
    <div className="kmap" style={{ width: wide, height: high }}>
      <svg width={wide} height={high} aria-hidden="true">
        <defs>
          <marker id={head} viewBox="0 0 8 8" refX="7" refY="4" markerWidth="8" markerHeight="8" orient="auto">
            <path d="M0 0l8 4-8 4z" />
          </marker>
        </defs>
        {linesOf(kinds, places).map(({ from, to, isTask, path }, at) => (
          <path key={`${from} ${to} ${at}`} className={isTask ? "da" : undefined} markerEnd={`url(#${head})`} d={path} />
        ))}
      </svg>
      {kinds.map((kind) => (
        <Card key={kind.key} kind={kind} all={kinds} at={places.get(kind.key) ?? [0, 0]} isMovable={onMove !== undefined} wasMoved={wasMoved} onDown={(event) => down(event, kind.key)} onMove={move} onUp={up} onCancel={cancel} />
      ))}
    </div>
  );
}

type CardOwn = { kind: KindShown; all: readonly KindShown[]; at: Spot; isMovable: boolean; wasMoved: RefObject<boolean>; onDown: (event: PointerEvent) => void; onMove: (event: PointerEvent<HTMLElement>) => void; onUp: () => void; onCancel: () => void };

function Card({ kind, all, at: [left, top], isMovable, wasMoved, onDown, onMove, onUp, onCancel }: CardOwn) {
  const { link } = useGoing();
  const { href, onOpen } = link(folderAddress(kind.key));
  const called = (key: string | null | undefined) => {
    const to = all.find((one) => one.key === key);
    return to && kindName(to.name);
  };
  return (
    <article className={isMovable ? "kn movable" : "kn"} aria-label={kindName(kind.name)} style={{ left, top, height: heightOf(kind) }} onPointerDown={onDown} onPointerMove={onMove} onPointerUp={onUp} onPointerCancel={onCancel}>
      <a
        className="kind-card"
        href={href}
        draggable={false}
        onClick={(event) => {
          // It was moved, and that is no click.
          if (wasMoved.current) return event.preventDefault();
          onOpen(event);
        }}
      >
        <Tile look={lookIn(kind)} />
        <b>
          <bdi>{kindName(kind.name)}</bdi>
        </b>
      </a>
      <ul>
        {kind.has.map((one) => (
          <li key={one.id}>
            <Sign name={KIND[one.type].sign} />
            <span>{one.name}</span>
            <small>{called(one.to) ?? (one.needed ? "needed" : "")}</small>
          </li>
        ))}
        {!kind.has.length && (
          <li>
            <span className="soft">Title and text</span>
          </li>
        )}
      </ul>
      {kind.works.length > 0 && (
        <p>
          {kind.works.map(({ key, title, mandate }) => {
            const name = mandate ? title : nameOf(key);
            const to = link(mandate ? mandateAddress(key) : `/${key}`);
            return (
              <a key={key} href={to.href} draggable={false} title={name} aria-label={name} onClick={(event) => (wasMoved.current ? event.preventDefault() : to.onOpen(event))}>
                <Sign name={mandate ? "seal" : "agent"} />
              </a>
            );
          })}
        </p>
      )}
    </article>
  );
}
