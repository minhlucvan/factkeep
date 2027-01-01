//! The side panels of a canvas: anchored comments and threads, pending proposals, the Activity drawer, and Give work.
//! There is no composer, message list or chat here: comments, threads, tasks and proposals are the record.

import { useState } from "react";

import type { Agents, PlaceIn, Thread, Threads } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { When } from "../link.tsx";
import { AGENTS, AT_WORK, TODAY, allOf, pageOf, reviewOf, touchedBy } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { useWhom } from "../whom.ts";
import { isAgent, nameOf, whyOf } from "../words.ts";

export const proposalsQuestion = (canvas: string): string => "/v1/canvas/proposals?" + new URLSearchParams({ canvas }).toString();
export const activityQuestion = (canvas: string): string => "/v1/canvas/activity?" + new URLSearchParams({ canvas }).toString();
export const threadsQuestion = (page: string, resolved = false): string => "/v1/page/threads?" + new URLSearchParams({ page, ...(resolved ? { resolved: "true" } : {}) }).toString();

/** A name in the words begins behind a space or a bracket, so an address of mail names nobody. */
const NAMES = /(?<![\p{L}\p{N}_@.-])@([\p{L}\p{N}_-]+)/gu;
const isCalled = (key: string, word: string): boolean => (key.split("/").at(-1) ?? "").toLowerCase() === word.toLowerCase();
/** Whom the words name. A person wins over an agent with the same last word. */
const mentionsIn = (words: string, who: readonly string[]): string[] => {
    const people = [...who].sort((one, other) => Number(isAgent(one)) - Number(isAgent(other)));
    return [...new Set([...words.matchAll(NAMES)].flatMap(([, word = ""]) => people.find((key) => isCalled(key, word)) ?? []))];
};

/** Where a task opens. */
const taskPath = (key: string): string => "/t/" + (key.startsWith("sys/tasks/") ? key.slice("sys/tasks/".length) : key);

type Proposal = {
    key: string;
    version: number;
    proposal: {
        canvas: string;
        base: number;
        operations: { op?: string; id?: string; element?: { id?: string } }[];
        author: string;
        status: string;
        decision?: { act: string; by: string; at: string } | null;
    };
};
type Proposals = { canvas: string; proposals: Proposal[] };
type TaskLine = { key: string; title?: string; stage?: string; held_by?: string; version?: number };
type Entry = { kind: string; key: string; version: number; at: string; by: string; text?: string; element?: string; thread?: string };
type ActivityAgent = {
    agent: string;
    harness: boolean;
    halted?: { by: string; at: string; why?: string; arrived: boolean; off?: boolean };
    work?: { runs: boolean; at?: string; told_at?: string; steps?: { id: string; what: string; is: string }[] };
};
type Activity = {
    canvas: string;
    version: number;
    title: string;
    proposals: Proposal[];
    tasks: TaskLine[];
    agents: ActivityAgent[];
    entries: Entry[];
    more: boolean;
};

const touchesFor = (page: string, version?: number): string[] => {
    const touches = [...touchedBy(page), reviewOf(page), pageOf(page), TODAY, AGENTS, AT_WORK, threadsQuestion(page), threadsQuestion(page, true), proposalsQuestion(page), activityQuestion(page)];
    if (version !== undefined) touches.push(reviewOf(page, version), allOf(page, version));
    return touches;
};

const aboutThread = (one: Thread): string => {
    const at = one.at as PlaceIn | undefined;
    if (!at) return "The whole canvas";
    if ("element" in at) return "On element " + at.element;
    if ("passage" in at) return "On the words: " + at.passage.quote;
    return "On a cell of the table";
};

