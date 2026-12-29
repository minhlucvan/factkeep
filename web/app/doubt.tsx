import type { Doubt as Told, Doubts, Reviewed } from "../client/shapes.ts";
import { Judge } from "./judge.tsx";
import { To } from "./link.tsx";
import { DOUBTS } from "./questions.ts";
import { useAnswer, useSpace } from "./using.tsx";
import { placeName, lastPart } from "./words.ts";

/** Why this version is in doubt, if it is. */
export const doubtOf = (all: Doubts | undefined, key: string, version: number): Told | undefined => all?.doubted.find((one) => one.key === key && one.version === version);

/** A result whose task used a tip that a person refused later. Whoever may approve says whether it still holds, also of
 * an older version. */
export function Doubt({ name, title, version, review }: { name: string; title: string; version: number; review: Pick<Reviewed, "version" | "moved" | "unchecked"> | undefined }) {
  const { me } = useSpace();
  const { value } = useAnswer<Doubts>(DOUBTS);
  const doubt = doubtOf(value, name, version);
  if (!doubt) return null;
  const { key, version: which } = doubt.because;
  const decides = me.role === "approve" || me.role === "manage";
  const known = review?.version === version ? review : undefined;
  const isBehind = known !== undefined && (known.unchecked || known.moved.length > 0);
  return (
    <section className="doubt" aria-label="In doubt">
      <p className="yellow" role="note">
        This was made with the tip <To to={`/w/${key}?v=${which}`}><bdi>{placeName(lastPart(key))}</bdi></To>, and a person refused that tip.{decides && " Is it still right?"}
      </p>
      {decides && known && <Judge name={title} about={name} version={version} mayYes={!isBehind} mayNo yes="It still holds" question={DOUBTS} />}
      {decides && isBehind && <p className="soft small">What it rests on changed or cannot be read, so you can only say no.</p>}
    </section>
  );
}
