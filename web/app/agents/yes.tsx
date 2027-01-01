import { To } from "../link.tsx";
import { many } from "../words.ts";

/** So many files stand in the line. All of them are one press away. */
const NAMED = 5;

/** What a yes covers besides the handbook. Files in the folder that did not come with Factkeep stand here by name, with a
 * way to read them, before a person says yes. */
export function Beside({ agent, beside, version }: { agent: string; beside: readonly string[]; version: number | null }) {
  if (!beside.length) return <p className="soft">All else in its folder came with Factkeep or has a yes already.</p>;
  const more = beside.length - NAMED;
  return (
    <p className="soft">
      This yes also covers {many(beside.length, "file")} that did not come with Factkeep:{" "}
      {beside.slice(0, NAMED).map((name, at) => (
        <span key={name}>
          {at > 0 && ", "}
          <bdi>{name}</bdi>
        </span>
      ))}
      {more > 0 && ` and ${more} more`}. <To to={`/w/${agent}?v=${version}`}>{beside.length === 1 ? "Read it" : "Read them"}</To>
    </p>
  );
}