function ReplyBox({ thread, speaks, who, onSend }: { thread: string; speaks: boolean; who: readonly string[]; onSend: (thread: string, text: string, mentions: string[]) => Promise<boolean> }) {
    const [text, setText] = useState("");
    const [busy, setBusy] = useState(false);
    if (!speaks) return null;
    return (
        <form
            className="canvas-thread-reply"
            onSubmit={(event) => {
                event.preventDefault();
                if (!text.trim() || busy) return;
                setBusy(true);
                void onSend(thread, text.trim(), mentionsIn(text, who)).then((done) => {
                    if (done) setText("");
                    setBusy(false);
                });
            }}
        >
            <label className="canvas-field">
                <span>Reply to the thread</span>
                <textarea rows={2} maxLength={10000} value={text} placeholder="Reply, or use @name to name a person or an agent" onChange={(event) => setText(event.target.value)} />
            </label>
            <Button kind="line" isSubmit disabled={!text.trim() || busy}>{busy ? "Sending..." : "Reply"}</Button>
        </form>
    );
}

function ThreadCard({ one, speaks, who, selected, onPick, onReply, onTurn }: { one: Thread; speaks: boolean; who: readonly string[]; selected: string | undefined; onPick: (id: string) => void; onReply: (thread: string, text: string, mentions: string[]) => Promise<boolean>; onTurn: (thread: string, open: boolean) => Promise<boolean> }) {
    const element = one.at && "element" in one.at ? one.at.element : undefined;
    return (
        <article className="canvas-thread" aria-label={"Thread " + aboutThread(one)}>
            <p className="canvas-thread-place">
                {element ? (
                    <button type="button" className="lk" onClick={() => onPick(element)}>{selected === element ? "Selected: " : ""}{aboutThread(one)}</button>
                ) : (
                    aboutThread(one)
                )}
                <span className="soft small"> - version {one.about}</span>
            </p>
            {one.said.map((line) => (
                <div key={line.key} className="canvas-said">
                    <b>{nameOf(line.by)}</b> <span className="soft small"><When at={line.at} />{line.is_answer ? " - answer" : ""}</span>
                    <p>{line.text}</p>
                </div>
            ))}
            {(one.asked ?? []).map((asked) => (
                <p key={asked.question} className="soft small">Asked {nameOf(asked.agent)}: {asked.stage}</p>
            ))}
            {one.resolved && <p className="soft small">Resolved by {nameOf(one.resolved.by)}. </p>}
            {speaks && one.may_resolve && (
                <Button kind="line" onClick={() => void onTurn(one.thread, one.resolved !== undefined)}>{one.resolved ? "Open again" : "Resolve"}</Button>
            )}
            {one.resolved ? null : <ReplyBox thread={one.thread} speaks={speaks} who={who} onSend={onReply} />}
        </article>
    );
}

