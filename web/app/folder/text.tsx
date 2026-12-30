import { Fragment, useState, type MouseEvent, type ReactNode } from "react";

import { isNote } from "../../client/plain.ts";
import type { Doc, LeadsTo, NewValue } from "../../client/shapes.ts";
import { Menu } from "../../design/menu.tsx";
import { HiddenNotes } from "../../design/notes.tsx";
import { Sign } from "../../design/signs.tsx";
import { isColor } from "../../design/tile.tsx";
import { addressOf } from "../frame/index.tsx";
import { useGoing } from "../using.tsx";
import { calledBox } from "../words.ts";
import { held } from "./asked.ts";
import { isFileLine } from "../file-line.ts";
import { noteOn, wordsOfItem, type SeenNotes } from "../handed.ts";
import { toldOf } from "../moved.ts";
import { isReadLine, stepItems, stepsNamed, toStep } from "../plans.ts";
import { partIn, SHOWS, type PartOf } from "./shown.ts";

/** Draws a part that shows other pages. Without it only its title stands there, such as where two versions are compared. */
export type DrawPart = (part: PartOf) => ReactNode;
type Link = (to: string) => { href: string; onOpen: (event: MouseEvent) => void };
type Leads = { links: Readonly<Record<string, LeadsTo>>; link: Link; opensAll?: boolean; showsNotes?: boolean; drawPart?: DrawPart | undefined; values?: readonly NewValue[] | undefined; steps?: readonly string[] | undefined; notes?: ReadonlyMap<Doc, readonly string[]> | undefined; seen?: SeenNotes | undefined };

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

/** The text of a page to read. The editor takes its place (task 2.6). With `opensAll` no part is closed at first. `steps`
 * are the titles of the steps, if it is a plan, and `beside` what there is to know about each. */
export function Text({ parts, links, values, steps, beside, seen, opensAll = false, drawPart }: { seen?: SeenNotes | undefined; parts: readonly Doc[]; steps?: Leads["steps"]; beside?: readonly (readonly string[])[] | undefined; links: Leads["links"]; values?: readonly NewValue[] | undefined; opensAll?: boolean; drawPart?: DrawPart }) {
  const { link } = useGoing();
  const [chosen, setChosen] = useState<boolean>();
  const count = notesIn(parts);
  const items = beside?.length ? stepItems(parts) : [];
  const notes = items.length && items.length === beside?.length ? new Map(items.map((one, at) => [one, beside[at] ?? []])) : undefined;
  // Whoever is asked for a yes sees them at once.
  const isShown = chosen ?? opensAll;
  return (
    <>
      {count > 0 && <HiddenNotes count={count} isShown={isShown} onTurn={() => setChosen(!isShown)} />}
      <Drawn parts={parts} links={links} link={link} values={values} steps={steps} notes={notes} seen={seen} opensAll={opensAll} showsNotes={isShown} drawPart={drawPart} />
    </>
  );
}

/** Whatever someone wrote only ever becomes words. */
export function Drawn({ parts, ...leads }: { parts: readonly Doc[] } & Leads) {
  return (
    <div className="page-text" data-text="">
      <Parts all={parts} {...leads} />
    </div>
  );
}

const isHidden = (one: Doc): boolean => (one.type === "asIs" || one.type === "asIsWords") && isNote(writtenIn(one));
/** How many notes only agents read. */
export const notesIn = (parts: readonly Doc[]): number => parts.reduce((sum, one) => sum + (isHidden(one) ? 1 : notesIn(one.content ?? [])), 0);

const Parts = ({ all = [], ...leads }: { all?: readonly Doc[] | undefined } & Leads) => all.map((one, at) => <Part key={at} one={one} {...leads} />);

const groundOf = ({ tone }: Record<string, unknown>): string | undefined => (typeof tone === "string" && isColor(tone) ? `tone-${tone}` : undefined);
const writtenIn = ({ attrs }: Doc): string => String(attrs?.["text"] ?? "");

