import type { Node as Part } from "@tiptap/pm/model";

import type { Clash } from "./follow.ts";
import { wordsOf } from "./schema.ts";

const Words = ({ name, parts }: { name: string; parts: readonly Part[] }) => (
  <div>
    <small>{name}</small>
    {parts.length === 0 ? (
      <p className="soft">Taken away</p>
    ) : (
      parts.map((part, at) => (
        <p key={at}>
          <bdi>{wordsOf(part) || "An empty line"}</bdi>
        </p>
      ))
    )}
  </div>
);

/** Both changed the same part. Both texts stand here, and nothing is saved until the person chooses. */
export function Both({ clash: { mine, theirs }, onChoose }: { clash: Clash; onChoose: (whose: "mine" | "theirs") => void }) {
  return (
    <div className="banner" role="group" aria-label="Two versions of one part">
      <p role="alert">
        <b>Someone else changed the same part.</b> Nothing is saved until you choose.
      </p>
      <button type="button" className="solid" onClick={() => onChoose("mine")}>
        Keep mine
      </button>
      <button type="button" className="line" onClick={() => onChoose("theirs")}>
        Take theirs
      </button>
      <div className="diff">
        <Words name="Yours" parts={mine} />
        <Words name="Theirs" parts={theirs} />
      </div>
    </div>
  );
}
