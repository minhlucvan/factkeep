import type { JSONContent } from "@tiptap/core";
import type { Node as Part } from "@tiptap/pm/model";
import { EditorState, type Transaction } from "@tiptap/pm/state";

import { later as soon, waitAfter, type Later } from "../../../client/later.ts";
import { Refusal } from "../../../client/wire.ts";
import { MOMENT, tellCame } from "./came.ts";
import { Follow, type Change, type Clash, type Left } from "./follow.ts";
import { LAID } from "./keys.ts";
import { asLinks, asWords, type Links } from "./links.ts";
import { schema } from "./schema.ts";

/** The text of a page as the server has it. Version 0 says that there is no page yet. */
export type Stored = { version: number; doc: JSONContent; links?: Links };

export type Server = {
  /** Gives the server what stands here, and gives back what it has after that. */
  save: (saw: number, left: Left[]) => Promise<Stored>;
  /** What the server has now. */
  read: () => Promise<Stored>;
};

export type Told = {
  /** `waits`: the person has just written. `away`: no answer came, and it tries again by itself. `refused`: the server
   * said no, and it tries again when the person writes on. */
  is: "saved" | "waits" | "sends" | "away" | "refused";
  why?: unknown;
  /** Both changed the same part. Nothing is saved until the person chooses. */
  clash?: Clash;
};

/** Where the text is shown. */
export type Screen = { readonly state: EditorState; dispatch: (tr: Transaction) => void; readonly composing: boolean };

/** So long after the last key it saves. */
const PAUSE = 1_000;
/** ProseMirror needs a moment after the last key of a letter until its document has it. */
const SETTLES = 50;

const isEmpty = (part: Part | undefined): boolean => part?.type.name === "paragraph" && !part.childCount;

/** The text of one page while a person writes in it: saves it, and takes what others change.
 *
 * It outlives the page on the screen. Whoever goes to another page, or whose login ends, has lost nothing: it saves what is
 * left, and gives it back when the page opens again. While a letter is put together it reads nothing and draws nothing. */
export class Writing {
  readonly #follow: Follow;
  readonly #server: Server;
  readonly #later: Later;
  readonly #watchers = new Set<() => void>();
  #screen: Screen | undefined;
  /** The text while no screen shows it. */
  #rest: EditorState;
  #news: Stored | undefined;
  #is: Told["is"] = "saved";
  #why: unknown;
  #wantsSave = false;
  #tries = 0;
  /** Only the last one who waits goes on. */
  #turn = 0;
  #isOver = false;
  /** So often something of someone else came in. */
  #came = 0;
  #told: Told = { is: "saved" };

  constructor(page: Stored, server: Server, later: Later = soon) {
    const parts = partsOf(page);
    this.#follow = new Follow(page.version, parts);
    this.#rest = withRoom(EditorState.create({ schema, doc: schema.topNodeType.create(null, parts) }));
    this.#server = server;
    this.#later = later;
  }

  get told(): Told {
    return this.#told;
  }
  get isSaved(): boolean {
    return this.#is === "saved" && !this.#told.clash;
  }
  get doc(): Part {
    return this.#state.doc;
  }

  watch(tell: () => void): () => void {
    const mine = () => tell();
    this.#watchers.add(mine);
    return () => void this.#watchers.delete(mine);
  }

