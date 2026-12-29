import { useState, type FormEvent, type ReactNode } from "react";

import type { KindCheckShown, KindList, KindShown } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tabs } from "../../design/tabs.tsx";
import { Waiting } from "../frame/index.tsx";
import { KINDS } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { useKindActs } from "./acts.ts";
import { Does } from "./does.tsx";
import { Has } from "./has.tsx";
import { changedCheck, fromWords, kindName, pagesOf } from "./words.ts";
import "./kinds.css";

type Tab = "has" | "does" | "begins" | "pages";
/** What the page draws for a kind: the text with which a new one begins, and its pages. */
export type Draws = { begins: (place: string, name: string, writes: boolean) => ReactNode; pages: (kind: KindShown) => ReactNode };

/** Below the text of a kind: what it has, what it does, how a new one begins, and its pages. */
export function KindTabs({ place, draws }: { place: string; draws: Draws }) {
  const { value, why } = useAnswer<KindList>(KINDS);
  const kind = value?.kinds.find(({ key }) => key === place);
  if (!value) return <Waiting why={why} />;
  // Nobody made it yet.
  if (!kind) return null;
  return <OneKind kind={kind} all={value.kinds} writes={value.writes} draws={draws} />;
}

function OneKind({ kind, all, writes, draws }: { kind: KindShown; all: readonly KindShown[]; writes: boolean; draws: Draws }) {
  const [at, setAt] = useState<Tab>("has");
  const acts = useKindActs(kind);
  const { me } = useSpace();
  const canApprove = me.role === "approve" || me.role === "manage";
  const { say } = useTelling();
  const off = async ({ id, words, holds }: KindCheckShown) => {
    const done = await acts.does({ take_check: { id } });
    if (done) say({ says: "That check is gone.", undo: () => void acts.does({ check: { words, holds } }, done.kind?.saw) });
  };
  const isBlank = kind.from !== "factkeep" && !kind.has.length && !kind.does.length && !kind.problem;
  const own = { kind, all, acts, writes: writes && !kind.problem };
  return (
    <section className="kind" aria-label={`The kind ${kindName(kind.name)}`}>
      <p className="soft kind-origin">
        {[fromWords(kind.from), pagesOf(kind)].filter(Boolean).join(" · ")}
      </p>
      {kind.problem && <p role="alert">What this kind has and does cannot be read: {kind.problem}</p>}
      {kind.checks?.map((one) => {
        const says = changedCheck(one);
        return (
          says && (
            <div key={one.id} className="kind-check">
              <span className="soft">{says}</span>
              {one.stands === "waits" && canApprove && <Button onClick={() => void acts.approveCheck(one.id)}>Yes, check this</Button>}
              {/* One that a person approved goes on, so it is no matter of one press. */}
              {one.stands === "waits" && !one.meanwhile && !one.rests && canApprove && <SignButton sign="close" name={`Take away: ${one.words}`} onClick={() => void off(one)} />}
            </div>
          )
        );
      })}
      {isBlank && writes && <Say onSay={async (say) => (await acts.does({ say })) !== undefined} />}
      <Tabs
        name="About this kind"
        all={[
          { id: "has", name: "What it has" },
          { id: "does", name: "What it does" },
          { id: "begins", name: "How a new one begins" },
          { id: "pages", name: "Pages", ...(pagesOf(kind) && { count: kind.pages }) },
        ]}
        at={at}
        onChoose={setAt}
      />
      {at === "has" && <Has {...own} />}
      {at === "does" && <Does {...own} />}
      {at === "begins" && (
        <>
          <p className="soft">Each new one starts with this text. The pages that are there stay as they are.</p>
          {draws.begins(kind.begins, kindName(kind.name), writes)}
        </>
      )}
      {at === "pages" && draws.pages(kind)}
    </section>
  );
}

/** An empty kind in one sentence. It goes away as soon as there is something. */
function Say({ onSay }: { onSay: (say: string) => Promise<boolean> }) {
  const [words, setWords] = useState("");
  const send = (event: FormEvent) => {
    event.preventDefault();
    if (words.trim()) void onSay(words.trim()).then((done) => done && setWords(""));
  };
  return (
    <form className="kr kind-say" onSubmit={send}>
      <Sign name="ask" />
      <input aria-label="Say it in a sentence" placeholder="Say it in a sentence: a customer has an address and a next visit. When …" maxLength={2_000} value={words} onChange={(event) => setWords(event.target.value)} />
      {words.trim() && <Button isSubmit>Make it</Button>}
    </form>
  );
}
