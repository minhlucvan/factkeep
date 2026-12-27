import type { Editor, JSONContent } from "@tiptap/core";
import type { Node as Part } from "@tiptap/pm/model";

import { Follow, type Change, type Left } from "./page-follow.ts";

/** A page as the server has it. */
export type Stored = { version: number; doc: JSONContent };

/** Gives the server what stands here, and gives back the page that it has now. */
type Save = (saw: number, left: Left[]) => Promise<Stored>;
/** Whether something of others waits to be shown, and whether both changed the same part. */
export type Waits = { offer: boolean; clash: boolean };

/** ProseMirror needs a moment after the last key of a letter until its document has it. */
const SETTLES = 50;

export const children = (of: Part): Part[] => of.content.content.slice();

/** Saves a page and takes what others changed. While a letter is put together, it reads nothing and draws nothing. */
export class Sharing {
  readonly #editor: Editor;
  readonly #follow: Follow;
  readonly #save: Save;
  readonly #tell: (waits: Waits) => void;
  #isSaving = false;
  #wantsSave = false;
  #news: Stored | undefined;

  constructor(editor: Editor, page: Stored, save: Save, tell: (waits: Waits) => void) {
    this.#editor = editor;
    this.#follow = new Follow(page.version, this.#parts(page));
    this.#save = save;
    this.#tell = tell;
    editor.view.dom.addEventListener("compositionend", () => setTimeout(() => this.#go(), SETTLES));
  }

  look() {
    return this.#follow.look(this.#mine());
  }

  /** Someone else changed the page. */
  heard(page: Stored): void {
    this.#news = page;
    this.#go();
  }

  save(): void {
    this.#wantsSave = true;
    this.#go();
  }

  /** The person wants to see what others changed. */
  show(): void {
    if (this.#editor.view.composing) return;
    const { changes } = this.look();
    this.#lay(changes);
    this.#go();
  }

  choose(whose: "mine" | "theirs"): void {
    if (this.#editor.view.composing) return;
    const [clash] = this.look().clashes;
    if (!clash) return;
    if (whose === "theirs") this.#lay([{ ...clash, parts: clash.theirs }]);
    else this.#follow.shown([clash]);
    this.#go();
  }

  #mine = (): Part[] => children(this.#editor.state.doc);
  #parts = (page: Stored): Part[] => children(this.#editor.schema.nodeFromJSON(page.doc));

  /** Does what waits, unless a letter is being put together. Then its end calls this again. */
  #go(): void {
    const { view } = this.#editor;
    if (this.#editor.isDestroyed || view.composing) return;
    // The answer to a save says more than news that came before it.
    if (this.#isSaving) return;
    if (this.#news) this.#follow.heard(this.#news.version, this.#parts(this.#news));
    this.#news = undefined;
    const mine = this.#mine();
    if (!this.#follow.isTouched(mine)) this.#lay(this.#follow.look(mine).changes);
    const { changes, clashes, left } = this.look();
    this.#tell({ offer: changes.length > 0, clash: clashes.length > 0 });
    if (!this.#wantsSave || clashes.length) return;
    this.#wantsSave = false;
    if (this.#follow.isTouched(this.#mine())) void this.#send(this.#mine(), left);
  }

  async #send(sent: Part[], left: Left[]): Promise<void> {
    this.#isSaving = true;
    try {
      const page = await this.#save(this.#follow.version, left);
      this.#follow.saved(sent, page.version, this.#parts(page));
    } catch {
      this.#wantsSave = true;
      return;
    } finally {
      this.#isSaving = false;
    }
    this.#go();
  }

  /** Undoing takes back only what this person did. */
  #lay(changes: readonly Change[]): void {
    if (!changes.length) return;
    const { tr, doc } = this.#editor.state;
    const starts = [0];
    doc.forEach((part, at) => starts.push(at + part.nodeSize));
    for (const { from, to, parts } of changes.toReversed()) tr.replaceWith(starts[from]!, starts[to]!, [...parts]);
    this.#editor.view.dispatch(tr.setMeta("addToHistory", false));
    this.#follow.shown(changes);
  }
}
