import type { MouseEvent, ReactNode } from "react";

import { Label } from "./label.tsx";
import { Sign, type SignName } from "./signs.tsx";
import { Tile, type Look, type Tone } from "./tile.tsx";

type Way = { href: string; onOpen: (event: MouseEvent) => void };
export type ViewLink = Way & { name: string; sign: SignName; isShown: boolean };

/** The row above a list: the ways to look at it, and what one can do with it, which stands at the right. */
export function Views({ all, children }: { all: readonly ViewLink[]; children?: ReactNode }) {
  return (
    <div className="vbar">
      <nav aria-label="Views">
        {all.map(({ name, sign, href, onOpen, isShown }) => (
          <a key={name} href={href} onClick={onOpen} aria-current={isShown || undefined}>
            <Sign name={sign} />
            {name}
          </a>
        ))}
      </nav>
      <div className="acts">{children}</div>
    </div>
  );
}

export type BoardColumn = { name: string; tone: Tone; count?: number; cards: readonly (Way & { id: string; look: Look; name: ReactNode; says?: string })[] };

/** A column for each state. Here one only reads: a card tells what is, and nobody moves it. */
export function Board({ name, columns }: { name: string; columns: readonly BoardColumn[] }) {
  return (
    // It can be wider than the page. Whoever has only keys moves it with the arrows.
    <div className="board" role="region" aria-label={name} tabIndex={0}>
      {columns.map((column) => (
        <section key={column.name} className="bcol" aria-label={column.name}>
          <h3>
            <Label tone={column.tone}>{column.name}</Label> {column.count !== undefined && <span className="soft">{column.count.toLocaleString("en-GB")}</span>}
          </h3>
          <ul data-list="">
            {column.cards.map((card) => (
              <li key={card.id} className="card">
                <b>
                  <Tile look={card.look} />
                  <a href={card.href} onClick={card.onOpen}>
                    {card.name}
                  </a>
                </b>
                {card.says && <div>{card.says}</div>}
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
