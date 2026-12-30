import { createContext, Fragment, use, type ReactNode } from "react";

import type { Block, Comparison, Mark, Part } from "../../client/shapes.ts";
import { Note } from "../../design/note.tsx";
import { Reading, Words } from "../reading/index.tsx";
import { large, many, sentence, withTitles } from "../words.ts";
import { Gone, New } from "./marks.tsx";
import { CALLED, isMoved, leadsTo, piecesOf } from "./pieces.ts";
import { changesOf } from "./properties.tsx";
import { TableOf } from "./table.tsx";
import "./comparing.css";

export { Gone, New } from "./marks.tsx";
export { changesOf, FromTo, isToldByProperties, valueWords, type Change } from "./properties.tsx";

/** The two ordinary words of the server for a page. Any other one is a mark against it. */
const ORDINARY = ["proposed", "supported"];
/** The same without what tells a reader nothing: how a program came to know it, and which ordinary mark it has. */
export const forReaders = <One extends Pick<Comparison, "also">>(told: One): One =>
  told.also ? { ...told, also: told.also.filter(({ name, was, now }) => name !== "known by" && !(name === "status" && ORDINARY.includes(was) && ORDINARY.includes(now))) } : told;
/** Whether nothing that a person reads is another. Where anything could not be compared, nobody knows that. */
export const sameWords = (told: Comparison): boolean => {
  const { blocks, not_compared, left_out, also, source, too_large, change, since } = forReaders(told);
  return since != null && !!blocks && !change && !blocks.some((block) => block.change) && !not_compared && !left_out?.length && !also?.length && !source && !too_large && !changesOf(told).length;
};

/** What the pages are called that a text leads to. */
const TitlesContext = createContext<Readonly<Record<string, string>>>({});

/** What differs between two versions, as the server found it. It compares nothing itself: a yes covers what the server
 * found, and nothing here may say something else. With `isWhole`, what stayed the same stands around it. */
export function Compared({ told, isWhole = false }: { told: Comparison; isWhole?: boolean }) {
  const { blocks, not_compared, left_out, also, source, too_large, change, since } = told;
  // Without an older version all of it is there to read.
  const isAll = isWhole || change === "new" || since === null;
  const properties = changesOf(told);
  // What is no page has one value, and the server calls it so. It needs no name.
  const alone = also?.find(({ name }) => name === VALUE);
  const others = also?.filter((one) => one !== alone) ?? [];
  const isSame = !isAll && blocks && !blocks.some((block) => block.change) && !not_compared && !also?.length && !source?.lines.length && !properties.length;
  return (
    <TitlesContext value={told.titles ?? NONE}>
      <div className="compared">
        {not_compared && (
          <Note>
            <strong>{`${sentence(not_compared)} Read all of it before you decide.`}</strong>
          </Note>
        )}
        {properties.length > 0 && (
          <dl aria-label="Properties">
            {properties.map(({ name, was, now }, at) => (
              <div key={at}>
                <dt>{name}</dt>
                <dd>
                  {was && <Gone says="gone"><bdi>{was}</bdi></Gone>} {now ? <New says="new"><bdi>{now}</bdi></New> : "nothing now"}
                </dd>
              </div>
            ))}
          </dl>
        )}
        {alone && (
          <p>
            <BeforeAndNow {...alone} />
          </p>
        )}
        {others.length > 0 && (
          <section aria-label="Also changed">
            <p className="compared-says">Also changed</p>
            <dl>
              {others.map(({ name, was, now }, at) => (
                <div key={at}>
                  <dt>{name}</dt>
                  <dd>
                    <BeforeAndNow was={was} now={now} />
                  </dd>
                </div>
              ))}
            </dl>
          </section>
        )}
        {too_large ? <p className="soft">This text is too large to show here.</p> : null}
        {isSame && <p>The words are the same.</p>}
        {blocks && partsOf(blocks, isAll)}
        {source && source.lines.length > 0 && (
          <section aria-label="Changed in the source">
            <p className="compared-says">Changed in the source</p>
            {partsOf(source.lines, false)}
            {source.total > source.lines.length && <p>{`${many(source.total - source.lines.length, "more line")} changed.`}</p>}
          </section>
        )}
        {left_out && left_out.length > 0 && (
          <Note>
            The source of this text holds words that are not shown above: <bdi>{left_out.join(" ")}</bdi>
          </Note>
        )}
      </div>
    </TitlesContext>
  );
}
const NONE = {};
const VALUE = "value";

