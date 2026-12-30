import type { JSONContent } from "@tiptap/core";
import type { Node as Part } from "@tiptap/pm/model";
import { EditorState, type Transaction } from "@tiptap/pm/state";

import { later as soon, waitAfter, type Later } from "../../../client/later.ts";
import { Refusal } from "../../../client/wire.ts";
import { MOMENT, tellCame } from "./came.ts";
import { Follow, taking, type Change, type Clash, type Left } from "./follow.ts";
import { LAID } from "./keys.ts";
import { withLines } from "./lines.ts";
import { asLinks, asWords, type Links } from "./links.ts";
import { isUnseen, schema } from "./schema.ts";
import { asLine, lineOf, withTitle } from "./title.ts";

/** The text of a page as the server has it. Version 0 says that there is no page yet. */
export type Stored = { version: number; title: string; doc: JSONContent; links?: Links };

export type Server = {
  /** Gives the server what stands here, and gives back what it has after that. */
  save: (saw: number, left: Left[], title?: string) => Promise<Stored>;
  /** What the server has now. */
  read: () => Promise<Stored>;
};

export type Told = {
  /** `waits`: the person has just written. `away`: no answer came, and it tries again by itself. `refused`: the server
   * said no, and it tries again when the person writes on. */
  is: "saved" | "waits" | "sends" | "away" | "refused";
  why?: unknown;
  /** Why the last words are not saved. It stays while it tries again, so that nobody hears it anew each time. */
  trouble?: { is: "away" | "refused"; why: unknown };
  title: string;
  /** Both changed the same part. Nothing is saved until the person chooses. */
  clash?: Clash;
  /** Both gave the page another title. This waits for the person too. */
  titles?: { mine: string; theirs: string };
};

