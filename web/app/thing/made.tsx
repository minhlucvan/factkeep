import { useCallback, useEffect, useRef, useState } from "react";

import type { FileInfo } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { coming } from "../on-need.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { large, sentence, whyOf } from "../words.ts";

/** A page or a file that lies in a version, and in a folder where in it. */
export type Lies = { name: string; version: number; path?: string };
type Own = { at: Lies; /** Says that a person could look at it. */ onRead?: (() => void) | undefined };

/** A page that an agent made, or a drawing. It stands in a closed frame: no scripts, no forms, no network and no way out. */
export function MadePage({ at: { name, version, path }, drawing, onRead }: Own & { /** The name of a drawing. */ drawing?: string | undefined }) {
  const space = useSpace();
  const { before } = useGoing().place;
  const frame = useRef<HTMLIFrameElement>(null);
  const [isLeft, setLeft] = useState(false);
  const [why, setWhy] = useState("");
  // A load that was asked for is ours. Any other means that a link was pressed: it was blocked, and that leaves the frame empty.
  const isOurs = useRef(false);
  const open = useCallback(async () => {
    setLeft(false);
    try {
      const address = await space.framed(name, version, path);
      if (!frame.current) return;
      isOurs.current = true;
      frame.current.src = before + address;
    } catch (error) {
      setWhy(whyOf(error));
    }
  }, [space, before, name, version, path]);
  useEffect(() => void open(), [open]);
  const loaded = () => {
    if (!frame.current?.src) return;
    if (isOurs.current) onRead?.();
    else setLeft(true);
    isOurs.current = false;
  };
  if (why) return <p role="alert">{sentence(why)}</p>;
  return (
    <>
      {drawing === undefined && <p className="soft small">An agent made this page. It is shown without scripts, forms or network.</p>}
      {isLeft && (
        <p role="status">
          Links do not open in here. <Button onClick={() => void open()}>Show the page again</Button>
        </p>
      )}
      <iframe ref={frame} className="made-page" sandbox="" title={drawing ?? "The page that an agent made"} referrerPolicy="no-referrer" onLoad={loaded} />
    </>
  );
}

/** A picture, as it lies there. */
export function Picture({ at: { name, version, path }, title, onRead }: Own & { title: string }) {
  const space = useSpace();
  const [address, setAddress] = useState<string>();
  const [why, setWhy] = useState("");
  useEffect(() => {
    let [own, isOver] = [undefined as string | undefined, false];
    space.file(name, version, path).then(
      (file) => {
        if (isOver) return;
        own = URL.createObjectURL(file);
        setAddress(own);
      },
      (error: unknown) => !isOver && setWhy(whyOf(error)),
    );
    return () => {
      isOver = true;
      if (own) URL.revokeObjectURL(own);
    };
  }, [space, name, version, path]);
  if (why) return <p role="alert">{sentence(why)}</p>;
  if (!address) return <p className="soft">Opening…</p>;
  return <img className="made-picture" src={address} alt={title} onLoad={onRead} onError={() => setWhy("This file says that it is a picture, but it cannot be shown as one.")} />;
}

const usePdf = coming(() => import("../pdf/index.tsx"));
const useOffice = coming(() => import("../files/index.tsx"));

/** Which part of the app shows a file that a browser cannot show by itself. One from before says only that it is a file, and
 * then its name says more. */
export function shownBy({ name, media }: Pick<FileInfo, "name" | "media">): "pdf" | "office" | undefined {
  if (media === "application/pdf") return "pdf";
  if (/^application\/(vnd\.openxmlformats-officedocument|vnd\.ms-|msword)/.test(media)) return "office";
  if (media !== "application/octet-stream") return undefined;
  if (/\.pdf$/i.test(name)) return "pdf";
  return /\.(xls|doc|ppt)[xmb]?$/i.test(name) ? "office" : undefined;
}

