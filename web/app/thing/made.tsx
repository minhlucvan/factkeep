import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";

import type { FileInfo, ScriptKind } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { coming } from "../on-need.ts";
import { HtmlFrame } from "../trusted/index.tsx";
import { Refusal } from "../../client/wire.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { large, nameOf, sentence, whyOf } from "../words.ts";

/** A page or a file that lies in a version, and in a folder where in it. */
export type Lies = { name: string; version: number; path?: string };
type Own = { at: Lies; /** Says that a person could look at it. */ onRead?: (() => void) | undefined; /** Says that nobody can see anything of it here. */ onHidden?: (() => void) | undefined };

/** A page that an agent made or somebody put in, or a drawing. A page in HTML has its trust line; a drawing stands in a
 * closed frame: no scripts, no forms, no network and no way out. */
export function MadePage(own: Own & { /** The name of a drawing. */ drawing?: string | undefined; /** Who put this file in. */ by?: string | undefined; /** What stands there if the server does not open it in the frame. */ instead?: ReactNode; /** What stands below the page. */ children?: ReactNode; /** A page in HTML, which may run its scripts when trusted. */ kind?: ScriptKind | undefined }) {
  if (own.kind) {
    return (
      <HtmlFrame
        at={{ name: own.at.name, version: own.at.version, ...(own.at.path !== undefined && { path: own.at.path }) }}
        kind={own.kind}
        by={own.by}
        title={own.drawing ?? (own.by ? "The page" : "The page that an agent made")}
        onRead={own.onRead}
        instead={own.instead}
      >
        {own.children}
      </HtmlFrame>
    );
  }
  return <ClosedPage {...own} />;
}