/** Where the text is shown. */
export type Screen = {
  readonly state: EditorState;
  dispatch: (tr: Transaction) => void;
  /** Something is not finished: a letter that is put together, or parts that are carried. `settled` says when it is. */
  readonly composing: boolean;
};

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
  #trouble: Told["trouble"];
  #wantsSave = false;
  #tries = 0;
  /** Only the last one who waits goes on. */
  #turn = 0;
  #isOver = false;
  /** So often something of someone else came in. */
  #came = 0;
  /** What the server has, and what this person wrote in its place. */
  #title: string;
  /** Where the server has the heading that says the title again. */
  #line: { at: number; line: JSONContent } | undefined;
  #typed: string | undefined;
  /** Someone else gave the page another title since this person began with theirs. */
  #isTitleAsked = false;
  /** What was sent and got no answer. Nobody knows whether the server has it, until its page was read again. */
  #unsure: { sent: readonly Part[]; title: string | undefined; isRead: boolean } | undefined;
  #told: Told;

  constructor(page: Stored, server: Server, later: Later = soon) {
    const parts = partsOf(page);
    this.#title = page.title;
    this.#line = lineIn(parts);
    this.#told = { is: "saved", title: page.title };
    const lines = withLines(parts);
    this.#follow = new Follow(page.version, parts, lines);
    this.#rest = withRoom(EditorState.create({ schema, doc: schema.topNodeType.create(null, lines) }));
    this.#server = server;
    this.#later = later;
  }

  get told(): Told {
    return this.#told;
  }
  get isSaved(): boolean {
    return this.#is === "saved" && !this.#told.clash && !this.#told.titles;
  }
  /** The version that the text on the screen begins from. */
  get version(): number {
    return this.#follow.version;
  }
  get doc(): Part {
    return this.#state.doc;
  }

  /** What this person wrote and that is not saved, for whoever cannot write here any more. */
  get unsaved(): readonly Part[] {
    return this.#isOver ? [] : this.#follow.unsaved(this.#mine());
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

  /** The person gives the page another title. An empty one is none. */
  entitle(words: string): void {
    const title = words.replace(/\s+/g, " ").trim();
    if (this.#isOver || !title || title === (this.#typed ?? this.#title)) return;
    this.#typed = title === this.#title ? undefined : title;
    this.changed();
  }

  /** The last key of a letter came. */
  settled(): void {
    this.#later(SETTLES, () => this.#go());
  }

  /** Someone else changed the page, or this person did in another tab. A value of another page can move without a new version
   * of this one. */
  heard(page: Stored): void {
    if (page.version < Math.max(this.#follow.version, this.#news?.version ?? 0)) return;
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
    if (whose === "theirs") this.#lay([taking(clash)]);
    else this.#follow.shown([clash]);
    this.#wantsSave = true;
    this.#go();
  }

  chooseTitle(whose: "mine" | "theirs"): void {
    if (!this.#isTitleAsked) return;
    this.#isTitleAsked = false;
    if (whose === "theirs") this.#typed = undefined;
    this.#wantsSave = true;
    this.#go();
  }

  /** This person may not see the page any more. */
  forget(): void {
    this.#isOver = true;
    this.#news = undefined;
    this.#typed = undefined;
    this.#isTitleAsked = false;
    this.#rest = EditorState.create({ schema });
    this.#say("saved");
  }

  get #state(): EditorState {
    return this.#screen?.state ?? this.#rest;
  }
  /** An empty page has a place to write in, and that is no part of it. */
  #mine(): Part[] {
    const all = this.#state.doc.content.content.slice();
    const blocks = all.filter((part) => !isUnseen(part));
    return blocks.length === 1 && isEmpty(blocks[0]) ? all.slice(0, -1) : all;
  }
  #look() {
    return this.#follow.look(this.#mine());
  }

  /** Does what waits, unless a letter is being put together, or a save is on its way. Their end calls this again. */
  #go(): void {
    if (this.#isOver || this.#screen?.composing || this.#is === "sends") return;
    // The answer to the last save was newer than this.
    if (this.#news && this.#news.version < this.#follow.version) this.#news = undefined;
    // A value that moved is no other text, so it asks nothing of someone who writes there: it comes with their next save.
    if (this.#news?.version === this.#follow.version && this.#follow.isTouched(this.#mine())) this.#news = undefined;
    if (this.#news) {
      const parts = partsOf(this.#news);
      const { version, title } = this.#news;
      // It can be the answer that got lost. Else the same words would come in once more, as those of someone else.
      if (this.#unsure && version > this.#follow.version && this.#follow.isThere(this.#unsure.sent, parts)) this.#follow.saved(this.#unsure.sent, version, parts);
      else this.#follow.heard(version, parts);
      if (this.#typed !== undefined && title !== this.#title && title !== this.#unsure?.title) this.#isTitleAsked = true;
      this.#title = title;
      this.#line = lineIn(parts);
    }
    this.#news = undefined;
    const mine = this.#mine();
    if (this.#typed === this.#title) this.#typed = undefined;
    if (this.#typed === undefined) this.#isTitleAsked = false;
    if (!this.#follow.isTouched(mine) && this.#typed === undefined) {
      this.#lay(this.#follow.look(mine).changes);
      this.#wantsSave = false;
      return this.#say("saved");
    }
    const { clashes, left } = this.#look();
    if (!this.#wantsSave || clashes.length || this.#isTitleAsked) return this.#say(this.#is === "saved" ? "waits" : this.#is);
    void this.#send(this.#mine(), left);
  }

  async #send(sent: Part[], left: Left[]): Promise<void> {
    this.#wantsSave = false;
    this.#say("sends");
    if (this.#unsure && !this.#unsure.isRead) return this.#read(this.#unsure);
    const title = this.#typed;
    const line = title === undefined ? undefined : this.#line;
    // Nobody sees that heading here, so it never clashes: it gets the new title only on its way.
    const all = left.map((one): Left => (line && title !== undefined && "same" in one && one.same === line.at ? { was: line.at, node: lineOf(line.line, title) } : one));
    try {
      const page = await this.#server.save(
        this.#follow.version,
        all.map((one) => ("node" in one ? { ...one, node: asWords(asLine(one.node)) } : one)),
        title,
      );
      if (this.#isOver) return;
      this.#unsure = undefined;
      const parts = partsOf(page);
      this.#follow.saved(sent, page.version, parts);
      this.#title = page.title;
      this.#line = lineIn(parts);
      if (this.#typed === title) this.#typed = undefined;
      this.#tries = 0;
      this.#trouble = undefined;
      this.#is = "waits";
    } catch (why) {
      if (this.#isOver) return;
      if (isLost(why)) this.#unsure = { sent, title, isRead: false };
      return this.#failed(why);
    }
    this.#go();
  }

  /** Looks what the server has, before anything is sent again. */
  async #read(unsure: { isRead: boolean }): Promise<void> {
    try {
      const page = await this.#server.read();
      if (page.version >= Math.max(this.#follow.version, this.#news?.version ?? 0)) this.#news = page;
    } catch (why) {
      if (this.#isOver) return;
      // There is no such page: so it was not made.
      if (!(why instanceof Refusal && why.status === 404)) return this.#failed(why);
    }
    if (this.#isOver) return;
    unsure.isRead = true;
    this.#is = "waits";
    this.#wantsSave = true;
    this.#go();
  }

  #failed(why: unknown): void {
    this.#wantsSave = true;
    if (why instanceof Refusal && (why.code === "both" || why.code === "exists")) {
      this.#trouble = undefined;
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
    if (isLost(why) || (why as Refusal).status === 401) {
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
    if (is === "saved") this.#trouble = undefined;
    if (is === "away" || is === "refused") this.#trouble = { is, why };
    const clash = this.#isOver ? undefined : this.#look().clashes[0];
    // What the others wrote is here, so the server is back, and only the person is waited for.
    if ((clash || this.#isTitleAsked) && this.#trouble?.is === "away") this.#trouble = undefined;
    this.#told = { is, title: this.#typed ?? this.#title, ...(why !== undefined && { why }), ...(this.#trouble && { trouble: this.#trouble }), ...(clash && { clash }), ...(this.#isTitleAsked && this.#typed !== undefined && { titles: { mine: this.#typed, theirs: this.#title } }) };
    for (const tell of [...this.#watchers]) tell();
  }

  /** Undoing takes back only what this person did. */
  #lay(changes: readonly Change[]): void {
    if (!changes.length) return;
    const { tr, doc } = this.#state;
    const came: { from: number; to: number; after: number }[] = [];
    // From the end, so that no change moves the place of another.
    const put = (into: Part, start: number, changes: readonly Change[]) => {
      const starts = [start];
      into.forEach((part, at) => starts.push(start + at + part.nodeSize));
      for (const { from, to, parts, inside } of changes.toReversed()) {
        let at = starts[from]!;
        if (inside) {
          put(into.child(from), at + 1, inside);
          continue;
        }
        tr.replaceWith(at, starts[to]!, [...parts]);
        for (const part of parts) came.push({ from: at, to: (at += part.nodeSize), after: tr.steps.length });
      }
    };
    put(doc, 0, changes);
    const last = tr.doc.lastChild;
    if (!last || isUnseen(last)) tr.insert(tr.doc.content.size, schema.nodes["paragraph"]!.create());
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

/** Whether nobody knows what became of what was sent. */
const isLost = (why: unknown): boolean => !(why instanceof Refusal) || why.isPassing;

const partsOf = ({ doc, links, title }: Stored): Part[] => schema.nodeFromJSON(asLinks(withTitle(doc, title), links)).content.content.slice();

function lineIn(parts: readonly Part[]): { at: number; line: JSONContent } | undefined {
  const at = parts.findIndex(({ type }) => type.name === "titleLine");
  return at < 0 ? undefined : { at, line: parts[at]!.attrs["line"] as JSONContent };
}

/** The same with a place to write in, if there is none. */
export function withRoom(state: EditorState): EditorState {
  const last = state.doc.lastChild;
  if (last && !isUnseen(last)) return state;
  return state.apply(state.tr.insert(state.doc.content.size, schema.nodes["paragraph"]!.create()));
}