/** Comments on the canvas: anchored to a selected element, a frame, or the whole canvas. */
export function ThreadsPanel({ page, version, speaks, selected, onPick }: { page: string; version: number; speaks: boolean; selected?: string; onPick: (id: string) => void }) {
    const space = useSpace();
    const { say, tell } = useTelling();
    const { people } = useWhom(speaks);
    const { value: agents } = useAnswer<Agents>(speaks ? AGENTS : null);
    const open = useAnswer<Threads>(threadsQuestion(page));
    const resolved = useAnswer<Threads>(threadsQuestion(page, true));
    const [text, setText] = useState("");
    const [busy, setBusy] = useState(false);
    const who = [...new Set([...people, ...((agents?.agents ?? []).map((one) => one.agent))])].filter((name) => name !== space.me.name);
    const touches = touchesFor(page, version);
    const begin = async (): Promise<void> => {
        if (!text.trim() || busy) return;
        setBusy(true);
        try {
            const mentions = mentionsIn(text, who);
            await space.act("/v1/do/thread.begin", { key: page, saw: version, text: text.trim(), ...(selected ? { at: { element: selected } } : {}), ...(mentions.length ? { mentions } : {}) }, touches);
            setText("");
            say({ says: selected ? "The comment is on the element." : "The comment is on the canvas." });
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(false);
        }
    };
    const reply = async (thread: string, words: string, mentions: string[]): Promise<boolean> => {
        try {
            await space.act("/v1/do/thread.reply", { thread, text: words, ...(mentions.length ? { mentions } : {}) }, touches);
            return true;
        } catch (error) {
            tell(whyOf(error));
            return false;
        }
    };
    const turn = async (thread: string, openIt: boolean): Promise<boolean> => {
        try {
            await space.act(openIt ? "/v1/do/thread.open_again" : "/v1/do/thread.resolve", { thread }, touches);
            say({ says: openIt ? "The thread is open again." : "The thread is resolved." });
            return true;
        } catch (error) {
            tell(whyOf(error));
            return false;
        }
    };
    const opens = open.value?.threads ?? [];
    const over = resolved.value?.threads ?? [];
    return (
        <section className="canvas-panel" aria-label="Comments and threads">
            <h2>Comments</h2>
            <p className="soft small">Comments are threads. Use @name to name a person; naming an agent asks it a question. This is not a chat.</p>
            {speaks && (
                <form
                    className="canvas-comment"
                    onSubmit={(event) => {
                        event.preventDefault();
                        void begin();
                    }}
                >
                    <label className="canvas-field">
                        <span>{selected ? "Comment on element " + selected : "Comment on the whole canvas"}</span>
                        <textarea rows={2} maxLength={10000} value={text} placeholder={selected ? "What about this element?" : "What about the canvas?"} onChange={(event) => setText(event.target.value)} />
                    </label>
                    <Button kind="line" isSubmit disabled={!text.trim() || busy}>{busy ? "Sending..." : selected ? "Comment on this element" : "Comment on the canvas"}</Button>
                </form>
            )}
            {opens.length === 0 && over.length === 0 && <p className="soft">No comments yet.</p>}
            {opens.map((one) => <ThreadCard key={one.thread} one={one} speaks={speaks} who={who} selected={selected} onPick={onPick} onReply={reply} onTurn={turn} />)}
            {over.length > 0 && (
                <details>
                    <summary>{over.length} resolved</summary>
                    {over.map((one) => <ThreadCard key={one.thread} one={one} speaks={speaks} who={who} selected={selected} onPick={onPick} onReply={reply} onTurn={turn} />)}
                </details>
            )}
        </section>
    );
}

function operationWords(one: Proposal): string {
    const ops = one.proposal.operations;
    const names = ops.map((op) => op.op === "set_text" ? "set_text " + (op.id ?? "") : op.op === "remove" ? "remove " + (op.id ?? "") : op.op === "move" ? "move " + (op.id ?? "") : op.op === "add" ? "add " + (op.element?.id ?? "") : (op.op ?? "change"));
    return names.length <= 3 ? names.join(", ") : names.slice(0, 3).join(", ") + " and " + (names.length - 3) + " more";
}

/** Pending and decided proposals. Only a person who may work accepts or rejects; an agent never does. */
export function ProposalsPanel({ page, version, onAccepted }: { page: string; version: number; onAccepted?: () => void }) {
    const space = useSpace();
    const { say, tell } = useTelling();
    const { value: found, why } = useAnswer<Proposals>(proposalsQuestion(page));
    const [busy, setBusy] = useState<string | undefined>();
    const mayDecide = space.me.role !== "read";
    const touches = touchesFor(page, version);
    const decide = async (one: Proposal, act: "accept" | "reject"): Promise<void> => {
        if (busy) return;
        setBusy(one.key);
        try {
            await space.act("/v1/do/canvas." + act, { proposal: one.key, saw: one.version }, touches);
            say({ says: act === "accept" ? "The proposal is accepted as one new canvas version." : "The proposal is rejected. The canvas is unchanged." });
            onAccepted?.();
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(undefined);
        }
    };
    const list = found?.proposals ?? [];
    const pending = list.filter((one) => one.proposal.status === "pending");
    const decided = list.filter((one) => one.proposal.status !== "pending");
    const card = (one: Proposal) => (
        <article key={one.key} className="canvas-proposal" aria-label={"Proposal by " + nameOf(one.proposal.author)}>
            <p><b>{nameOf(one.proposal.author)}</b> <span className="soft small">on version {one.proposal.base} - {one.proposal.status}</span></p>
            <p className="small">{one.proposal.operations.length} operations: {operationWords(one)}</p>
            {one.proposal.decision && <p className="soft small">Decided by {nameOf(one.proposal.decision.by)}: {one.proposal.decision.act}</p>}
            {mayDecide && one.proposal.status === "pending" && (
                <span className="canvas-proposal-acts">
                    <Button kind="main" disabled={busy !== undefined} onClick={() => void decide(one, "accept")}>Accept</Button>
                    <Button kind="line" disabled={busy !== undefined} onClick={() => void decide(one, "reject")}>Reject</Button>
                </span>
            )}
        </article>
    );
    return (
        <section className="canvas-panel" aria-label="Canvas proposals">
            <h2>Proposals</h2>
            <p className="soft small">A proposal waits outside the canvas. Only a person who may work accepts or rejects it; an agent never does.</p>
            {found === undefined && why !== undefined && <p role="alert">{whyOf(why)}</p>}
            {!found && !why && <p className="soft">Reading the proposals...</p>}
            {found && pending.length === 0 && decided.length === 0 && <p className="soft">No proposals.</p>}
            {pending.map(card)}
            {decided.length > 0 && (
                <details>
                    <summary>{decided.length} decided</summary>
                    {decided.map(card)}
                </details>
            )}
        </section>
    );
}