/** A drawing, or a page in HTML that is not trusted yet: a closed frame, with its words. */
function ClosedPage({ at: { name, version, path }, drawing, by, instead, children, onRead }: Own & { /** The name of a drawing. */ drawing?: string | undefined; /** Who put this file in. */ by?: string | undefined; /** What stands there if the server does not open it in the frame. */ instead?: ReactNode; /** What stands below the page. */ children?: ReactNode }) {
  const { me } = useSpace();
  const space = useSpace();
  const { before } = useGoing().place;
  const frame = useRef<HTMLIFrameElement>(null);
  const [isLeft, setLeft] = useState(false);
  const [why, setWhy] = useState("");
  const [isClosed, setClosed] = useState(false);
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
      if (instead && error instanceof Refusal && error.status === 400) setClosed(true);
      else setWhy(whyOf(error));
    }
    // It is a new one with each drawing.
  }, [space, before, name, version, path]);
  useEffect(() => void open(), [open]);
  const loaded = () => {
    if (!frame.current?.src) return;
    if (isOurs.current) onRead?.();
    else setLeft(true);
    isOurs.current = false;
  };
  if (isClosed) return instead;
  if (why) return <p role="alert">{sentence(why)}</p>;
  return (
    <>
      {drawing === undefined && <p className="soft small">{by ? `${by === me.name ? "You" : nameOf(by)} put this page in.` : "An agent made this page."} It is shown without scripts, forms or network.</p>}
      {isLeft && (
        <p role="status">
          Links do not open in here. <Button onClick={() => void open()}>Show the page again</Button>
        </p>
      )}
      <iframe ref={frame} className="made-page" sandbox="" title={drawing ?? (by ? "The page" : "The page that an agent made")} referrerPolicy="no-referrer" onLoad={loaded} />
      {children}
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
const useFiles = coming(() => import("../files/index.tsx"));

/** How the app shows a file that a browser cannot show by itself. With `any` nobody knows before it is read. */
type By = "pdf" | "office" | "text" | "table" | "page" | "any";
/** One from before says only that it is a file, and then its name says more. */
export function shownBy({ name, media }: Pick<FileInfo, "name" | "media">): By | undefined {
  if (media === "application/pdf") return "pdf";
  if (/^application\/(vnd\.openxmlformats-officedocument|vnd\.ms-|msword)/.test(media)) return "office";
  if (/^(audio|video|image|font)\//.test(media)) return undefined;
  if (/\.pdf$/i.test(name)) return "pdf";
  if (/\.(xls|doc|ppt)[xmb]?$/i.test(name)) return "office";
  const kind = kindOf(media === "application/octet-stream" ? name : media);
  return kind === "CSV" || /\.[ct]sv$/i.test(name) ? "table" : kind === "a web page" ? "page" : kind === "text" || kindOf(name) === "text" ? "text" : "any";
}

type Shown = Own & { size?: number | undefined; since?: number | null | undefined; aim?: string | undefined; title: string; isOther?: boolean; onTold?: (() => void) | undefined };
/** What stands in a PDF, in a file of Office or in a plain text. */
export function Inside({ at, by, size = 0, since, aim, title, isOther = false, onRead, onTold, onHidden }: Shown & { by: Exclude<By, "page"> | "source" }) {
  const { part: pdf, why: whyNoPdf } = usePdf(by === "pdf");
  const { part: files, why: whyNoFiles } = useFiles(by !== "pdf");
  if (by === "pdf" && pdf) return <pdf.Pdf at={at} title={title} onRead={onRead} onHidden={onHidden} />;
  if (by === "office" && files) return <files.Office at={at} since={since} aim={aim} isOther={isOther} onRead={onRead} onTold={onTold} onHidden={onHidden} />;
  if (by !== "pdf" && by !== "office" && files) return <files.Plain at={at} as={by} size={size} since={since} aim={aim} isOther={isOther} onRead={onRead} onTold={onTold} onHidden={onHidden} />;
  return whyNoPdf || whyNoFiles ? <p role="alert">This part of the app did not come. Load the page again.</p> : <p className="soft">Opening…</p>;
}

/** Any other file is named, and a person takes it to their computer to look at it. `who` put this version in. */
export function MadeFile({ at, file: { name, media, size, show, only_bytes = false }, who, since, aim, title, onRead, onTold, onHidden }: Own & { file: FileInfo; who?: string | undefined; since?: number | null | undefined; aim?: string | undefined; title: string; onTold?: (() => void) | undefined }) {
  // A web page is one whether or not the server says already that it can be framed.
  const isPage = shownBy({ name, media }) === "page";
  const isDrawn = !isPage && (show === "frame" || show === "image");
  const by = isDrawn ? undefined : shownBy({ name, media });
  const isHidden = !by && !isDrawn;
  const kind = kindOf(media === "application/octet-stream" ? name : media);
  useEffect(() => {
    if (!isHidden) return;
    onHidden?.();
    onRead?.();
    // It is told once, and each of them is a new one with each drawing.
  }, [isHidden]);
  const inside = { at, size, since, aim, title, isOther: only_bytes, onTold };
  return (
    <>
      <About at={at} name={name} isNamed={title === name} kind={kind} size={size} />
      {by === "page" ? (
        <MadePage at={at} by={who} kind="page" onRead={onRead} instead={<SourceOnly {...inside} onRead={onRead} onHidden={onHidden} />}>
          {/* What changed can be out of sight in the page. */}
          {since && <Inside {...inside} by="source" />}
        </MadePage>
      ) : by && <Inside {...inside} by={by} onRead={onRead} onHidden={onHidden} />}
      {isDrawn && show === "frame" && <MadePage at={at} by={who} drawing={/^image\//.test(media) ? title : undefined} onRead={onRead} />}
      {isDrawn && show === "image" && <Picture at={at} title={title} onRead={onRead} />}
      {isHidden && <p role="alert">This file cannot be shown here.</p>}
    </>
  );
}

/** A web page that the server does not open in the closed frame. Drawing it in the app itself would let it act there. */
const SourceOnly = (own: Shown) => (
  <>
    <p className="soft small">This web page cannot be drawn here. This is its source.</p>
    <Inside {...own} by="text" />
  </>
);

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
  [/^text\/(csv|tab-separated-values)|\.[ct]sv$/i, "CSV"],
  [/^text\/html|\.html?$/i, "a web page"],
  [/^text\/|^application\/(json|xml|yaml|toml|x-yaml|x-ndjson)|\.(txt|text|md|markdown|log|jsonl?|ya?ml|toml|xml|ini|conf|cfg|sql|srt|vtt|css|js|ts|py|sh|rs)$/i, "text"],
];
/** What people call this type of file, or a file with this name. */
export const kindOf = (media: string): string => KINDS.find(([type]) => type.test(media))?.[1] ?? "a file";

export function sizeOf(size: number): string {
  if (size < 1000) return `${size} bytes`;
  const [many, unit] = size < 1e6 ? [size / 1e3, "KB"] : [size / 1e6, "MB"];
  return `${many.toLocaleString("en-GB", { maximumFractionDigits: many < 10 ? 1 : 0 })} ${unit}`;
}
