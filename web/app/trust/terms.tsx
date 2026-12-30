import { useState } from "react";

import type { Block, MandateChanged, MandateInWords, MandateSays, MandateStory } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Button } from "../../design/button.tsx";
import { Properties } from "../../design/properties.tsx";
import { OneValue } from "../folder/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { MANDATES, mandateOf, TODAY } from "../questions.ts";
import { Reading } from "../reading/index.tsx";
import { useSpace, useTelling } from "../using.tsx";
import { mandateName, many, nameOf, whyOf } from "../words.ts";
import { Part, Way } from "./part.tsx";
import { type Draft, draftOn, goOn } from "./draft.ts";
import { changed, changeOf, columnOf, readTerm, termsOf, wasIn } from "./terms.ts";

type Own = {
  one: Pick<MandateStory, "mandate" | "title" | "called">;
  version: MandateInWords;
  blocks: Block[] | undefined;
  /** What counts until a yes, if that is another version. */
  was?: MandateSays;
  writes: boolean;
  /** These words wait, and only who may approve gets them. */
  hidesWords?: boolean;
  /** This version is not there any more. It is only shown for what was typed on it. */
  isGone?: boolean;
  /** What somebody typed here, or on the version that stood here before. It lives above this, so no newer version takes it away. */
  draft?: Draft | undefined;
  onDraft?: (draft: Draft | undefined) => void;
  /** Whether a box is open. Until it closes, the page stays at the version that they see. */
  onBox?: (isOpen: boolean) => void;
};

const toEnd = (box: HTMLTextAreaElement | null) => box?.setSelectionRange(box.value.length, box.value.length);

/** The properties of a mandate, one line each, and its words. Both are changed where they stand, and go together as one
 * version, which waits for its yes. */