/** The Activity drawer: live work, pending proposals, open tasks and recent entries. Never messages. */
export function ActivityPanel({ page }: { page: string }) {
    const space = useSpace();
    const { tell } = useTelling();
    const { link } = useGoing();
    const { value: found, why } = useAnswer<Activity>(activityQuestion(page));
    const [busy, setBusy] = useState<string | undefined>();
    const mayStop = space.me.role !== "read";
    const touches = touchesFor(page);
    const stop = async (agent: string): Promise<void> => {
        if (busy) return;
        setBusy(agent);
        try {
            await space.act("/v1/do/message.write", { agent, says: { stop: {} } }, touches);
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(undefined);
        }
    };
    if (!found && !why) return <section className="canvas-panel" aria-label="Activity"><h2>Activity</h2><p className="soft">Reading the activity...</p></section>;
    if (!found) return <section className="canvas-panel" aria-label="Activity"><h2>Activity</h2><p role="alert">{whyOf(why)}</p></section>;
    return (
        <section className="canvas-panel" aria-label="Activity">
            <h2>Activity</h2>
            <p className="soft small">An inspector of work, proposals and recent entries, not a conversation.</p>
            <h3>Agents</h3>
            {found.agents.length === 0 && <p className="soft">No agent appears yet.</p>}
            {found.agents.map((one) => (
                <div key={one.agent} className="canvas-agent">
                    <p>
                        <b>{nameOf(one.agent)}</b>{" "}
                        <span className="soft small">
                            {!one.harness ? "Factkeep does not run it." : one.halted && !one.halted.arrived ? "Ending its work..." : one.halted && one.halted.arrived ? "Stopped by " + nameOf(one.halted.by) : one.work?.runs ? "At work" : "Ready"}
                        </span>
                    </p>
                    {one.harness && one.work?.steps && one.work.steps.length > 0 && (
                        <ul className="canvas-steps" aria-label={"Live work of " + nameOf(one.agent)}>
                            {one.work.steps.slice(-8).map((step) => <li key={step.id}><span className="soft small">{step.is}</span> {step.what}</li>)}
                        </ul>
                    )}
                    {mayStop && one.harness && !(one.halted && !one.halted.arrived) && (one.work?.runs || one.halted) && (
                        <Button kind="line" disabled={busy === one.agent} onClick={() => void stop(one.agent)}>{one.halted ? "Stopped" : "Stop"}</Button>
                    )}
                </div>
            ))}
            <h3>Open tasks</h3>
            {found.tasks.length === 0 && <p className="soft">No open task names this canvas.</p>}
            <ul className="canvas-tasks">
                {found.tasks.map((one) => (
                    <li key={one.key}>
                        <a {...link(taskPath(one.key))}>{one.title ?? one.key}</a>{" "}
                        <span className="soft small">{one.stage ?? ""}{one.held_by ? " - " + nameOf(one.held_by) : ""}</span>
                    </li>
                ))}
            </ul>
            <h3>Pending proposals</h3>
            {found.proposals.length === 0 && <p className="soft">Nothing waits for a person.</p>}
            {found.proposals.map((one) => <p key={one.key}><b>{nameOf(one.proposal.author)}</b> <span className="soft small">{operationWords(one)}</span></p>)}
            <h3>Recent entries</h3>
            {found.entries.length === 0 && <p className="soft">Nothing has happened yet.</p>}
            <ol className="canvas-entries">
                {found.entries.map((one) => (
                    <li key={one.kind + "-" + one.key}>
                        <span className="soft small">{one.kind}{one.element ? " on " + one.element : ""}</span>{" "}
                        <b>{nameOf(one.by)}</b>{" "}
                        <span className="soft small"><When at={one.at} /></span>
                        {one.text && <p>{one.text}</p>}
                    </li>
                ))}
            </ol>
            {found.more && <p className="soft small">Older entries are not shown.</p>}
        </section>
    );
}