function Part({ one, ...leads }: { one: Doc } & Leads) {
  const { type, attrs = {}, content } = one;
  const inside = <Parts all={content} {...leads} />;
  const words = <Line all={content} {...leads} />;
  switch (type) {
    case "paragraph":
      if (leads.steps && isReadLine(saidIn(one))) return <p className="read-line">{content?.every(({ type, marks }) => type === "text" && !marks?.length) ? <ToSteps line={saidIn(one)} steps={leads.steps} /> : words}</p>;
      return <p className={isFileLine(one) ? "file-line" : undefined}>{words}</p>;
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
        <details className={groundOf(attrs)} key={String(leads.showsNotes)} open={leads.opensAll === true || attrs["fold"] === "open" || (leads.showsNotes === true && notesIn(below) > 0)}>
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
    case "part": {
      const part = partIn(one);
      return part ? <div data-part={part.show}>{leads.drawPart?.(part) ?? <PartName part={part} />}</div> : null;
    }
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
      if (typeof done !== "boolean") return <li>{inside}{!!leads.notes?.get(one)?.length && <p className="beside-step">{leads.notes.get(one)!.join(" ")}</p>}</li>;
      const note = leads.seen && noteOn(wordsOfItem(one), leads.seen);
      const [first, ...below] = content ?? [];
      return (
        <li className="to-do">
          <input type="checkbox" checked={done} disabled readOnly aria-label={done ? "Done" : "Not done"} />
          <div>
            {first && <Part one={first} {...leads} />}
            {note && <p className={note.isBad ? "seen bad" : "seen"}>{note.words}</p>}
            <Parts all={below} {...leads} />
          </div>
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
      return isHidden(one) && !leads.showsNotes ? null : <pre className="as-is">{writtenIn(one)}</pre>;
    default:
      return <div>{content ? inside : writtenIn(one)}</div>;
  }
}

const saidIn = ({ text = "", content = [] }: Doc): string => text + content.map(saidIn).join("");
/** A line of a plan that names steps. Each name leads there. */
function ToSteps({ line, steps }: { line: string; steps: readonly string[] }) {
  const named = stepsNamed(line, steps);
  return (
    <>
      {named.map(({ from, to, step }, at) => (
        <Fragment key={from}>
          {line.slice(named[at - 1]?.to ?? 0, from)}
          <button type="button" className="to-step" onClick={({ currentTarget }) => toStep(currentTarget, steps[step]!)}>
            {line.slice(from, to)}
          </button>
        </Fragment>
      ))}
      {line.slice(named.at(-1)?.to ?? 0)}
    </>
  );
}

/** What a page sets on a view stands there too, or nobody would see in two versions that a limit is another one. */
const PartName = ({ part: { show, title, set = {} } }: { part: PartOf }) => (
  <p className="part-name">
    <Sign name={SHOWS[show].sign} />
    <bdi>{title}</bdi>
    {Object.entries(set).map(([name, value]) => <span key={name} className="soft"><bdi>{` ${name}: ${value}`}</bdi></span>)}
  </p>
);

function Line({ all = [], ...leads }: { all?: readonly Doc[] | undefined } & Leads) {
  return all.map((word, at) => <Fragment key={at}>{drawn(word, leads)}</Fragment>);
}

/** Only these lead out of the app. */
export const OUTSIDE = /^(https?:\/\/|mailto:)/i;

function drawn(word: Doc, leads: Leads): ReactNode {
  if (word.type === "wrap") return " ";
  if (word.type === "hardBreak") return <br />;
  if (isHidden(word) && !leads.showsNotes) return null;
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
  const value = marks.find(({ type }) => type === "value");
  if (!value) return shown;
  const moved = leads.values?.find(({ cite }) => cite === value.attrs?.["cite"]);
  if (!moved) return <span className="fact">{shown}</span>;
  // A link cannot hold a button.
  if (marks.some(({ type }) => type === "link")) return <>{shown} <Moved value={moved} link={leads.link}>changed</Moved></>;
  return <Moved value={moved} link={leads.link}>{shown}</Moved>;
}

/** A value of another page that moved. A press says what it was. */
function Moved({ value, link, children }: { value: NewValue; link: Link; children: ReactNode }) {
  const { of, was, open } = toldOf(value, Date.now());
  const { href, onOpen } = link(addressOf(value.key, { opens: true }));
  return <Menu trigger={<button type="button" className="fact new" title={`${of}. ${was}`}>{children}</button>} groups={[{ name: of, items: [] }, { name: was, items: [{ id: "open", name: open, sign: "doc", href }] }]} onChoose={(_, event) => onOpen(event)} />;
}

/** Where a link leads: to its page, or to all pages that have its name. */
export function whereTo(known: LeadsTo): string | undefined {
  if (known.to !== null) return addressOf(known.to, known) + (known.heading ? `#${encodeURIComponent(known.heading)}` : "");
  return known.many && known.name ? `/pages?${new URLSearchParams({ find: known.name })}` : undefined;
}

function leading(href: string, words: ReactNode, { links, link }: Leads, looks?: "men"): ReactNode {
  if (OUTSIDE.test(href)) {
    return (
      <a href={href} title={href} target="_blank" rel="noopener noreferrer">
        {words}
      </a>
    );
  }
  const known = held(links, href);
  if (!known) return <span title={href}>{words}</span>;
  const pages = known.to === null ? (known.one_of ?? []) : [];
  if (pages.length) {
    // One of them left the address that another one has now, so a person says which one is meant.
    const items = pages.map(({ key, title, opens }) => ({ id: key, name: title, says: key, sign: "doc" as const, href: link(addressOf(key, { opens })).href }));
    const choose = (id: string, event: MouseEvent) => link(addressOf(id, pages.find(({ key }) => key === id)!)).onOpen(event);
    return <Menu trigger={<button type="button" className="men">{words}</button>} groups={[{ name: "Which page is meant?", items }]} onChoose={choose} />;
  }
  const way = whereTo(known);
  if (way === undefined) return <span className="soft">{words} (no page yet)</span>;
  const { href: to, onOpen } = link(way);
  return (
    <a className={looks} href={to} title={known.to === null ? "Several pages have this name. Choose one" : known.title} onClick={onOpen}>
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
    return <Fragment key={at}>{leading(piece, called, leads, "men")}</Fragment>;
  });
}
