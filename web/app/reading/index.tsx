import { Fragment, type ReactNode } from "react";

import type { Block, Mark, TextFile } from "../../client/shapes.ts";
import "./reading.css";

/** A text to read, as the server took it apart. Whatever someone wrote only ever becomes words. A first heading that
 * only says the title of the page again, `without`, is left out. */
export function Reading({ file, without }: { file: TextFile; without?: string }) {
  const all = file.blocks ?? [];
  const blocks = all[0]?.shape === "heading" && all[0].text.toLowerCase() === without?.toLowerCase() ? all.slice(1) : all;
  const parts: ReactNode[] = [];
  for (let at = 0; at < blocks.length; at++) {
    const block = blocks[at] as Block;
    if (block.shape !== "item") {
      parts.push(<One key={at} block={block} />);
      continue;
    }
    const end = blocks.findIndex((one, place) => place > at && one.shape !== "item");
    const items = blocks.slice(at, end < 0 ? undefined : end) as Item[];
    parts.push(<List key={at} items={items} />);
    at += items.length - 1;
  }
  return (
    <div className="reading">
      {parts}
      {file.too_large && <p className="soft">This text is too large to show here.</p>}
      {file.left_out && file.left_out.length > 0 && (
        <p role="note" className="soft small">
          The source of this text holds words that are not shown above: <bdi>{file.left_out.join(" ")}</bdi>
        </p>
      )}
    </div>
  );
}

function One({ block }: { block: Exclude<Block, Item> }) {
  const words = <Words text={block.text} marks={block.marks} />;
  switch (block.shape) {
    case "heading": {
      const Heading = `h${Math.min(block.level + 1, 6)}` as "h2";
      return <Heading className={`size-${Math.min(block.level, 3)}`}>{words}</Heading>;
    }
    case "paragraph":
      return <p>{words}</p>;
    case "quote":
      return <blockquote>{words}</blockquote>;
    case "code":
      return (
        <pre tabIndex={0}>
          <code>{block.text}</code>
        </pre>
      );
    case "rule":
      return <hr />;
    case "table":
      return (
        <div className="table" role="region" aria-label={block.heading ?? "Table"} tabIndex={0}>
          <table>
            <thead>
              <tr>
                {block.columns.map((name, at) => (
                  <th key={at} scope="col">
                    {name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {block.rows.map((row, at) => (
                <tr key={at}>
                  {row.map((cell, place) => (
                    <td key={place}>{cell}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      );
    case "chart":
      return <p className="soft small">{`A chart of ${block.value} by ${block.label} stands here. Its numbers are in the table.`}</p>;
  }
}

type Item = Extract<Block, { shape: "item" }>;

/** Items that stand below each other. A deeper one stands in the item before it, and so does a further paragraph. */
function List({ items }: { items: readonly Item[] }) {
  const depth = Math.min(...items.map((one) => one.depth));
  const groups: Item[][] = [];
  for (const item of items) {
    const last = groups.at(-1);
    if (last && (item.depth > depth || !item.marker)) last.push(item);
    else groups.push([item]);
  }
  const [first] = items;
  const number = /^\d+/.exec(first?.marker ?? "")?.[0];
  const inside = groups.map(([head, ...rest], at) => {
    const own = rest.findIndex((one) => one.depth > depth);
    const [more, deeper] = own < 0 ? [rest, []] : [rest.slice(0, own), rest.slice(own)];
    return (
      <li key={at}>
        {[head as Item, ...more].map(({ text, marks }, place) => (
          <p key={place}>
            <Words text={text} marks={marks} />
          </p>
        ))}
        {deeper.length > 0 && <List items={deeper} />}
      </li>
    );
  });
  return number === undefined ? <ul>{inside}</ul> : <ol start={Number(number)}>{inside}</ol>;
}

/** Only these lead out of the app. Any other address is no link, and its words stay. */
const LEADS = /^(https?:\/\/|mailto:)/i;

/** Cuts a text where a look begins or ends, and gives each piece all of its looks. */
export function Words({ text, marks }: { text: string; marks: readonly Mark[] }) {
  const cuts = [...new Set([0, text.length, ...marks.flatMap(([start, end]) => [start, end])])].sort((one, two) => one - two);
  return cuts.slice(0, -1).map((start, at) => {
    const own = marks.filter(([from, to]) => from <= start && to > start);
    const has = (look: Mark[2]) => own.find((mark) => mark[2] === look);
    let piece: ReactNode = text.slice(start, cuts[at + 1]);
    if (has("code")) piece = <code>{piece}</code>;
    if (has("s")) piece = <s>{piece}</s>;
    if (has("em")) piece = <em>{piece}</em>;
    if (has("strong")) piece = <strong>{piece}</strong>;
    const to = has("link")?.[3];
    if (to && LEADS.test(to)) {
      piece = (
        <a href={to} title={to} target="_blank" rel="noopener noreferrer">
          {piece}
        </a>
      );
    }
    return <Fragment key={start}>{piece}</Fragment>;
  });
}