/** Give work from the chosen elements, a frame or the whole canvas as an ordinary task. Only a person who may work. */
export function GiveWorkPanel({ page, version, selectedIds }: { page: string; version: number; selectedIds: readonly string[] }) {
    const space = useSpace();
    const { say, tell } = useTelling();
    const { link } = useGoing();
    const { value: agents } = useAnswer<Agents>(AGENTS);
    const [title, setTitle] = useState("Work from the canvas");
    const [goal, setGoal] = useState("");
    const [who, setWho] = useState("");
    const [busy, setBusy] = useState(false);
    const [done, setDone] = useState<string | undefined>();
    const touches = touchesFor(page, version);
    const submit = async (): Promise<void> => {
        if (busy) return;
        setBusy(true);
        setDone(undefined);
        try {
            const name = "work-" + Date.now().toString(36) + "-" + Math.random().toString(36).slice(2, 6);
            const task = { name, title: title.trim() || "Work from the canvas", goal: goal.trim() || "Do the work from the selected canvas elements.", ...(who ? { for: who } : {}) };
            const said = await space.act<{ task?: { key?: string } }>("/v1/do/canvas.give", { canvas: { key: page, version }, elements: [...selectedIds], task }, touches);
            const key = said?.task?.key;
            setDone(key);
            say({ says: "The work is an ordinary task, with the canvas, the snapshot and the readable facts pinned." });
        } catch (error) {
            tell(whyOf(error));
        } finally {
            setBusy(false);
        }
    };
    return (
        <section className="canvas-panel" aria-label="Give work">
            <h2>Give work</h2>
            <p className="soft small">
                {selectedIds.length === 0 ? "The whole canvas is handed over." : selectedIds.length + " selected element" + (selectedIds.length === 1 ? " is" : "s are") + " handed over."} The task pins this version of the canvas, a snapshot file and the readable linked facts. A selection is context, not a wall: the agent's key can still read the whole space.
            </p>
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    void submit();
                }}
            >
                <label className="canvas-field">
                    <span>Title</span>
                    <input maxLength={200} value={title} onChange={(event) => setTitle(event.target.value)} />
                </label>
                <label className="canvas-field">
                    <span>What to do</span>
                    <textarea rows={3} maxLength={10000} value={goal} onChange={(event) => setGoal(event.target.value)} />
                </label>
                <label className="canvas-field">
                    <span>For which agent (optional)</span>
                    <select value={who} onChange={(event) => setWho(event.target.value)}>
                        <option value="">Whoever fits</option>
                        {(agents?.agents ?? []).filter((one) => one.stands !== "out").map((one) => <option key={one.agent} value={one.agent}>{nameOf(one.agent)}</option>)}
                    </select>
                </label>
                <Button kind="main" isSubmit disabled={busy}>{busy ? "Making the task..." : "Give work"}</Button>
            </form>
            {done && (
                <p className="canvas-given">
                    The task is ready.{" "}
                    <a {...link(taskPath(done))}>Open the task</a>
                </p>
            )}
        </section>
    );
}