export function Terms({ one, version, blocks, was, writes: may, hidesWords = false, isGone = false, draft, onDraft = () => {}, onBox }: Own) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [isSaving, setSaving] = useState(false);
  const { says, about } = version;
  const told = draft && draftOn(draft, isGone ? undefined : version);
  const { changes = {}, lost = [], open = 0, title, words } = told ?? {};
  const isMoved = told !== undefined && told.isMoved && open > 0;
  // First they look at what is new. Nothing is written over a version that they did not see.
  const writes = may && !isMoved;
  const before = new Map((was ? termsOf(was, one.called) : []).map((term) => [term.id, term]));
  const mine = new Map((says ? termsOf(changed(says, changes), one.called) : []).map((term) => [term.id, term]));
  const base = draft ?? { from: version, typed: {} };
  const box = draft?.words !== undefined && (!told?.isMoved || words !== undefined) ? draft.words : undefined;
  const canGoOn = may && !isGone && !(hidesWords && words !== undefined);

  const save = async () => {
    setSaving(true);
    try {
      const sent = { mandate: one.mandate, saw: version.version, ...(says && changeOf(says, changes)), ...(words !== undefined && { words }), ...(title !== undefined && { title }) };
      await space.act<MandateChanged>("/v1/do/mandate.change", sent, [MANDATES, mandateOf(one.mandate), TODAY]);
      onDraft(undefined);
      say({ says: "Saved. The new version waits for a yes." });
    } catch (error) {
      // What was typed stays, so that nobody writes it twice.
      tell(error instanceof Refusal && error.code === "conflict" ? "Someone changed this mandate meanwhile, so nothing was saved. What you typed is still here." : whyOf(error));
    }
    setSaving(false);
  };
  return (
    <>
      {says && (
        <Properties
          all={termsOf(says, one.called).map((term) => {
            const old = wasIn(term, before.get(term.id));
            const typed = changes[term.id] && mine.get(term.id);
            const now = typed && !isMoved ? typed : term;
            const words = now.place ? <Way isQuiet to={pageAddress(now.place)}><bdi>{now.words}</bdi></Way> : <bdi>{now.words}</bdi>;
            const drawn = (
              <span>
                {words}
                {typed ? (
                  <span className="soft">
                    {isMoved && (
                      <>
                        . You typed <bdi>{typed.words}</bdi>
                      </>
                    )}
                    , not saved
                  </span>
                ) : (
                  old !== undefined && <span className="soft">{`, was ${old}`}</span>
                )}
              </span>
            );
            return {
              id: term.id,
              name: term.name,
              sign: term.sign,
              value: (
                <OneValue
                  title={mandateName(one.mandate, one.title)}
                  value={now.held}
                  column={columnOf(term)}
                  writes={writes}
                  {...(onBox && { onEdit: onBox })}
                  drawn={drawn}
                  {...(now.place && { link: drawn })}
                  onPut={async (_, held) => {
                    const text = typeof held === "string" ? held : "";
                    // It throws what is wrong with it.
                    readTerm(says, term.id, text);
                    onDraft({ ...base, typed: { ...base.typed, [term.id]: text } });
                  }}
                />
              ),
            };
          })}
        />
      )}
      {(about || may || box !== undefined) && (
        <Part name="Its words">
          {(box === undefined || isMoved) && blocks && <Reading file={{ path: "README.md", show: "text", blocks }} />}
          {box === undefined ? (
            <>
              {about && !blocks && <p className="soft">They are too large to show here.</p>}
              <p className="soft">
                {about
                  ? `${about.by.agent ? nameOf(about.by.agent) : about.by.person ? nameOf(about.by.person) : "Someone"} wrote them. They explain the mandate and decide nothing: only the lines above do.`
                  : hidesWords
                    ? "The words of a version that waits are only for who may approve."
                    : "It has none yet. They explain the mandate and decide nothing."}
              </p>
              {writes && !hidesWords && (
                <p>
                  <button type="button" id="own-words" className="more" onClick={() => onDraft({ ...base, words: about?.text ?? "" })}>
                    {about ? "Change the words" : "Write some"}
                  </button>
                </p>
              )}
            </>
          ) : (
            <>
              {isMoved && !isGone && <p className="soft">{hidesWords ? "Others wrote words that only who may approve can read, so yours cannot be put in their place. Copy yours first:" : blocks ? "Those stand there now. Yours, not saved:" : "Yours, not saved:"}</p>}
              <textarea ref={toEnd} id="own-words" className="own-words" aria-label="Its words" autoFocus={!isMoved} rows={Math.max(6, box.split("\n").length + 1)} value={box} onChange={(event) => onDraft({ ...base, words: event.target.value })} />
            </>
          )}
        </Part>
      )}
      {(open > 0 || box !== undefined) && (
        <div className="banner" role="group" aria-label="Not saved">
          {isMoved ? (
            <p role="status">
              {isGone
                ? "A person said no to this version, or it is gone, so nothing can be saved here. What you typed is still here, for you to copy."
                : `${draft && version.version < draft.from.version ? "A person said no to the version that you had" : "Someone changed this mandate meanwhile"}. What you typed is still here and not saved. Look at what stands there now first.`}
              {title !== undefined && !isGone && draft?.from.title !== version.title && (
                <>
                  {" "}
                  It is called “<bdi>{version.title}</bdi>” now.
                </>
              )}
            </p>
          ) : (
            <p>{open ? `${many(open, "change")} not saved. Together they become one new version, which waits for a yes.` : "Nothing is different yet."}</p>
          )}
          {lost.map(({ name, words: limit }, at) => (
            <p key={at}>
              {`You typed for “${name}”: `}
              <bdi>{limit}</bdi>. That line is not there any more, so it is left out.
            </p>
          ))}
          {isMoved ? (
            canGoOn && draft && (
              <Button kind="main" onClick={() => onDraft(goOn(draft, version))}>
                Go on with my changes
              </Button>
            )
          ) : (
            <Button kind="main" disabled={!open || isSaving} onClick={() => void save()}>
              Save
            </Button>
          )}
          <Button onClick={() => onDraft(undefined)}>Leave it</Button>
        </div>
      )}
    </>
  );
}
