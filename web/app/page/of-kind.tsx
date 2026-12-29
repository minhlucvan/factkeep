import type { LedHere, OfKind } from "../../client/shapes.ts";
import { isSign, Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { lookOf } from "../looks.ts";
import { folderAddress } from "../questions.ts";
import { useGoing } from "../using.tsx";
import { many } from "../words.ts";

/** The small word that says what kind of page this is. It leads to what that kind has and does. */
export function KindOf({ kind: { key, name, icon } }: { kind: OfKind }) {
  const { href, onOpen } = useGoing().link(folderAddress(key));
  return (
    <p className="kind-of">
      <a href={href} onClick={onOpen} title={`What the kind ${name} has and does`}>
        {isSign(icon) && <Sign name={icon} />}
        <bdi>{name}</bdi>
      </a>
    </p>
  );
}

/** The pages that lead here by a property of their kind, such as the varieties of a supplier. Nobody wrote them here. */
export function LeadHere({ all }: { all: readonly LedHere[] }) {
  const { link } = useGoing();
  return all.map(({ kind, name, property, pages, total }) => (
    <section key={`${kind} ${property}`} className="led-here" aria-label={name}>
      <h2 title={`They lead here with ${property}`}>{name}</h2>
      <ul className="part-list">
        {pages.map(({ key, title, icon }) => {
          const { href, onOpen } = link(folderAddress(key));
          return (
            <li key={key}>
              <a href={href} onClick={onOpen}>
                <Tile look={lookOf(key, icon ? { icon } : null)} />
                <b>
                  <bdi>{title}</bdi>
                </b>
              </a>
            </li>
          );
        })}
      </ul>
      {total > pages.length && <p className="soft">And {many(total - pages.length, "more page")}.</p>}
    </section>
  ));
}
