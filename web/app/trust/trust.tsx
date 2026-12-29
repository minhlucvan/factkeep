import { useId, useState } from "react";

import type { MandateList, OpenPolicy, Policy, Trust as Answer } from "../../client/shapes.ts";
import { Table, type TableColumn } from "../../design/table.tsx";
import { Label } from "../../design/label.tsx";
import { Tile } from "../../design/tile.tsx";
import { Views } from "../../design/views.tsx";
import { Page, Star, Waiting } from "../frame/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { folderAddress, MANDATES, TRUST } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { daysAgo, large, many, nameOf, wholeTime } from "../words.ts";
import { Bar, Chosen } from "./bar.tsx";
import { MandatesMenu, Tree, WaitingMandate, WithoutAsking } from "./mandates.tsx";
import { Part } from "./part.tsx";
import { Saying } from "./saying.tsx";
import { addressOf, ALWAYS, approversIn, dayOf, fitting, rulesOf, unreadFirst, VIEWS, viewOf, waitsFor, wantedIn, type Wanted } from "./words.ts";
import "./trust.css";

/** The page of the policies, and the one of the mandates. Both are told by the same answer. */
export function Trust({ query }: { query: URLSearchParams }) {
  return query.has("new") ? <Saying /> : query.has("mandates") ? <Mandates /> : <AllPolicies query={query} />;
}

/** What people want from agents here. */
function AllPolicies({ query }: { query: URLSearchParams }) {
  const { value, why } = useAnswer<Answer>(TRUST);
  return (
    <Page look={LOOKS.trust} title="Policies" tools={<Star key="policies" place="policies" none="There is no policy yet. This page can be kept at hand as soon as there is one." />}>
      <div className="tiptap">
        <p className="soft">What we want. Agents get these with their work. No program checks them.</p>
        {value ? <PolicyParts all={value} wanted={wantedIn(query)} /> : <Waiting why={why} />}
      </div>
    </Page>
  );
}

/** What agents may do without asking, and what always needs a person. */
function Mandates() {
  const { value, why } = useAnswer<Answer>(TRUST);
  const { value: list, why: whyNoList } = useAnswer<MandateList>(MANDATES);
  const { me } = useSpace();
  const mandates = list?.mandates ?? [];
  const suggested = me.role === "approve" || me.role === "manage" ? mandates.filter((one) => one.waits !== undefined) : [];
  return (
    <Page look={LOOKS.mandates} title="Mandates" tools={<><Star key="mandates" place="mandates" none="There is no mandate yet. This page can be kept at hand as soon as there is one." /><MandatesMenu all={mandates} /></>}>
      <div className="tiptap">
        <p className="soft">What agents may do without asking. Each one is a page, and can hold smaller ones.</p>
        <div className="news trust">
          {suggested.length > 0 && (
            <Part name="Waits for you">
              <Tree name="Waits for you" all={suggested}>
                {(one, inner) => <WaitingMandate key={one.mandate} one={one} inner={inner} />}
              </Tree>
            </Part>
          )}
          <WithoutAsking all={list && mandates} why={whyNoList} />
          {value ? <Always rules={value.rules} approvers={value.approvers} /> : <Waiting why={why} />}
        </div>
      </div>
    </Page>
  );
}

function PolicyParts({ all: { policies, waiting, more, unreadable = [] }, wanted }: { all: Answer; wanted: Wanted }) {
  // Such as one that a person refused, or that waits for somebody else. Nothing at the side leads there.
  const rest = useGoing().link(folderAddress("policies"));
  return (
    <div className="news trust">
      {waiting.length > 0 && (
        <Part name="Waits for you">
          <ul aria-label="Policies that wait for you">
            {waiting.map((one) => (
              <Open key={one.key} one={one} />
            ))}
          </ul>
        </Part>
      )}
      <section aria-label="Policies">
        <Policies all={policies} wanted={wanted} />
        {more > 0 && (
          <p className="soft small">
            <a href={rest.href} onClick={rest.onOpen}>{`${many(more, "more page")} in policies`}</a>
          </p>
        )}
        {unreadable.length > 0 && <p className="soft small">{`${unreadable.length} of what belongs here cannot be read.`}</p>}
      </section>
    </div>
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

function Policies({ all, wanted }: { all: readonly Policy[]; wanted: Wanted }) {
  const { link } = useGoing();
  const shown = viewOf(all, wanted.view);
  const list = fitting(shown.list, wanted);
  const none = !all.length ? "No policies yet. Write what you want in your own words, and it counts once a person says yes." : shown.list.length ? "No policy fits this choice." : shown.none;
  // Its newest version can still wait for a yes. This leads to the one that holds.
  const wayTo = ({ key, version, newer_waits: waits }: Policy) => link(pageAddress(key, waits ? version : undefined));
  const begins: TableColumn[] = shown.id ? [{ id: "begins", name: "From", sign: "calendar" }] : [];
  return (
    <div className="coll">
      <Views all={VIEWS.map(({ id, name }) => ({ name, sign: "table" as const, isShown: id === shown.id, ...link(addressOf({ ...wanted, view: id }), "beside") }))}>
        <Bar all={all} wanted={wanted} />
      </Views>
      <Chosen wanted={wanted} />
      {list.length ? (
        <Table
          name={`Policies: ${shown.name}`}
          first="Name"
          sign="text"
          columns={[{ id: "for", name: "For", sign: "choice" }, ...begins, { id: "until", name: "Until", sign: "calendar" }, { id: "by", name: "Approved by", sign: "person" }]}
          rows={list.map((one) => ({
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
            const one = list.find((policy) => policy.key === key);
            if (one) wayTo(one).onOpen(event);
          }}
        />
      ) : (
        <p className="soft">{none}</p>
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
