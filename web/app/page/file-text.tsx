import { useEffect, useMemo, useState } from "react";

import type { FileOpened, FileSaved } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { whereTo } from "../folder/index.tsx";
import { addressOf, Waiting } from "../frame/index.tsx";
import { touchedBy } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import type { Writing } from "./editor/index.tsx";
import type { Server, Stored } from "./editor/writing.ts";
import { makePage } from "./making.ts";
import { type Editor, useEditor } from "./own-text.ts";
import { PartOfPage } from "./part.tsx";

type Which = { of: string; path: string };

/** A file has no title of its own. If its first heading only says again what stands above it, the editor leaves it out. */
export function storedFile({ version, doc, links, links_unknown }: FileOpened, without: string): Stored {
  const first = doc.content?.find(({ type }) => type !== "front");
  const words = first?.type === "heading" ? (first.content ?? []).map(({ text }) => text ?? "").join("").trim() : "";
  return { version, doc, title: words.toLowerCase() === without.toLowerCase() ? words : "", ...(!links_unknown && { links }) };
}

/** Where the editor reads such a file and saves it. Each save is a version of the whole folder. */
export const serverOf = (space: Pick<Space, "act" | "fileAsStored">, { of, path }: Which, without: string): Server => ({
  save: async (saw, left) => storedFile(await space.act<FileSaved>("/v1/do/page.file.save", { key: of, path, saw, left }, touchedBy(of)), without),
  read: async () => storedFile(await space.fileAsStored(of, path), without),
});

type Now = { writing?: Writing; file?: FileOpened; why?: unknown };

/** The text of a file, from the server letter by letter. What was not saved when it was last here stands in it. */
function useFileText(space: Space, { of, path }: Which, without: string, version: number, editor: Editor | undefined): Now {
  const [now, setNow] = useState<Now>({});
  const { writing } = now;
  useEffect(() => {
    if (!editor || (writing && writing.version >= version)) return;
    let isOver = false;
    space.fileAsStored(of, path).then(
      (file) => {
        if (isOver) return;
        if (writing) return writing.heard(storedFile(file, without));
        const id = `${of}#${path}`;
        const before = space.keptAt(id);
        const own = before instanceof editor.Writing && !before.isSaved ? before : new editor.Writing(storedFile(file, without), serverOf(space, { of, path }, without));
        if (own === before) own.heard(storedFile(file, without));
        else space.keep(id, own);
        setNow({ writing: own, file });
      },
      (why: unknown) => {
        if (!isOver && !writing) setNow({ why });
      },
    );
    return () => {
      isOver = true;
    };
  }, [space, of, path, without, version, writing, editor]);
  useEffect(() => () => writing?.now(), [writing]);
  return now;
}

const nothing = () => undefined;
/** One file of a page that is a folder, to read and to write in, as each page is. */
export function FileText({ of, path, version, without }: Which & { version: number; without: string }) {
  const space = useSpace();
  const { go } = useGoing();
  const { say, tell } = useTelling();
  const { part: editor, why: whyNoEditor } = useEditor(true);
  const { writing, file, why } = useFileText(space, { of, path }, without, version, editor);
  const links = file?.links;
  const known = useMemo(() => ({ links: links ?? {}, values: [] }), [links]);
  const whyNot = whyNoEditor ?? why;
  if (whyNot !== undefined) return <p role="alert">{whyOf(whyNot)}</p>;
  if (!writing || !editor || !links) return <Waiting why={undefined} />;
  const open = (link: string) => {
    const to = Object.hasOwn(links, link) ? links[link] : undefined;
    const way = to && whereTo(to);
    if (way) go(way);
    else tell("There is no page with this name yet.");
  };
  return (
    <editor.PageText
      writing={writing}
      writes={file.writes}
      opensAll
      known={known}
      onGo={(one) => go(addressOf(one.key, one))}
      say={(says) => say({ says })}
      onOpen={open}
      onMake={(title) => makePage(space, title, "")}
      tab={0}
      onTabs={nothing}
      onParts={nothing}
      beyond={{ onPage: undefined, onProperty: undefined, onTab: nothing, onAdded: (undo) => say({ says: "Added to the text.", undo }) }}
      drawPart={({ part, acts }) => <PartOfPage part={part} page={of} links={links} acts={acts} />}
    />
  );
}
