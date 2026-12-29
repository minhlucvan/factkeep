import { useState, type ReactNode } from "react";

import type { Agents, BriefShown, Briefs, Places } from "../client/shapes.ts";
import { Refusal } from "../client/wire.ts";
import { Button } from "../design/button.tsx";
import { Sign } from "../design/signs.tsx";
import { Tile } from "../design/tile.tsx";
import { Box } from "./box.tsx";
import { changesIn, homeOf, isStill, MOST, namedIn, NONE, pagesOf, questionOf, rowsOf, withoutName, type Changes } from "./brief.ts";
import { AGENTS, briefOf, BRIEFS, placesIn, TODAY } from "./questions.ts";
import { useAnswer, useSpace, useTelling, useWords } from "./using.tsx";
import { nameOf, whyOf } from "./words.ts";

/** Words to begin with. */
const EXAMPLES = ["An open day in June: who comes, what we show and what it costs", "A guide for new people: the first week, who to ask and where things are", "Compare our two suppliers: prices, delivery and how well the things last"];
/** Where the words lie that nobody sent yet. */
const BOX = ["new page", "brief"] as const;

const isOff = ({ quiet, for: who }: BriefShown): string => (quiet ? ` The computer of ${nameOf(who)} is off, so it begins later.` : "");

/** What a person asked before, and whether the server knows of this at all. An older one does not. */
export function useBriefs(): { isKnown: boolean; briefs: readonly BriefShown[] } {
  const { value, why } = useAnswer<Briefs>(BRIEFS);
  return { isKnown: !(why instanceof Refusal && why.status === 404), briefs: (value?.briefs ?? []).filter(isStill) };
}

/** What each act on a brief does. It gives the brief as it is then. */
function useActs() {
  const space = useSpace();
  return (act: "ask" | "change" | "write" | "drop", body: object, brief?: string) => space.act<BriefShown>(`/v1/do/brief.${act}`, body, [BRIEFS, TODAY, ...(brief ? [briefOf(brief)] : [])]);
}

/** Asks for pages, in the same box as a job. This door of the server still takes one agent, and the app chooses none: whoever
 * asks begins with its name. `again` is what they asked before, in other words now. */