const BeforeAndNow = ({ was, now }: { was: string; now: string }) => (
  <>
    {was && <Gone says="gone">{was}</Gone>} {now ? <New says="new">{now}</New> : "nothing now"}
  </>
);

/** Each block that changed, and with `isAll` those that stayed in between, drawn as they are read. */
function partsOf(blocks: readonly Block[], isAll: boolean): ReactNode[] {
  const parts: ReactNode[] = [];
  let same: Block[] = [];
  const end = (at: number) => {
    if (isAll && same.length) parts.push(<Reading key={`same ${at}`} file={{ path: "", show: "text", blocks: same }} />);
    same = [];
  };
  blocks.forEach((block, at) => {
    if (!block.change) return void same.push(block);
    end(at);
    parts.push(<Changed key={at} block={block} isWhole={isAll} />);
  });
  end(blocks.length);
  return parts;
}

function Changed({ block, isWhole }: { block: Block; isWhole: boolean }) {
  const { change, shape, text, marks, was } = block;
  if (shape === "table" || shape === "chart" || shape === "rule") {
    return (
      <Side is={change}>
        <Says>{`${large(change ?? "")} ${CALLED[shape]}`}</Says>
        {shape === "table" && <TableOf block={block} isWhole={isWhole} />}
        {shape === "chart" && (
          <p>
            {`${block.value} by ${block.label}, drawn as ${block.line ? "a line" : "bars"}.`}
            {block.drawn_before && ` Before, it was drawn as ${block.drawn_before}.`}
            {block.other_table && " Before, it showed another table."}
          </p>
        )}
      </Side>
    );
  }
  const problem = shape === "code" && block.problem ? <p className="soft small">{`This chart cannot be drawn: ${sentence(block.problem)}`}</p> : null;
  if (change !== "changed" || !was) {
    const All = change === "gone" ? Gone : New;
    return (
      <Side is={change}>
        <Says>{`${large(change ?? "")} ${CALLED[shape]}`}</Says>
        {problem}
        <Line block={block}>
          <All>
            <Pieces isCode={shape === "code"} text={text} marks={marks} parts={[]} />
          </All>
        </Line>
      </Side>
    );
  }
  const [then, now] = [leadsTo(was.marks), leadsTo(marks)];
  const isPlace = isMoved(block);
  return (
    <Side is={change}>
      {!isPlace && (
        <>
          <Says>Before</Says>
          {/* Only the words are known of it, and not what kind of block it was. */}
          <p className="compared-was">
            <Pieces isCode={shape === "code"} text={was.text} marks={was.marks} parts={was.del} as={Gone} says="gone" same={now} />
          </p>
        </>
      )}
      <Says>Now</Says>
      {problem}
      <Line block={block}>
        <Pieces isCode={shape === "code"} text={text} marks={marks} parts={block.ins ?? []} as={New} says="new" same={then} />
      </Line>
      {isPlace && <p className="soft small">The words are the same, but they stand in the text in another way.</p>}
    </Side>
  );
}

const Side = ({ is, children }: { is: Block["change"]; children: ReactNode }) => (
  <div className="compared-part" data-change={is}>
    {children}
  </div>
);
const Says = ({ children }: { children: ReactNode }) => <p className="compared-says">{children}</p>;

/** The words of a block as large as they stand in the text. It is no heading of this page, so it is not one here. */
function Line({ block, children }: { block: Block; children: ReactNode }) {
  if (block.shape === "code") return <pre tabIndex={0}>{children}</pre>;
  return (
    <p data-shape={block.shape}>
      {block.shape === "item" && block.marker && <span className="soft">{`${block.marker} `}</span>}
      {children}
    </p>
  );
}

type PiecesOwn = { text: string; marks: readonly Mark[]; parts: readonly Part[]; as?: typeof New; says?: string; /** Where the links of the other version lead. */ same?: ReadonlySet<string>; /** It stands there letter by letter. */ isCode?: boolean };

function Pieces({ text, marks, parts, as: Is = New, says, same, isCode = false }: PiecesOwn) {
  const titles = use(TitlesContext);
  return piecesOf(text, marks, parts).map((piece) => {
    const words = <Words text={isCode || piece.marks.length ? piece.text : withTitles(piece.text, titles)} marks={piece.marks} />;
    return (
      <Fragment key={piece.from}>
        {piece.isIn ? <Is says={says}>{words}</Is> : words}
        {piece.leads.map((address) => (
          <Fragment key={address}> {same && !same.has(address) ? <Is says={says}>{`(${address})`}</Is> : <span className="soft">{`(${address})`}</span>}</Fragment>
        ))}
      </Fragment>
    );
  });
}
