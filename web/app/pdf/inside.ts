// Runs only inside of the closed frame, which `crates/review/page/pdf.html` begins. The frame has no address of ours, no
// network and no way to a key, so whatever a harmful file does to the reader stays in there.
import { AnnotationMode, getDocument, PasswordException, PDFWorker, RenderingCancelledException, TextLayer, type PDFDocumentProxy, type PDFPageProxy, type RenderTask } from "pdfjs-dist/build/pdf.min.mjs";

import looks from "./inside.css?inline";
import type { Given, Lack, Part, Told } from "./told.ts";

/** A PDF counts in points, and a browser in its own. */
const LARGE = 96 / 72;
/** Above this many dots a drawing takes too much memory. It is then a little less sharp. */
const MOST_DOTS = 16_000_000;

const { data, ports } = (globalThis as unknown as { given: MessageEvent<Given> }).given;
const say = (told: Told) => ports[0]?.postMessage(told);

/** What this file needs beside the reader: how some letters look or are numbered, and how some pictures are packed. The app
 * has it, and gives each part once. */
const parts = new Map<string, { bytes: Promise<ArrayBuffer | undefined>; come: (bytes: ArrayBuffer | undefined) => void }>();
ports[0]!.onmessage = ({ data: { what, bytes } }: MessageEvent<Part>) => parts.get(what)?.come(bytes);

function want(what: string): Promise<ArrayBuffer | undefined> {
  const asked = parts.get(what);
  if (asked) return asked.bytes;
  let come: (bytes: ArrayBuffer | undefined) => void = () => undefined;
  const bytes = new Promise<ArrayBuffer | undefined>((done) => (come = done));
  parts.set(what, { bytes, come });
  say({ is: "wants", what });
  return bytes;
}

class Parts {
  async fetch({ kind, filename }: { kind: string; filename: string }): Promise<Uint8Array> {
    const bytes = await want(filename);
    // The reader takes away what it gets, and another page can need it too.
    if (bytes) return new Uint8Array(bytes.slice(0));
    say({ is: "lacks", what: (kind === "wasmUrl" ? "pictures" : "letters") satisfies Lack });
    throw new Error(`${filename} is not here`);
  }
}

/** One page. It is drawn when it comes into sight, and forgotten when it is far away. */
class Leaf {
  readonly box = document.createElement("section");
  readonly #page: Promise<PDFPageProxy>;
  #drawing: RenderTask | undefined;
  #wide = 0;

  constructor(pages: PDFDocumentProxy, at: number) {
    this.#page = pages.getPage(at);
    this.box.setAttribute("aria-label", `Page ${at} of ${pages.numPages}`);
  }

  async place(): Promise<void> {
    const { width, height } = (await this.#page).getViewport({ scale: LARGE });
    this.box.style.width = `${width}px`;
    this.box.style.aspectRatio = `${width} / ${height}`;
  }

  async draw(): Promise<void> {
    const wide = this.box.clientWidth;
    if (!wide || wide === this.#wide) return;
    this.forget();
    this.#wide = wide;
    const page = await this.#page;
    if (this.#wide !== wide) return;
    const scale = wide / page.getViewport({ scale: 1 }).width;
    const seen = page.getViewport({ scale });
    const sharp = Math.min(Math.max(devicePixelRatio, 1.5), Math.sqrt(MOST_DOTS / (seen.width * seen.height)));
    const canvas = document.createElement("canvas");
    canvas.width = Math.floor(seen.width * sharp);
    canvas.height = Math.floor(seen.height * sharp);
    const words = document.createElement("div");
    words.className = "words";
    words.style.setProperty("--total-scale-factor", String(scale));
    this.box.replaceChildren(canvas, words);
    this.#drawing = page.render({ canvas, viewport: page.getViewport({ scale: scale * sharp }), annotationMode: AnnotationMode.ENABLE });
    await this.#drawing.promise;
    // The reader leaves out a picture that it cannot unpack, and says so nowhere else.
    for (const [, held] of page.objs) if (held === null) say({ is: "lacks", what: "pictures" });
    await new TextLayer({ textContentSource: page.streamTextContent(), container: words, viewport: seen }).render();
  }

  forget(): void {
    this.#drawing?.cancel();
    this.#drawing = undefined;
    this.#wide = 0;
    this.box.replaceChildren();
  }
}

async function open({ reads, file }: Given): Promise<void> {
  const style = document.createElement("style");
  style.textContent = looks;
  document.head.append(style);
  // Chrome begins a module without an address of its own only from an address that holds all of it.
  const worker = new Worker(`data:text/javascript,${encodeURIComponent(reads)}`, { type: "module" });
  worker.addEventListener("error", () => say({ is: "not", why: "not come" }));
  const pages = await getDocument({ data: new Uint8Array(file), worker: PDFWorker.create({ port: worker }), BinaryDataFactory: Parts, useWorkerFetch: false, enableXfa: false, verbosity: 0 }).promise;
  const leaves = Array.from({ length: pages.numPages }, (_, at) => new Leaf(pages, at + 1));
  await Promise.all(leaves.map((leaf) => leaf.place()));
  document.body.append(...leaves.map(({ box }) => box));
  say({ is: "open", pages: leaves.length });

  const draw = async (leaf: Leaf) => {
    try {
      await leaf.draw();
    } catch (why) {
      if (why instanceof RenderingCancelledException) return;
      say({ is: "lacks", what: "pictures" });
    }
    say({ is: "drawn" });
  };
  const leafOf = new Map(leaves.map((leaf) => [leaf.box as Element, leaf]));
  const inSight = new Set<Leaf>();
  const eye = new IntersectionObserver(
    (all) => {
      for (const { target, isIntersecting } of all) {
        const leaf = leafOf.get(target);
        if (!leaf) continue;
        if (isIntersecting) {
          inSight.add(leaf);
          void draw(leaf);
        } else if (inSight.delete(leaf)) leaf.forget();
      }
    },
    { rootMargin: "100% 0px" },
  );
  leaves.forEach(({ box }) => eye.observe(box));
  new ResizeObserver(() => {
    say({ is: "high", by: document.body.getBoundingClientRect().height });
    inSight.forEach((leaf) => void draw(leaf));
  }).observe(document.body);
}

open(data).catch((why: unknown) => say({ is: "not", why: why instanceof PasswordException ? "locked" : "damaged" }));
