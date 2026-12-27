import { useId, useState, type ReactNode } from "react";

import type { OpenPolicy, Policy, Trust as Answer } from "../../client/shapes.ts";
import { Table, type TableColumn } from "../../design/table.tsx";
import { Label } from "../../design/label.tsx";
import { Tile } from "../../design/tile.tsx";
import { Views } from "../../design/views.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { TRUST } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { daysAgo, large, many, nameOf, wholeTime } from "../words.ts";
import { ALWAYS, approversIn, dayOf, rulesOf, unreadFirst, VIEWS, viewOf, waitsFor } from "./words.ts";
import "./trust.css";

/** What people want from agents here, and what always needs a person. */
export function Trust({ view }: { view: string }) {
  const { value, why } = useAnswer<Answer>(TRUST);
  return (
    <Page look={LOOKS.trust} title="Policies" isWide>
      <div className="tiptap">
        <p className="soft">Policies say what we want.</p>
        {value ? <Parts all={value} view={view} /> : <Waiting why={why} />}
      </div>
    </Page>
  );
}

function Parts({ all: { policies, waiting, more, rules, approvers, unreadable = [] }, view }: { all: Answer; view: string }) {
  return (
    <div className="news trust">
      {waiting.length > 0 && (
        <Part name="Waits for you">
          <ul aria-label="Waits for you">
            {waiting.map((one) => (
              <Open key={one.key} one={one} />
            ))}
          </ul>
        </Part>
      )}
      <Part name="Our policies">
        <p className="soft">Agents get them with their work. No program checks them.</p>
        <Policies all={policies} view={view} />
        {more > 0 && <p className="soft small">{`There ${more === 1 ? "is" : "are"} ${many(more, "more page")} below policies that this page does not show.`}</p>}
        {unreadable.length > 0 && <p className="soft small">{`${unreadable.length} of what belongs here cannot be read.`}</p>}
      </Part>
      <Always rules={rules} approvers={approvers} />
    </div>
  );
}

function Part({ name, children }: { name: string; children: ReactNode }) {
  const title = useId();
  return (
    <section aria-labelledby={title}>
      {/* It is the second level of the page, and the third in the design. */}
      <h3 id={title} aria-level={2}>
        {name}
      </h3>
      {children}
    </section>
  );
}

/** One that waits. All of it can be pressed, and leads to exactly the version that a yes would be to. */
function Open({ one }: { one: OpenPolicy }) {
  const { me } = useSpace();
  const { href, onOpen } = useGoing().link(pageAddress(one.key, one.version));
  const at = Date.parse(one.at);
  return (
    <li>
      <Tile look={lookOf(one.key, one.look ?? {})} />
      <b>
        <a href={href} onClick={onOpen}>
          <bdi>{one.title}</bdi>
        </a>
      </b>
      <span className="x">
        <bdi>{waitsFor(one, me.name)}</bdi>
      </span>
      <span className="soft r" title={wholeTime(at)}>
        {daysAgo(at, Date.now())}
      </span>
    </li>
  );
}

function Policies({ all, view }: { all: readonly Policy[]; view: string }) {
  const { link } = useGoing();
  const shown = viewOf(all, view);
  if (!all.length) return <p>There are none yet. A page below policies becomes one with the yes of a person.</p>;
  // Its newest version can still wait for a yes. This leads to the one that holds.
  const wayTo = ({ key, version, newer_waits: waits }: Policy) => link(pageAddress(key, waits ? version : undefined));
  const begins: TableColumn[] = shown.id ? [{ id: "begins", name: "From", sign: "calendar" }] : [];
  return (
    <div className="coll">
      <Views all={VIEWS.map(({ id, name }) => ({ name, sign: "table" as const, isShown: id === shown.id, ...link(id ? `/trust?view=${id}` : "/trust", "beside") }))} />
      {shown.list.length ? (
        <Table
          name={`Policies: ${shown.name}`}
          first="Name"
          columns={[{ id: "for", name: "For", sign: "choice" }, ...begins, { id: "until", name: "Until", sign: "calendar" }, { id: "by", name: "Approved by", sign: "person" }]}
          rows={shown.list.map((one) => ({
            id: one.key,
            look: lookOf(one.key, one.look ?? {}),
            name: <bdi>{one.title}</bdi>,
            href: wayTo(one).href,
            cells: {
              for: <span>{one.only_for.length ? one.only_for.map((word) => <Label key={word}>{word}</Label>) : <Label>Everyone</Label>}</span>,
              // A day that nobody can read has to be seen in each view, also where the column is not there.
              begins: <span>{dayOf(one, "first")}</span>,
              until: <span>{[dayOf(one, "last"), shown.id ? "" : unreadFirst(one)].filter(Boolean).join(". ")}</span>,
              by: <span title={wholeTime(Date.parse(one.approved_at))}>{one.approved_by !== undefined && <bdi>{nameOf(one.approved_by)}</bdi>}</span>,
            },
          }))}
          onOpen={(key, event) => {
            const one = shown.list.find((policy) => policy.key === key);
            if (one) wayTo(one).onOpen(event);
          }}
        />
      ) : (
        <p className="soft">{shown.none}</p>
      )}
    </div>
  );
}

/** What no space can change. The list comes from the server, which holds these rules. */
function Always({ rules, approvers }: Pick<Answer, "rules" | "approvers">) {
  const [isShown, setShown] = useState(false);
  const list = useId();
  return (
    <Part name="What always needs a person">
      <p>
        {large(ALWAYS)}.{" "}
        <button type="button" className="more" aria-expanded={isShown} aria-controls={list} onClick={() => setShown(!isShown)}>
          {isShown ? "Show less" : "Show all"}
        </button>
      </p>
      <div id={list} hidden={!isShown}>
        {rulesOf(rules).map(({ about, look, name, says, lines }) => (
          <details key={about} className="always">
            <summary>
              <Tile look={look} />
              <b>{name}</b> <span className="x">{says}</span>
            </summary>
            <ul>
              {lines.map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
          </details>
        ))}
        <p className="soft">{approversIn(approvers)} What may run on a computer is decided there, by the person whose computer it is.</p>
      </div>
    </Part>
  );
}
