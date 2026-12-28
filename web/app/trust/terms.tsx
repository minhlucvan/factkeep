import { useState } from "react";

import type { Block, MandateChanged, MandateInWords, MandateSays, MandateStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Properties } from "../../design/properties.tsx";
import { OneValue } from "../folder/index.tsx";
import { MANDATES, mandateOf, TODAY } from "../questions.ts";
import { Reading } from "../reading/index.tsx";
import { useSpace, useTelling } from "../using.tsx";
import { mandateName, many, nameOf, whyOf } from "../words.ts";
import { Part } from "./part.tsx";
import { changed, changeOf, columnOf, readTerm, termsOf, type TermChange } from "./terms.ts";

type Own = {
  one: MandateStory;
  version: MandateInWords;
  blocks: Block[] | undefined;
  /** What counts until a yes, if that is another version. */
  was?: MandateSays;
  writes: boolean;
  /** While something is not saved, nobody says yes to what stands there. */
  onDraft?: (isOn: boolean) => void;
};

/** The properties of a mandate, one line each, and its words. Both are changed where they stand, and go together as one
 * version, which waits for its yes. */
export function Terms({ one, version, blocks, was, writes, onDraft }: Own) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [changes, setChanges] = useState<Readonly<Record<string, TermChange>>>({});
  const [words, setWords] = useState<string>();
  const [isSaving, setSaving] = useState(false);
  const { says, about } = version;
  const now = says && changed(says, changes);
  const before = new Map((was ? termsOf(was, one.called) : []).map((term) => [term.id, term.words]));
  const saved = new Map((says ? termsOf(says, one.called) : []).map((term) => [term.id, term.words]));
  const change = says ? changeOf(says, changes) : {};
  const terms = now ? termsOf(now, one.called) : [];
  const isNewText = words !== undefined && words !== (about?.text ?? "");
  const open = terms.filter((term) => term.words !== saved.get(term.id)).length + (isNewText ? 1 : 0);

  const draft = (next: Readonly<Record<string, TermChange>>, text: string | undefined) => {
    setChanges(next);
    setWords(text);
    onDraft?.((says !== undefined && Object.keys(changeOf(says, next)).length > 0) || (text !== undefined && text !== (about?.text ?? "")));
  };
  const save = async () => {
    setSaving(true);
    try {
      const sent = { mandate: one.mandate, saw: version.version, ...change, ...(isNewText && { words }) };
      await space.act<MandateChanged>("/v1/do/mandate.change", sent, [MANDATES, mandateOf(one.mandate), TODAY]);
      draft({}, undefined);
      say({ says: "Saved. The new version waits for a yes." });
    } catch (error) {
      // What was typed stays, so that nobody writes it twice.
      tell(whyOf(error));
    }
    setSaving(false);
  };
  return (
    <>
      {says && (
        <Properties
          all={terms.map((term) => {
            const old = before.get(term.id);
            const isOther = term.words !== saved.get(term.id);
            return {
              id: term.id,
              name: term.name,
              sign: term.sign,
              value: (
                <OneValue
                  title={mandateName(one.mandate)}
                  value={term.held}
                  column={columnOf(term)}
                  writes={writes}
                  drawn={
                    <>
                      <bdi>{term.words}</bdi>
                      {isOther ? <span className="soft">, not saved</span> : old !== undefined && old !== term.words && <span className="soft">{`, was ${old}`}</span>}
                    </>
                  }
                  onPut={async (_, typed) => draft({ ...changes, [term.id]: readTerm(says, term.id, typeof typed === "string" ? typed : "") }, words)}
                />
              ),
            };
          })}
        />
      )}
      {(about || writes) && (
        <Part name="Its words">
          {words === undefined ? (
            <>
              {blocks && <Reading file={{ path: "README.md", show: "text", blocks }} />}
              {about && !blocks && <p className="soft">They are too large to show here.</p>}
              <p className="soft">{about ? `${about.by.agent ? nameOf(about.by.agent) : about.by.person ? nameOf(about.by.person) : "Someone"} wrote them. They explain the mandate and decide nothing: only the lines above do.` : "It has none yet. They explain the mandate and decide nothing."}</p>
              {writes && (
                <p>
                  <button type="button" className="more" onClick={() => setWords(about?.text ?? "")}>
                    {about ? "Change the words" : "Write some"}
                  </button>
                </p>
              )}
            </>
          ) : (
            <textarea className="own-words" aria-label="Its words" autoFocus rows={Math.max(6, words.split("\n").length + 1)} value={words} onChange={(event) => draft(changes, event.target.value)} />
          )}
        </Part>
      )}
      {(open > 0 || words !== undefined) && (
        <div className="banner" role="group" aria-label="Not saved">
          <p>{open ? `${many(open, "change")} not saved. Together they become one new version, which waits for a yes.` : "Nothing is different yet."}</p>
          <Button kind="main" disabled={!open || isSaving} onClick={() => void save()}>
            Save
          </Button>
          <Button onClick={() => draft({}, undefined)}>Leave it</Button>
        </div>
      )}
    </>
  );
}
