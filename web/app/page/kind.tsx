import type { HasProperty, KindHere, Kinds, LedHere, Page } from "../../client/shapes.ts";
import { Sign, type SignName } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { addressOf } from "../frame/index.tsx";
import { lookOf } from "../looks.ts";
import { folderAddress } from "../questions.ts";
import { useGoing } from "../using.tsx";
import { many } from "../words.ts";

/** The name for several of a kind. */
export function manyOf(name: string): string {
  if (/[^aeiou]y$/i.test(name)) return `${name.slice(0, -1)}ies`;
  return /s$/i.test(name) ? name : `${name}s`;
}

const lookOfKind = (key: string, icon: string | undefined) => lookOf(key, icon === undefined ? {} : { icon });

/** The kind of a page, at the beginning of the line below its title. */
export function OfKind({ kind: { key, name, icon } }: { kind: KindHere }) {
  const { link } = useGoing();
  const { href, onOpen } = link(folderAddress(key));
  const { sign, own } = lookOfKind(key, icon);
  return (
    <a className="kc" href={href} onClick={onOpen} title={`What a ${name.toLowerCase()} has and does`}>
      {own ? <span aria-hidden="true">{own}</span> : <Sign name={sign} />}
      <bdi>{name}</bdi>
    </a>
  );
}

/** The kind of this page with what it has. `all` is what people call its pages, and `writes` says whether this person may
 * change it. */
export type ItsKind = { key: string; name: string; all: string; sign: SignName; saw: number | undefined; writes: boolean; has: readonly HasProperty[] };
export function itsKind({ kind }: Page, kinds: Kinds | undefined): ItsKind | undefined {
  const one = kinds?.kinds.find(({ key }) => key === kind?.key);
  return one && kinds && { key: one.key, name: one.name, all: manyOf(one.name).toLowerCase(), sign: lookOfKind(one.key, one.icon).sign, saw: one.saw, writes: kinds.writes, has: one.has };
}

/** The pages that lead here by a property of their kind, below the text. */
export const PagesThatLead = ({ all }: { all: readonly LedHere[] }) => all.map((one) => <Leading key={`${one.kind} ${one.property}`} one={one} />);

function Leading({ one: { name, pages, total } }: { one: LedHere }) {
  const { link } = useGoing();
  const left = total - pages.length;
  return (
    <section className="panel inside" aria-label={name}>
      <h3>{name}</h3>
      <ul>
        {pages.map(({ key, title, icon }) => {
          const { href, onOpen } = link(addressOf(key, { opens: true }));
          return (
            <li key={key}>
              <a className="ln" href={href} onClick={onOpen}>
                <Tile look={lookOfKind(key, icon)} />
                <b>
                  <bdi>{title}</bdi>
                </b>
              </a>
            </li>
          );
        })}
      </ul>
      {left > 0 && <p className="soft">{`And ${many(left, "more page", "more pages")}.`}</p>}
    </section>
  );
}
