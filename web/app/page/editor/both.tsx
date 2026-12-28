import type { Node as Part } from "@tiptap/pm/model";

import type { ReactNode } from "react";

import { plain } from "../../../client/plain.ts";
import { whyOf } from "../../words.ts";
import { beside, readsAs } from "./beside.ts";
import type { Clash } from "./follow.ts";
import { wordsOf } from "./schema.ts";
import type { Told } from "./writing.ts";

const Words = ({ name, parts, more = [] }: { name: string; parts: readonly Part[]; more?: readonly string[] }) => (
  <div>
    <small>{name}</small>
    {parts.length === 0 ? (
      <p className="soft">Taken away</p>
    ) : (
      parts.map((part, at) => (
        <p key={at}>
          <bdi>{plain(wordsOf(part)) || "An empty line"}</bdi>
        </p>
      ))
    )}
    {more.map((one) => (
      <p key={one} className="soft">
        <bdi>{one}</bdi>
      </p>
    ))}
  </div>
);

type Choosing = { onChoose: (whose: "mine" | "theirs") => void };
const Chooses = ({ onChoose }: Choosing) => (
  <>
    <button type="button" className="solid" onClick={() => onChoose("mine")}>
      Keep mine
    </button>
    <button type="button" className="line" onClick={() => onChoose("theirs")}>
      Take theirs
    </button>
  </>
);

/** Both changed the same part. Both texts stand here, and nothing is saved until the person chooses. */
export function Both({ clash: { mine, theirs }, onChoose }: { clash: Clash } & Choosing) {
  // The same words can lead elsewhere, or look another way. Then that is what they choose between.
  const isAlike = readsAs(mine) === readsAs(theirs);
  return (
    <div className="banner" role="group" aria-label="Two versions of one part">
      <p role="alert">
        <b>Someone else changed the same part.</b> Nothing is saved until you choose.
      </p>
      <Chooses onChoose={onChoose} />
      <div className="diff">
        {isAlike && <p>The words are the same. This is what is not:</p>}
        <Words name="Yours" parts={mine} more={isAlike ? beside(mine, theirs) : []} />
        <Words name="Theirs" parts={theirs} more={isAlike ? beside(theirs, mine) : []} />
      </div>
    </div>
  );
}

/** Both gave the page another title. */
export const BothTitles = ({ titles, onChoose }: { titles: { mine: string; theirs: string } } & Choosing) => (
  <div className="banner" role="group" aria-label="Two titles">
    <p role="alert">
      <b>Someone else changed the title too.</b> Nothing is saved until you choose.
    </p>
    <Chooses onChoose={onChoose} />
    <div className="diff">
      {(["mine", "theirs"] as const).map((whose) => (
        <div key={whose}>
          <small>{whose === "mine" ? "Yours" : "Theirs"}</small>
          <p>
            <bdi>{plain(titles[whose])}</bdi>
          </p>
        </div>
      ))}
    </div>
  </div>
);

/** Words of this person that are only on this screen. */
export const NotSaved = ({ parts, children }: { parts: readonly Part[]; children: ReactNode }) => (
  <div className="banner" role="group" aria-label="Not saved">
    <p role="alert">{children}</p>
    {parts.length > 0 && (
      <div className="diff">
        <Words name="Yours" parts={parts} />
      </div>
    )}
  </div>
);

/** Why the last words are not saved, and when the page tries again. */
export const Trouble = ({ trouble: { is, why }, hasToChoose }: { trouble: NonNullable<Told["trouble"]>; hasToChoose: boolean }) => (
  <NotSaved parts={[]}>
    {is === "refused" ? (
      <>
        <b>Your last words are not saved.</b> {whyOf(why)} They stay here, and the page tries again when you {hasToChoose ? "have chosen below" : "write on"}.
      </>
    ) : (
      <>
        <b>Your last words are not saved yet,</b> because no answer came. They stay here, and are saved when the server is back.
      </>
    )}
  </NotSaved>
);
