import type { Comment, Reviewed } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { When } from "../link.tsx";
import { many, nameOf } from "../words.ts";

/** What was said about a thing that has no page of text, and so no threads. */
export function Comments({ review: { comments, comments_hidden }, me, decides, onSettle }: { review: Reviewed; me: string; decides: boolean; onSettle: (key: string) => Promise<boolean> }) {
  const [open, done] = [comments.filter((one) => one.open), comments.filter((one) => !one.open)];
  if (!comments.length && !comments_hidden) return null;
  const list = (all: readonly Comment[]) => (
    <ul>
      {all.map((one) => (
        <li key={one.key}>
          <OneComment one={one} me={me} />
          {one.open && decides && <Button kind="quiet" onClick={() => void onSettle(one.key)}>Settle</Button>}
        </li>
      ))}
    </ul>
  );
  return (
    <section aria-label="Comments">
      <h2>{open.length ? many(open.length, "open comment") : "Comments"}</h2>
      {open.length > 0 && list(open)}
      {comments_hidden > 0 && <p className="soft small">{`${many(comments_hidden, "older comment")} that no person wrote ${comments_hidden === 1 ? "is" : "are"} not shown.`}</p>}
      {done.length > 0 && (
        <details>
          <summary className="soft small">{done.length} settled</summary>
          {list(done)}
        </details>
      )}
    </section>
  );
}

const MOST = 300;
function OneComment({ one: { at, then, lost, words, yours, by, recorded_at }, me }: { one: Comment; me: string }) {
  const about = at && ("cell" in at ? `${at.cell.row}, ${at.cell.column}` : "element" in at ? `Part ${at.element}${then ? `: ${then}` : ""}` : (then ?? at.passage.quote));
  return (
    <>
      {about && (
        <blockquote>
          <bdi>{about.length > MOST ? `${about.slice(0, MOST)}…` : about}</bdi>
          {lost && <span className="soft"> ({at && "element" in at ? "no longer on the canvas" : "no longer in the text"})</span>}
        </blockquote>
      )}
      <p>
        <bdi>{words}</bdi>
      </p>
      <p className="soft small">
        {!yours && <b>Not confirmed: </b>}
        {by === me ? "You" : by ? nameOf(by) : "An agent"}, <When at={recorded_at} />
      </p>
    </>
  );
}
