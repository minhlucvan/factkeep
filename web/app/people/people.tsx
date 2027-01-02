import { useMemo, useRef, useState } from "react";

import type { Members, Role } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Line, Lines } from "../../design/line.tsx";
import { Menu } from "../../design/menu.tsx";
import { Table } from "../../design/table.tsx";
import { Views } from "../../design/views.tsx";
import { isSilent } from "../coming.ts";
import { Page, Waiting } from "../frame/index.tsx";
import { lookOfAgent, LOOKS } from "../looks.ts";
import { pageAddressOf, useHarnessed } from "../harness/index.ts";
import { To } from "../link.tsx";
import { MEMBERS } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { ago, isAgent, MAY, nameOf, ownName, plainTitle, whyOf, wholeTime } from "../words.ts";
import { WITH, withOfList } from "../agents/index.tsx";
import { may, pageOf, useEveryone, type One } from "./everyone.ts";
import { New } from "./new.tsx";
import "./people.css";

const lookOfOne = ({ name, line }: One) => (line ? lookOfAgent(line) : isAgent(name) ? LOOKS.agent : LOOKS.person);

/** Everyone in the space, what they may do here, and what they do now. */
export function People({ isTable }: { isTable: boolean }) {
  const { all, hasAdmin, why } = useEveryone();
  const { me } = useSpace();
  const { link } = useGoing();
  const isManager = me.role === "manage";
  return (
    <Page look={LOOKS.people} title="Members" isWide>
      <div className="coll">
        <Views
          all={[
            { name: "All", sign: "list", isShown: !isTable, ...link("/people") },
            { name: "Table", sign: "table", isShown: isTable, ...link("/people?view=table") },
          ]}
        >
          <New />
        </Views>
      {all && isTable ? (
        <AsTable all={all} hasAdmin={hasAdmin} />
      ) : all ? (
        <Lines label="Members">
          {all.map((one) => (
            <Line
              key={one.name}
              look={lookOfOne(one)}
              name={<bdi>{one.name === me.name ? ownName(one.name) : nameOf(one.name)}</bdi>}
              {...link(pageOf(one.name))}
              beside={isAgent(one.name) ? <AboutAgent one={one} hasAdmin={hasAdmin} /> : <AboutPerson one={one} isMe={one.name === me.name} isManager={isManager} />}
              says={one.line?.job && <span className="w">{one.line.job}</span>}
            />
          ))}
        </Lines>
      ) : (
        <Waiting why={why} />
      )}
        <Computers />
      </div>
    </Page>
  );
}

/** The computers that run agents for a plugin stand on the page that it brings. */
function Computers() {
  const { pages } = useHarnessed();
  return pages.map((page) => (
    <p key={pageAddressOf(page)} className="soft small all-computers">
      <To to={pageAddressOf(page)}>All computers of {page.title}</To>
    </p>
  ));
}

/** What each of them is and may do, below each other, so that one can compare. */
function AsTable({ all, hasAdmin }: { all: readonly One[]; hasAdmin: boolean }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const wayTo = (name: string) => link(pageOf(name));
  return (
    <Table
      name="Members"
      first="Name"
      columns={[
        { id: "kind", name: "Kind", sign: "choice" },
        { id: "now", name: "Now", sign: "clock" },
        { id: "may", name: "May", sign: "text" },
      ]}
      rows={all.map((one) => ({
        id: one.name,
        look: lookOfOne(one),
        name: <bdi>{one.name === me.name ? ownName(one.name) : nameOf(one.name)}</bdi>,
        href: wayTo(one.name).href,
        cells: { kind: <span>{isAgent(one.name) ? <Label tone="teal">Agent</Label> : <Label tone="blue">Person</Label>}</span>, now: <span>{isAgent(one.name) && <Standing one={one} hasAdmin={hasAdmin} />}</span>, may: <span>{may(one)}</span> },
      }))}
      onOpen={(name, event) => wayTo(name).onOpen(event)}
    />
  );
}

function AboutPerson({ one, isMe, isManager }: { one: One; isMe: boolean; isManager: boolean }) {
  return (
    <>
      {isMe && <span className="soft">you</span>}
      {isManager && one.role ? <Right name={one.name} role={one.role} isMe={isMe} /> : <span className="soft">{may(one)}</span>}
    </>
  );
}

function AboutAgent({ one, hasAdmin }: { one: One; hasAdmin: boolean }) {
  // A fresh admin is Built-in only after its first yes, and the list has no setup read: it says what it may do instead.
  const withId = one.line ? withOfList(one.line) : undefined;
  return (
    <>
      <Label tone="teal">Agent</Label>
      <Standing one={one} hasAdmin={hasAdmin} />
      <span className="soft">{(withId && WITH[withId].name) ?? may(one)}</span>
    </>
  );
}

