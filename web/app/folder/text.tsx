import { Fragment, type MouseEvent, type ReactNode } from "react";

import type { Doc, LeadsTo } from "../../client/shapes.ts";
import { isColor } from "../../design/tile.tsx";
import { addressOf } from "../frame/index.tsx";
import { useGoing } from "../using.tsx";
import { calledBox, many } from "../words.ts";
import { held } from "./asked.ts";

type Link = (to: string) => { href: string; onOpen: (event: MouseEvent) => void };
type Leads = { links: Readonly<Record<string, LeadsTo>>; link: Link; opensAll?: boolean };

const same = (text: string): string => text.replace(/\s+/g, " ").trim();

/** What a person reads of a text. Its properties are left out, and so is a first heading that only says the title again. */
export function partsOf(doc: Doc, title: string): readonly Doc[] {
  const [first, ...rest] = (doc.content ?? []).filter(({ type }) => type !== "front");
  if (!first) return [];
  const words = first.type === "heading" ? (first.content ?? []) : [];
  // What is more than words, such as a link, is said nowhere else.
  const isOnly = words.length > 0 && words.every(({ type, marks }) => type === "text" && !marks?.some((mark) => ["link", "value"].includes(mark.type)));
  return isOnly && same(words.map(({ text }) => text).join("")) === same(title) ? rest : [first, ...rest];
}

/** An empty line is a part too, and says nothing. */
export const hasWords = (parts: readonly Doc[]): boolean => parts.some(({ type, content }) => type !== "paragraph" || !!content?.length);

/** The text of a page to read. The editor takes its place (task 2.6). With `opensAll` no part is closed at first. */
export function Text({ parts, links, opensAll = false }: { parts: readonly Doc[]; links: Leads["links"]; opensAll?: boolean }) {
  const { link } = useGoing();
  return <Drawn parts={parts} links={links} link={link} opensAll={opensAll} />;
}

/** Whatever someone wrote only ever becomes words. */
export function Drawn({ parts, ...leads }: { parts: readonly Doc[] } & Leads) {
  return (
    <div className="page-text">
      <Parts all={parts} {...leads} />
    </div>
  );
}

const Parts = ({ all = [], ...leads }: { all?: readonly Doc[] | undefined } & Leads) => all.map((one, at) => <Part key={at} one={one} {...leads} />);

const groundOf = ({ tone }: Record<string, unknown>): string | undefined => (typeof tone === "string" && isColor(tone) ? `tone-${tone}` : undefined);
const writtenIn = ({ attrs }: Doc): string => String(attrs?.["text"] ?? "");

function Part({ one, ...leads }: { one: Doc } & Leads) {
  const { type, attrs = {}, content } = one;
  const inside = <Parts all={content} {...leads} />;
  const words = <Line all={content} {...leads} />;
  switch (type) {
    case "paragraph":
      return <p>{words}</p>;
    case "heading": {
      const level = Number(attrs["level"]) || 1;
      const Heading = `h${Math.min(level + 1, 6)}` as "h2";
      return <Heading>{words}</Heading>;
    }
    case "blockquote":
      return <blockquote>{inside}</blockquote>;
    case "callout":
      return (
        <div className={["callout", groundOf(attrs)].filter(Boolean).join(" ")} role="note" aria-label={calledBox(String(attrs["word"]))}>
          {inside}
        </div>
      );
    case "toggle": {
      const [title, ...below] = content ?? [];
      return (
        <details className={groundOf(attrs)} open={leads.opensAll === true || attrs["fold"] === "open"}>
          <summary>
            <Line all={title?.content} {...leads} />
          </summary>
          <Parts all={below} {...leads} />
        </details>
      );
    }
    case "boxTitle":
      return (
        <p>
          <b>{words}</b>
        </p>
      );
    case "horizontalRule":
      return <hr />;
    case "codeBlock":
      return (
        <pre tabIndex={0}>
          <code>{content?.map(({ text }) => text).join("")}</code>
        </pre>
      );
    case "bulletList":
      return <ul>{inside}</ul>;
    case "orderedList":
      return <ol start={Number(attrs["start"] ?? 1)}>{inside}</ol>;
    case "listItem": {
      const { done } = attrs;
      if (typeof done !== "boolean") return <li>{inside}</li>;
      return (
        <li className="to-do">
          <input type="checkbox" checked={done} disabled readOnly aria-label={done ? "Done" : "Not done"} />
          <div>{inside}</div>
        </li>
      );
    }
    case "table":
      return (
        <div className="page-table" role="region" aria-label="Table" tabIndex={0}>
          <table>
            <tbody>{inside}</tbody>
          </table>
        </div>
      );
    case "tableRow":
      return <tr>{inside}</tr>;
    case "tableHeader":
      return <th>{inside}</th>;
    case "tableCell":
      return <td>{inside}</td>;
    case "asIs":
      return isNote(writtenIn(one)) ? <Note text={writtenIn(one)} /> : <pre className="as-is">{writtenIn(one)}</pre>;
    default:
      return <div>{content ? inside : writtenIn(one)}</div>;
  }
}

