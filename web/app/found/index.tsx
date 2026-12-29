import type { Found as Answer } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Page, useFinder, Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { foundBy } from "../questions.ts";
import { useAnswer, useSpace } from "../using.tsx";
import { many } from "../words.ts";
import { FoundLines } from "./lines.tsx";
import "./found.css";

/** Everything that has these words, as a page with an address of its own. */
export function Found({ words }: { words: string }) {
  const { me } = useSpace();
  const find = useFinder();
  const { value, why } = useAnswer<Answer>(words.trim() ? foundBy(words) : null);
  const found = value?.found ?? [];
  const total = value?.total ?? 0;
  return (
    <Page look={LOOKS.found} title="Found" way={[{ name: me.title, to: "/pages" }]}>
      {words.trim() && !value ? (
        <Waiting why={why} />
      ) : (
        <p className="soft" role="status">
          {total > found.length ? `The best ${found.length} of ${many(total, "page")}` : total ? many(total, "page") : words.trim() ? "No page has these words. Try fewer, or another one." : "Type a word."}
          {words.trim() && (
            <>
              {" for "}
              <strong>
                <bdi>{words}</bdi>
              </strong>
            </>
          )}
        </p>
      )}
      <p className="again">
        <Button kind="quiet" onClick={() => find(words)}>
          Look for something else
        </Button>
      </p>
      <FoundLines found={found} />
    </Page>
  );
}