/** How an agent stands now, and what it works on. */
export function Standing({ one: { line, works }, hasAdmin }: { one: One; hasAdmin: boolean }) {
  const { link } = useGoing();
  // An open page does not ask again only because an agent was heard. So what counts is how old it was when the answer came.
  const came = useMemo(() => Date.now(), [line]);
  if (line?.stands === "out") return <Label>Let go</Label>;
  const [work] = works?.works ?? [];
  // What it began it still holds, and nobody knows whether it works.
  if (work && line?.heard_at && line.quiet && !line.seat.runs) {
    return (
      <span className="soft last-heard">
        Last heard {ago(Date.parse(line.heard_at), Date.now())}, in the middle of{" "}
        <a {...own(link(`/t/${work.task.replace(/^sys\/tasks\//, "")}`))}>
          <bdi>{plainTitle(work.title)}</bdi>
        </a>
      </span>
    );
  }
  if (work && works) {
    return (
      <span className="run">
        <i />
        <span>
          Works on{" "}
          <a {...own(link(`/t/${work.task.replace(/^sys\/tasks\//, "")}`))}>
            <bdi>{plainTitle(work.title)}</bdi>
          </a>
          {works.works_total > 1 && ` and ${works.works_total - 1} more`}
        </span>
      </span>
    );
  }
  if (line?.waits && !line.approved) return <Label tone="yellow">Ready to start</Label>;
  if (line?.trial) return <Label tone="yellow">{`On trial, ${line.trial.good} of ${line.trial.results} good`}</Label>;
  if (line?.approved && line.seat.runs) return <span className="soft">works by itself</span>;
  if (line?.approved && !line.seat.window) return hasAdmin ? <span className="soft">admin starts it when needed</span> : <Label tone="yellow">Waits for admin</Label>;
  if (!line?.heard_at) return <Label tone="yellow">Not started yet</Label>;
  const at = Date.parse(line.heard_at);
  if (!line.quiet && !isSilent(line.heard_at, came)) return <span className="soft">Here, nothing to do</span>;
  const when = (
    <time dateTime={line.heard_at} title={wholeTime(at)}>
      {ago(at, Date.now())}
    </time>
  );
  return line.quiet ? <Label tone="yellow">Away since {when}</Label> : <span className="soft">Last here {when}</span>;
}
const own = ({ href, onOpen }: ReturnType<ReturnType<typeof useGoing>["link"]>) => ({ href, onClick: onOpen });

const ROLES = Object.keys(MAY) as Role[];

/** What a person may do. Another choice counts at once, and the sentence about it has the way back. Only about oneself it
 * asks once more: whoever gave this right away cannot take it back. */
export function Right({ name, role, isMe }: { name: string; role: Role; isMe: boolean }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [chosen, setChosen] = useState<Role>();
  const [isSending, setSending] = useState(false);
  const shown = chosen ?? role;
  const own = useRef<HTMLSpanElement>(null);
  /** Both buttons go away now, and the keyboard would go with them. */
  const end = () => {
    own.current?.querySelector("button")?.focus();
    setChosen(undefined);
  };
  /** The way back is pressed later, so it asks first what they may do by then. The news do not tell that. */
  const back = async (from: Role, to: Role) => {
    try {
      const { members } = await space.act<Members>("/v1/members", {}, []);
      if (members.find((one) => one.name === name)?.role === from) return void change(to);
      space.answers.again(MEMBERS);
      tell(`Someone changed meanwhile what ${nameOf(name)} may do. Nothing was undone.`);
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const change = async (next: Role, undo?: Role) => {
    setSending(true);
    try {
      await space.act("/v1/members/role", { name, role: next }, [MEMBERS]);
      // All of the app was drawn for the old right.
      if (isMe) return location.reload();
      say({ says: `${nameOf(name)} now ${MAY[next]}.`, ...(undo && { undo: () => void back(next, undo) }) });
    } catch (error) {
      space.answers.again(MEMBERS);
      tell(whyOf(error));
    }
    setSending(false);
    if (isMe) end();
  };
  return (
    <span ref={own} className="right">
      <Menu
        trigger={<Button kind="quiet" aria-label={`${nameOf(name)} ${MAY[shown]}. Choose what they may do`}>{MAY[shown]}</Button>}
        groups={[{ items: ROLES.map((one) => ({ id: one, name: MAY[one], isChosen: one === shown })) }]}
        onChoose={(id) => {
          const next = id as Role;
          if (isMe) setChosen(next === role ? undefined : next);
          else if (next !== role && !isSending) void change(next, role);
        }}
      />
      {chosen && (
        <>
          <Button kind="main" disabled={isSending} onClick={() => void change(shown)}>
            Change
          </Button>
          <Button kind="quiet" onClick={end}>
            Leave it
          </Button>
        </>
      )}
    </span>
  );
}