/** What stands in a PDF or in a file of Office. */
export function Inside({ at, by, since, aim, title, isOther = false, onRead, onTold }: Own & { by: "pdf" | "office"; since?: number | null | undefined; aim?: string | undefined; title: string; isOther?: boolean; onTold?: (() => void) | undefined }) {
  const { part: pdf, why: whyNoPdf } = usePdf(by === "pdf");
  const { part: office, why: whyNoOffice } = useOffice(by === "office");
  if (by === "pdf" && pdf) return <pdf.Pdf at={at} title={title} onRead={onRead} />;
  if (by === "office" && office) return <office.Office at={at} since={since} aim={aim} isOther={isOther} onRead={onRead} onTold={onTold} />;
  return whyNoPdf || whyNoOffice ? <p role="alert">This part of the app did not come. Load the page again.</p> : <p className="soft">Opening…</p>;
}

/** Any other file is named, and a person takes it to their computer to look at it. */
export function MadeFile({ at, file: { name, media, size, show, only_bytes = false }, since, aim, title, onRead, onTold }: Own & { file: FileInfo; since?: number | null | undefined; aim?: string | undefined; title: string; onTold?: (() => void) | undefined }) {
  const by = shownBy({ name, media });
  const isShown = by !== undefined || show === "frame" || show === "image";
  const kind = kindOf(media === "application/octet-stream" ? name : media);
  useEffect(() => {
    if (!isShown) onRead?.();
    // It is told once, and `onRead` is a new one with each drawing.
  }, [isShown]);
  return (
    <>
      <About at={at} name={name} isNamed={title === name} kind={kind} size={size} />
      {by && <Inside at={at} by={by} since={since} aim={aim} title={title} isOther={only_bytes} onRead={onRead} onTold={onTold} />}
      {show === "frame" && <MadePage at={at} drawing={/^image\//.test(media) ? title : undefined} onRead={onRead} />}
      {show === "image" && <Picture at={at} title={title} onRead={onRead} />}
    </>
  );
}

/** What a file is, and the way to have it. */
export const About = ({ at, name, isNamed = false, kind, size }: { at: Lies; name: string; /** Whether its name stands above already. */ isNamed?: boolean; kind: string; size?: number | undefined }) => (
  <p className="soft made-about">
    <span>
      {isNamed ? (
        large(kind)
      ) : (
        <>
          <bdi>{name}</bdi>, {kind}
        </>
      )}
      {size !== undefined && `, ${sizeOf(size)}`}
      {(kind === "Word" || kind === "PowerPoint") && ", simple view"}
    </span>
    <Download at={at} name={name} />
  </p>
);

/** Saves it on the computer of this person. */
export function useDownload(): (at: Lies, name: string) => Promise<void> {
  const space = useSpace();
  const { tell } = useTelling();
  return async ({ name: key, version, path }, name) => {
    try {
      const address = URL.createObjectURL(await space.file(key, version, path));
      const link = document.createElement("a");
      link.href = address;
      link.download = name.replace(/[/\\]/g, "_");
      link.click();
      setTimeout(() => URL.revokeObjectURL(address), 60_000);
    } catch (error) {
      tell(whyOf(error));
    }
  };
}

function Download({ at, name }: { at: Lies; name: string }) {
  const save = useDownload();
  return (
    <Button kind="quiet" onClick={() => void save(at, name)}>
      Download
    </Button>
  );
}

const KINDS: readonly (readonly [RegExp, string])[] = [
  [/spreadsheet|ms-excel|\.xls[xmb]?$/i, "Excel"],
  [/wordprocessing|msword|\.doc[xm]?$/i, "Word"],
  [/presentation|powerpoint|\.ppt[xm]?$/i, "PowerPoint"],
  [/pdf$/i, "PDF"],
  [/^image\//, "a picture"],
  [/^text\/html/, "a web page"],
  [/^text\//, "text"],
];
/** What people call this type of file, or a file with this name. */
export const kindOf = (media: string): string => KINDS.find(([type]) => type.test(media))?.[1] ?? "a file";

export function sizeOf(size: number): string {
  if (size < 1000) return `${size} bytes`;
  const [many, unit] = size < 1e6 ? [size / 1e3, "KB"] : [size / 1e6, "MB"];
  return `${many.toLocaleString("en-GB", { maximumFractionDigits: many < 10 ? 1 : 0 })} ${unit}`;
}
