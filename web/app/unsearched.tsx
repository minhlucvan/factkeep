import type { Reviewed, WaitingOne } from "../client/shapes.ts";
import { reviewOf } from "./questions.ts";
import { useAnswer } from "./using.tsx";
import { many } from "./words.ts";

/** What a person has to look into themself before a yes, as one quiet line beside it. The empty name is the page itself.
 * More than three files are two and a count. */
export function Unsearched({ files = [], hidden = [], isSmall = false }: { files?: readonly string[] | undefined; /** Those of which the app shows nothing. */ hidden?: readonly string[] | undefined; isSmall?: boolean }) {
  const all = new Set([...files, ...hidden]).size;
  if (!all) return null;
  return (
    <p className={isSmall ? "soft small" : undefined}>
      {hidden.length > 0 && <><Named files={hidden} isFirst /> cannot be shown here. </>}
      {files.length > 0 && <>Factkeep could not search all of <Named files={files} /> for passwords. </>}
      Open {all > 1 ? "them" : "it"} before you say yes.
    </p>
  );
}

function Named({ files, isFirst = false }: { files: readonly string[]; /** Whether a sentence begins with it. */ isFirst?: boolean }) {
  const named = files.length > 3 ? files.slice(0, 2) : files;
  const more = files.length - named.length;
  const last = more ? -1 : named.length - 1;
  return (
    <>
      {named.map((file, at) => (
        <span key={file}>
          {at > 0 && (at === last ? " and " : ", ")}
          {file ? <bdi>{file}</bdi> : isFirst && !at ? "This file" : "this file"}
        </span>
      ))}
      {more > 0 && ` and ${many(more, "more file")}`}
    </>
  );
}

/** The same in Today, where one says yes without opening the page. The trash needs no such look. */
export function UnsearchedIn({ one: { key, version, before, trashed }, hidden }: { one: Pick<WaitingOne, "key" | "version" | "before" | "trashed">; hidden?: readonly string[] | undefined }) {
  // The content beside it asks this too, so it is no second call.
  const { value } = useAnswer<Reviewed>(trashed ? null : reviewOf(key, version, before));
  return <Unsearched files={value?.unseen} hidden={trashed ? undefined : hidden} isSmall />;
}