export function Need({ below, again, onAsked }: { below: string; again?: BriefShown | undefined; onAsked: (brief: BriefShown) => void }) {
  const act = useActs();
  const [text, setText] = useWords(...BOX);
  const { value: agents } = useAnswer<Agents>(AGENTS);
  const { value: places } = useAnswer<Places>(placesIn(""));
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const all = (agents?.agents ?? []).filter(({ stands }) => stands !== "out").map(({ agent }) => agent);
  if (agents && !all.length) return null;
  const send = async () => {
    if (isSending) return;
    const words = withoutName(text);
    if (!words) return setWhy("Say first what you need.");
    if (!agents) return setWhy("The agents are not here yet. Try again in a moment.");
    const named = namedIn(text, all);
    if (named === null) return setWhy("No agent has the name at the beginning. Type @ to see all of them.");
    const who = named ?? again?.for;
    if (!who) return setWhy("Begin with @ and the name of an agent. The server cannot ask the whole team for pages yet.");
    // Said before anything is sent, so that nothing is taken back for a question that cannot be asked.
    if (again && !places) return setWhy("The pages are not here yet. Try again in a moment.");
    const isThere = places?.places ?? [];
    const place = again ? homeOf(below, isThere) : below;
    const isSame = again && isStill(again) && again.for === who && homeOf(again.place, isThere) === place;
    setSending(true);
    try {
      if (again && isStill(again) && !isSame) await act("drop", { brief: again.brief, saw: again.version }, again.brief);
      const brief = isSame ? await act("change", { brief: again.brief, saw: again.version, text: words }, again.brief) : await act("ask", questionOf(words, who, place));
      setText("");
      onAsked(brief);
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  return (
    <Box
      words={text}
      onWords={(now) => {
        setText(now);
        setWhy("");
      }}
      examples={EXAMPLES}
      why={why}
      isSending={isSending}
      note={!again && !namedIn(text, all) && "Begin with @ and the name of an agent."}
      onSend={() => void send()}
    />
  );
}

/** What this person asked before and has not answered. */
export function Before({ briefs, onOpen }: { briefs: readonly BriefShown[]; onOpen: (brief: string) => void }) {
  return briefs.map(({ brief, text, is, pages, for: who }) => (
    <button key={brief} type="button" className="asked-before" onClick={() => onOpen(brief)}>
      <Sign name="agent" />
      <span>
        <b>{is === "suggested" ? `${nameOf(who)} suggests ${pages.length === 1 ? "one page" : `${pages.length} pages`}` : `${nameOf(who)} thinks`}</b> <span className="soft">{text}</span>
      </span>
      <Sign name="open" />
    </button>
  ));
}

type Shown = { brief: BriefShown; why: string; onAgain: () => void; onDrop: () => void };

/** The agent has not answered yet, or gave it back. */
export function Thinking({ brief, why, onAgain, onDrop }: Shown) {
  const who = nameOf(brief.for);
  return (
    <>
      <p className="soft">“{brief.text}”</p>
      <div role="status">
        {brief.is === "dropped" ? (
          <p>
            {who} gave it back. {brief.note}
          </p>
        ) : (
          <>
            <p>
              {who} thinks about which pages you need.{isOff(brief)}
            </p>
            <p className="soft">You can close this and go on. It stands in “New page” until you answer.</p>
          </>
        )}
      </div>
      {why && <p role="alert">{why}</p>}
      <div className="acts">
        <Button onClick={onAgain}>Change what I said</Button>
        {brief.is !== "dropped" && (
          <Button kind="quiet" onClick={onDrop}>
            Never mind
          </Button>
        )}
      </div>
    </>
  );
}

/** The pages that the agent would write. The person ticks off, renames and adds. */
export function Suggested({ brief, changes, why, onChange, onWrite, onAgain, onDrop }: Shown & { changes: Changes; onChange: (changes: Changes) => void; onWrite: () => void }) {
  const [next, setNext] = useState("");
  const rows = rowsOf(brief, changes);
  const hasTop = rows.some(({ isTop }) => isTop);
  const count = pagesOf(brief, changes).length;
  const line = (id: string, isBelow: boolean, isOn: boolean, tick: ReactNode, title: string, onTitle: (title: string) => void, about: string) => (
    <li key={id} className={[isBelow && "sub", !isOn && "off"].filter(Boolean).join(" ") || undefined}>
      {/* All around the box is pressed too, or a finger misses it. */}
      <label className="tick">{tick}</label>
      <Tile look={{ sign: "doc", tone: "grey" }} />
      <input value={title} aria-label="Title" onChange={({ target }) => onTitle(target.value)} />
      <span className="soft">{about}</span>
    </li>
  );
  const add = () => {
    if (!next.trim()) return;
    onChange({ ...changes, added: [...changes.added, next.trim()] });
    setNext("");
  };
  return (
    <>
      <p className="soft">“{brief.text}”</p>
      <ul className="would">
        {rows.map(({ key, title, about, isTop, isOn, mayGo }) =>
          line(
            key,
            hasTop && !isTop,
            isOn,
            <input type="checkbox" checked={isOn} disabled={!mayGo} aria-label={`Write ${title}`} onChange={() => onChange({ ...changes, off: isOn ? [...changes.off, key] : changes.off.filter((one) => one !== key) })} />,
            title,
            (title) => onChange({ ...changes, titles: { ...changes.titles, [key]: title } }),
            about,
          ),
        )}
        {changes.added.map((title, at) =>
          line(
            `added ${at}`,
            hasTop,
            true,
            <input type="checkbox" checked disabled={count === 1} aria-label={`Write ${title}`} onChange={() => onChange({ ...changes, added: changes.added.filter((_, one) => one !== at) })} />,
            title,
            (title) => onChange({ ...changes, added: changes.added.map((one, nth) => (nth === at ? title : one)) }),
            "",
          ),
        )}
        {count < MOST && (
          <li className={hasTop ? "sub" : undefined}>
            <Sign name="plus" />
            <input
              value={next}
              aria-label="Another page"
              placeholder="Another page"
              onChange={({ target }) => setNext(target.value)}
              onBlur={add}
              onKeyDown={(event) => {
                if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
                event.preventDefault();
                add();
              }}
            />
          </li>
        )}
      </ul>
      {brief.note && <p>{brief.note}</p>}
      <p className="soft">They come as drafts. Nothing counts before you say yes.{isOff(brief)}</p>
      {why && <p role="alert">{why}</p>}
      <div className="acts">
        <Button kind="main" onClick={onWrite}>
          {count === 1 ? "Write this page" : `Write these ${count}`}
        </Button>
        <Button onClick={onAgain}>Change what I said</Button>
        <Button kind="quiet" onClick={onDrop}>
          Never mind
        </Button>
      </div>
    </>
  );
}

/** What the window is called while it shows this. */
export const nameOfBrief = ({ is, for: who }: BriefShown): string => (is === "suggested" ? `${nameOf(who)} would make this` : is === "dropped" ? `${nameOf(who)} gave it back` : `${nameOf(who)} looks at it`);

/** One brief, from the question to the list. `onAgain` goes back to the box, and `onEnd` closes the window. */
export function OneBrief({ brief, onAgain, onEnd }: { brief: BriefShown; onAgain: () => void; onEnd: () => void }) {
  const act = useActs();
  const { say, tell } = useTelling();
  const [, setText] = useWords(...BOX);
  const [kept, keep] = useWords(brief.brief, "pages");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const changes = kept ? changesIn(kept) : NONE;
  const run = async (what: () => Promise<void>) => {
    if (isSending) return;
    setSending(true);
    setWhy("");
    try {
      await what();
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSending(false);
    }
  };
  const drop = (one: BriefShown) => act("drop", { brief: one.brief, saw: one.version }, one.brief);
  const write = () =>
    run(async () => {
      const now = await act("write", { brief: brief.brief, saw: brief.version, pages: pagesOf(brief, changes) }, brief.brief);
      keep("");
      const who = nameOf(brief.for);
      say({
        says: now.quiet ? `${who} begins when its computer is on.` : `${who} writes. You can go on, and Today tells you when it is ready.`,
        undo: () =>
          void drop(now).then(
            () => setText(brief.text),
            (error: unknown) => tell(whyOf(error)),
          ),
      });
      onEnd();
    });
  const shown: Shown = {
    brief,
    why,
    onAgain: () => {
      setText(brief.text);
      onAgain();
    },
    onDrop: () =>
      void run(async () => {
        await drop(brief);
        keep("");
        // What was suggested is gone. The words are not.
        setText(brief.text);
        onAgain();
      }),
  };
  return brief.is === "suggested" ? <Suggested {...shown} changes={changes} onChange={(changes) => keep(JSON.stringify(changes))} onWrite={() => void write()} /> : <Thinking {...shown} />;
}

/** The brief with this name as it is now. */
export const useBrief = (asked: BriefShown | undefined): BriefShown | undefined => {
  const { value } = useAnswer<BriefShown>(asked ? briefOf(asked.brief) : null);
  return asked && value && value.brief === asked.brief && value.version >= asked.version ? value : asked;
};
