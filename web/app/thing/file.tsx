import { useRef, useState } from "react";

import type { Reviewed } from "../../client/shapes.ts";
import { Title } from "../../design/title.tsx";
import { PageMenu, usePlaceActs, writeTitle } from "../frame/index.tsx";
import { allOf, reviewOf, touchedBy } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { useDownload } from "./made.tsx";
import { fileNamed } from "./rules.ts";

/** What is stored of a file, and not the bytes. */
type Artifact = { title: string; body: { file?: { name: string } }; from_file?: unknown; trashed?: boolean };
export const useStoredFile = (key: string | null, version: number): Artifact | undefined => useAnswer<{ value?: { _artifact?: Artifact } }>(key === null ? null : allOf(key, version)).value?.value?._artifact;

type Own = { review: Reviewed; title: string };

/** The name of a file above it. Whoever may write changes it there, as on a page. The bytes stay as they are. */
export function FileTitle({ review: { key, version }, title, stored: made, question }: Own & { stored: Artifact | undefined; question: string }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const typed = useRef<string>(undefined);
  /** What it is called from now on, until the answers say so too. */
  const [called, setCalled] = useState(title);
  const save = async (): Promise<void> => {
    const words = typed.current;
    typed.current = undefined;
    const name = words === undefined ? undefined : fileNamed(words, called);
    if (!name) return;
    if (!made?.body.file) return tell("The name is not changed, because the file did not come yet. Try it again in a moment.");
    if (made.from_file) return tell("This file lies in a folder on a computer. Give it another name there.");
    setCalled(name);
    try {
      await space.act("/v1/team/push", { artifacts: [{ key, saw: version, artifact: { _artifact: { ...made, title: name, body: { file: { ...made.body.file, name } } } } }] }, [...touchedBy(key), question, reviewOf(key, version)]);
      say({ says: `It is called ${name} now.` });
    } catch (error) {
      setCalled(called);
      tell(whyOf(error));
    }
  };
  return (
    <div onBlur={() => void save()}>
      <Title
        title={called}
        writes
        onTitle={(words) => (typed.current = words)}
        onEnter={() => {
          if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
        }}
      />
    </div>
  );
}

/** What one can do with a file: name it anew, have it, and take it out again. */
export function FileMenu({ review: { key, version, file }, title, mayWrite }: Own & { mayWrite: boolean }) {
  const { trash } = usePlaceActs({ key, name: title });
  const download = useDownload();
  const more = [
    ...(mayWrite ? [{ id: "rename", name: "Rename", sign: "pen" as const, isLeading: true as const }] : []),
    { id: "download", name: "Download", sign: "forward" as const },
    ...(mayWrite ? [{ id: "trash", name: "Move to the trash", sign: "trash" as const, isBad: true }] : []),
  ];
  const choose = (id: string) => {
    if (id === "rename") writeTitle();
    else if (id === "download") void download({ name: key, version }, file?.name ?? title);
    else if (id === "trash") void trash();
  };
  return <PageMenu more={more} onMore={choose} />;
}