const isNote = (text: string): boolean => /^(\s*<!--(?:(?!-->)[^])*-->)+\s*$/.test(text);

/** Nobody sees such a note in another program, but every agent reads it. So a person sees it here. */
const Note = ({ text }: { text: string }) => (
  <p className="soft small">
    Agents read this note: <bdi>{text}</bdi>
  </p>
);

function Line({ all = [], ...leads }: { all?: readonly Doc[] | undefined } & Leads) {
  return all.map((word, at) => <Fragment key={at}>{drawn(word, leads)}</Fragment>);
}

/** Only these lead out of the app. */
const OUTSIDE = /^(https?:\/\/|mailto:)/i;

function drawn(word: Doc, leads: Leads): ReactNode {
  if (word.type === "wrap") return " ";
  if (word.type === "hardBreak") return <br />;
  if (word.type === "asIsWords") return <span className="as-is">{writtenIn(word)}</span>;
  const marks = word.marks ?? [];
  const text = word.text ?? "";
  let shown: ReactNode = marks.some(({ type }) => type === "code" || type === "link") ? text : withLinks(text, leads);
  for (const { type, attrs } of marks) {
    if (type === "bold") shown = <strong>{shown}</strong>;
    if (type === "italic") shown = <em>{shown}</em>;
    if (type === "strike") shown = <s>{shown}</s>;
    if (type === "code") shown = <code>{shown}</code>;
    if (type === "link") shown = leading(String(attrs?.["href"] ?? ""), shown, leads);
  }
  return shown;
}

function leading(href: string, words: ReactNode, { links, link }: Leads): ReactNode {
  if (OUTSIDE.test(href)) {
    return (
      <a href={href} title={href} target="_blank" rel="noopener noreferrer">
        {words}
      </a>
    );
  }
  const known = held(links, href);
  if (!known) return <span title={href}>{words}</span>;
  if (known.to === null) {
    return (
      <span className="soft">
        {words} ({known.many ? `${many(known.many, "page")} have this name` : "no page yet"})
      </span>
    );
  }
  const { href: to, onOpen } = link(addressOf(known.to, known) + (known.heading ? `#${encodeURIComponent(known.heading)}` : ""));
  return (
    <a href={to} title={known.title} onClick={onOpen}>
      {words}
    </a>
  );
}

/** Words with the links that are written as `[[Name|words]]`. The server looks for the same, in `links.rs`. */
function withLinks(text: string, leads: Leads): ReactNode {
  return text.split(/(!?\[\[[^[\]]+\]\])/).map((piece, at) => {
    const inner = /^\[\[(.+)\]\]$/s.exec(piece)?.[1];
    if (at % 2 === 0 || inner === undefined || !held(leads.links, piece)) return piece;
    const [name = "", ...words] = inner.split("|");
    const called = words.join("|").trim() || name.trim().replace(/^#/, "").replaceAll("#", " › ");
    return <Fragment key={at}>{leading(piece, called, leads)}</Fragment>;
  });
}