  /** From now on the text stands on this screen, until what comes back is called. */
  show(screen: Screen): () => void {
    this.#screen = screen;
    this.#go();
    return () => {
      if (this.#screen !== screen) return;
      if (!this.#isOver) this.#rest = EditorState.create({ schema, doc: screen.state.doc });
      this.#screen = undefined;
      this.now();
    };
  }

  /** The person changed something. */
  changed(): void {
    if (this.#isOver) return;
    this.#tries = 0;
    if (this.#is !== "sends") this.#say("waits");
    this.#wait(PAUSE);
  }

  /** The last key of a letter came. */
  settled(): void {
    this.#later(SETTLES, () => this.#go());
  }

  /** Someone else changed the page, or this person did in another tab. */
  heard(page: Stored): void {
    if (page.version <= Math.max(this.#follow.version, this.#news?.version ?? 0)) return;
    this.#news = page;
    this.#go();
  }

  /** Saves at once, for whoever leaves. */
  now(): void {
    if (this.isSaved) return;
    this.#wantsSave = true;
    this.#go();
  }

  choose(whose: "mine" | "theirs"): void {
    if (this.#screen?.composing) return;
    const [clash] = this.#look().clashes;
    if (!clash) return;
    if (whose === "theirs") this.#lay([{ ...clash, parts: clash.theirs }]);
    else this.#follow.shown([clash]);
    this.#wantsSave = true;
    this.#go();
  }

  /** This person may not see the page any more. */
  forget(): void {
    this.#isOver = true;
    this.#news = undefined;
    this.#rest = EditorState.create({ schema });
    this.#say("saved");
  }

  get #state(): EditorState {
    return this.#screen?.state ?? this.#rest;
  }
  /** An empty page has a place to write in, and that is no part of it. */
  #mine(): Part[] {
    const all = this.#state.doc.content.content.slice();
    const blocks = all.filter(({ type }) => type.name !== "front");
    return blocks.length === 1 && isEmpty(blocks[0]) ? all.slice(0, -1) : all;
  }
  #look() {
    return this.#follow.look(this.#mine());
  }

  /** Does what waits, unless a letter is being put together, or a save is on its way. Their end calls this again. */
  #go(): void {
    if (this.#isOver || this.#screen?.composing || this.#is === "sends") return;
    if (this.#news) this.#follow.heard(this.#news.version, partsOf(this.#news));
    this.#news = undefined;
    const mine = this.#mine();
    if (!this.#follow.isTouched(mine)) {
      this.#lay(this.#follow.look(mine).changes);
      this.#wantsSave = false;
      return this.#say("saved");
    }
    const { clashes, left } = this.#look();
    if (!this.#wantsSave || clashes.length) return this.#say(this.#is === "saved" ? "waits" : this.#is);
    void this.#send(this.#mine(), left);
  }

  async #send(sent: Part[], left: Left[]): Promise<void> {
    this.#wantsSave = false;
    this.#say("sends");
    try {
      const page = await this.#server.save(
        this.#follow.version,
        left.map((one) => ("node" in one ? { ...one, node: asWords(one.node) } : one)),
      );
      if (this.#isOver) return;
      this.#follow.saved(sent, page.version, partsOf(page));
      this.#tries = 0;
      this.#is = "waits";
    } catch (why) {
      if (this.#isOver) return;
      return this.#failed(why);
    }
    this.#go();
  }

  #failed(why: unknown): void {
    this.#wantsSave = true;
    if (why instanceof Refusal && (why.code === "both" || why.code === "exists")) {
      this.#is = "waits";
      this.#again();
      // With what the others wrote, it asks the person or finds that both fit.
      this.#server.read().then(
        (page) => this.heard(page),
        () => undefined,
      );
      return this.#say("waits");
    }
    // A login that ended comes back, and everything else that passes too.
    if (!(why instanceof Refusal) || why.isPassing || why.status === 401) {
      this.#is = "away";
      this.#again();
      return this.#say("away", why);
    }
    this.#wantsSave = false;
    this.#say("refused", why);
  }

  #again(): void {
    this.#wait(waitAfter(++this.#tries));
  }

  #wait(ms: number): void {
    const turn = ++this.#turn;
    this.#later(ms, () => {
      if (turn !== this.#turn) return;
      this.#wantsSave = true;
      this.#go();
    });
  }

  #say(is: Told["is"], why: unknown = is === this.#is ? this.#why : undefined): void {
    this.#is = is;
    this.#why = why;
    const clash = this.#isOver ? undefined : this.#look().clashes[0];
    this.#told = { is, ...(why !== undefined && { why }), ...(clash && { clash }) };
    for (const tell of [...this.#watchers]) tell();
  }

  /** Undoing takes back only what this person did. */
  #lay(changes: readonly Change[]): void {
    if (!changes.length) return;
    const { tr, doc } = this.#state;
    const came: { from: number; to: number; after: number }[] = [];
    const starts = [0];
    doc.forEach((part, at) => starts.push(at + part.nodeSize));
    for (const { from, to, parts } of changes.toReversed()) {
      tr.replaceWith(starts[from]!, starts[to]!, [...parts]);
      let at = starts[from]!;
      for (const part of parts) came.push({ from: at, to: (at += part.nodeSize), after: tr.steps.length });
    }
    const last = tr.doc.lastChild;
    if (!last || last.type.name === "front") tr.insert(tr.doc.content.size, schema.nodes["paragraph"]!.create());
    tr.setMeta("addToHistory", false).setMeta(LAID, true);
    const turn = ++this.#came;
    tellCame(tr, { turn, came: came.map(({ from, to, after }) => ({ from: tr.mapping.slice(after).map(from), to: tr.mapping.slice(after).map(to, -1) })) });
    const goes = () => {
      if (this.#screen?.composing) return this.#later(MOMENT, goes);
      this.#screen?.dispatch(tellCame(this.#screen.state.tr, { goes: turn }));
    };
    this.#later(MOMENT, goes);
    if (this.#screen) this.#screen.dispatch(tr);
    else this.#rest = this.#rest.apply(tr);
    this.#follow.shown(changes);
  }
}

const partsOf = ({ doc, links }: Stored): Part[] => schema.nodeFromJSON(asLinks(doc, links)).content.content.slice();

/** The same with a place to write in, if there is none. */
export function withRoom(state: EditorState): EditorState {
  const last = state.doc.lastChild;
  if (last && last.type.name !== "front") return state;
  return state.apply(state.tr.insert(state.doc.content.size, schema.nodes["paragraph"]!.create()));
}
