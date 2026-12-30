import { Editor, type NodeViewRenderer } from "@tiptap/core";
import { undo } from "@tiptap/pm/history";
import { keymap } from "@tiptap/pm/keymap";
import type { Node as Part } from "@tiptap/pm/model";
import type { Command } from "@tiptap/pm/state";
import { useEffect, useId, useReducer, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";

import type { SeenNotes } from "../../handed.ts";
import type { Doc } from "../../../client/shapes.ts";
import { HiddenNotes } from "../../../design/notes.tsx";
import { isFileLine, linkLines } from "../../file-line.ts";
import { toStep } from "../../plans.ts";
import { BEGIN, REVEAL } from "../aim.ts";
import { Asking, type Make } from "./asking.tsx";
import { Both, BothTitles, NotSaved, Trouble } from "./both.tsx";
import { Bubble } from "./bubble.tsx";
import { Grip } from "./grip.tsx";
import { atWords, LAID, plugins, type First } from "./keys.ts";
import { gapAt, PressBeside } from "./lines.ts";
import { hereAt, hereIn, type Here } from "./here.ts";
import { askedBy, Leading, type Asked, type Known } from "./leading.tsx";
import { came } from "./came.ts";
import { drawn, itemView, toggleView, type Beside } from "./looks.ts";
import { areShown, notesIn, showNotes } from "./notes.ts";
import { useTold } from "./open.ts";
import { Adding } from "./adding-here.tsx";
import { endOf, type Beyond } from "./offers.ts";
import { carrying, showsParts } from "./parts.ts";
import { Parts } from "./parts.tsx";
import { partsHere, partView, type Here as PartHere } from "./part-view.ts";
import { addTab, chooseTab, moveTab, nameTab, nowIn, only, tabsIn, takeTabAway, turnTo } from "./tabs.ts";
import { filesIn, pasting } from "./pasting.ts";
import { chooseFiles, lineBeside, putting, Puts, type PutFile } from "./putting.ts";
import type { Suggesting } from "./suggested.tsx";
import { suggesting as findsSuggested } from "./suggesting.ts";
import { PARTS, schema } from "./schema.ts";
import type { Writing } from "./writing.ts";

export { storedAs, useTold, writingOf } from "./open.ts";
export type { Writing } from "./writing.ts";

/** The tabs of a page while someone writes in it, and what one can do with them. `now` is `0` for the first one, which has
 * no name of its own. */
export type TabsNow = { names: readonly string[]; now: number; add: (name: string) => void; rename: (at: number, name: string) => void; move: (at: number, by: -1 | 1) => boolean; takeAway: (at: number) => void; undo: () => void };

const NO_NOTES: Beside = [];
const NONE_SEEN: SeenNotes = new Map();
const VIEWS: Record<string, NodeViewRenderer> = { listItem: itemView, toggle: toggleView, part: partView };
const DRAWN = PARTS.map((part) => {
  const view = VIEWS[part.name];
  return view ? part.extend({ addNodeView: () => view }) : part;
});

/** What this person wrote, for as long as it is not saved and they cannot write here any more. */
export function Left({ writing }: { writing: Writing }) {
  const { trouble, clash, titles } = useTold(writing);
  // Whoever locks their own page saves first, and that takes a moment.
  if (writing.isSaved || (!trouble && !clash && !titles)) return null;
  const { unsaved } = writing;
  return (
    <NotSaved parts={unsaved}>
      <b>What you wrote last is not saved,</b> and nobody can write here now. {unsaved.length > 0 ? "Copy it from here if you need it." : titles ? `Your title was “${titles.mine}”.` : "It was a change without words of its own."}
    </NotSaved>
  );
}

/** A part of the text stays the same until somebody writes in it. */
const read = new WeakMap<Part, string[]>();
const linesOf = (part: Part): string[] => {
  const lines = read.get(part) ?? linkLines([part.toJSON() as Doc]);
  read.set(part, lines);
  return lines;
};

/** The text of a page, to read and to write in. The elements and classes are those of the approved design, so that its
 * styles fit. `writingOf` makes the `writing`, which saves by itself, and says with `useTold` how far it is. `say` gets a line
 * for the person, such as after pasting. `onMake` makes a page below this one, and `onOpen` opens the page that a link such
 * as `[[Name]]` means. `onComment` begins a comment on the
 * chosen words. `onGive` hands the page over, and then Control or Command and Enter does nothing else. With `opensAll` no part is closed at first, such as while someone is asked for a yes. */
export function PageText({ writing, writes, say, onMake, onOpen, onComment, onGive, opensAll = false, isPlan = false, beside = NO_NOTES, seen = NONE_SEEN, known, onGo, tab, onTabs, beyond, onFile, drawPart, onParts, suggesting }: { writing: Writing; writes: boolean; say: (words: string) => void; onMake: Make; onOpen: (link: string) => void; onComment?: (() => void) | undefined; onGive?: (() => void) | undefined; opensAll?: boolean; isPlan?: boolean; beside?: Beside | undefined; seen?: SeenNotes | undefined; known: Known; onGo: (page: { key: string; opens: boolean }) => void; tab: number; onTabs: (tabs: TabsNow) => void; beyond: Beyond; onFile?: PutFile | undefined; drawPart: (here: PartHere) => ReactNode; onParts: (parts: readonly Doc[], lines: readonly string[]) => void; suggesting?: Suggesting | undefined }) {
  const { clash, titles, trouble } = useTold(writing);
  const speak = useRef(say);
  const opener = useRef(onOpen);
  const gives = useRef(onGive);
  const isAll = useRef(opensAll);
  const plans = useRef({ isPlan, beside, seen });
  const knows = useRef(known);
  const [asked, setAsked] = useState<Asked>();
  useEffect(() => {
    speak.current = say;
    opener.current = onOpen;
    gives.current = onGive;
    isAll.current = opensAll;
    plans.current = { isPlan, beside, seen };
    knows.current = known;
    putter.current = onFile;
    wanted.current = tab;
    tells.current = { onTabs, onParts };
  });
  const putter = useRef(onFile);
  const chooses = useRef<(isAtEnd: boolean) => void>(() => undefined);
  const wanted = useRef(tab);
  const tells = useRef({ onTabs, onParts });
  const place = useRef<HTMLDivElement>(null);
  const first = useRef<First>({ current: undefined }).current;
  const [editor, setEditor] = useState<Editor>();
  const [opens, setOpens] = useState<number>();
  const [, draw] = useReducer((count: number) => count + 1, 0);
  const help = useId();
  useEffect(() => {
    if (!place.current) return;
    /** Says what stands here, or follows it. */
    const follow = (here: Here | undefined): boolean => {
      if (!here) return false;
      const { left, top, bottom } = made.view.coordsAtPos(here.from);
      const asked = askedBy(here, { left, top, bottom }, knows.current);
      if (asked) setAsked(asked);
      else if (here.link !== undefined) opener.current(here.link);
      return asked !== undefined || here.link !== undefined;
    };
    /** Goes to the step that a line of a plan names. */
    const goes = (at: globalThis.Node): boolean => {
      const link = (at instanceof Element ? at : at.parentElement)?.closest("[data-step]");
      if (link) toStep(link, link.getAttribute("data-step") ?? "");
      return !!link;
    };
    const made: Editor = new Editor({
      element: place.current,
      // It would make a second one for itself, and no part or key of the one would then fit the other.
      onBeforeCreate: ({ editor }) => {
        editor.schema = schema;
      },
      content: writing.doc.toJSON(),
      editable: writes,
      extensions: DRAWN,
      injectCSS: false,
      enableInputRules: false,
      enablePasteRules: false,
      enableCoreExtensions: { keymap: false },
      editorProps: {
        attributes: { "aria-label": "Text of the page", "aria-describedby": help, ...(writes ? { role: "textbox", "aria-multiline": "true" } : { role: "document" }) },
        handleClickOn(view, _, node, at, event) {
          if (node.type.name !== "mention" || event.button) return false;
          // On a line of a file there are no words to write in, so one press opens it.
          if (isFileLine(view.state.doc.resolve(at).parent.toJSON() as Doc)) {
            opener.current(String(node.attrs["text"]));
            return true;
          }
          return follow(hereAt(view.state, at));
        },
        handleClick(view, at, event) {
          if ((event.metaKey || event.ctrlKey) && goes(event.target as Element)) return true;
          const here = event.button ? undefined : hereAt(view.state, at);
          // In a link one writes too, so it needs a key beside the press.
          if (here?.cite === undefined || !(event.target as Element).closest("[data-cite]")) return (event.metaKey || event.ctrlKey) && follow(here);
          return follow({ from: here.from, cite: here.cite });
        },
        handleKeyDown(view, event) {
          if (gives.current && event.key === "Enter" && (event.metaKey || event.ctrlKey) && !event.isComposing) {
            // A held key counts once.
            if (!event.repeat) gives.current();
            return true;
          }
          if (event.key !== "Enter" || !event.altKey) return false;
          if (goes(view.domAtPos(view.state.selection.from).node) || follow(hereIn(view.state))) return true;
          setOpens(view.state.selection.$from.index(0));
          return true;
        },
      },
    });
    made.registerPlugin(drawn(() => made.isEditable, () => new Set(knows.current.values.map(({ cite }) => cite)), () => plans.current.isPlan, () => plans.current.beside, () => plans.current.seen));
    made.registerPlugin(came);
    made.registerPlugin(only(() => wanted.current, () => made.isEditable));
    made.registerPlugin(keymap({ "Mod-a": chooseTab }));
    for (const plugin of plugins(first, () => isAll.current)) made.registerPlugin(plugin);
    made.registerPlugin(putting);
    made.registerPlugin(showsParts);
    made.registerPlugin(findsSuggested());
    const puts = new Puts(made.view, (file, stop) => putter.current!(file, stop), lineBeside, (words) => speak.current(words));
    const takes = (files: Parameters<Puts["take"]>[0], at?: number) => {
      if (putter.current) void puts.take(files, at);
      else speak.current("Nothing was put in, because a file cannot stand here. Put it on a page.");
    };
    chooses.current = (isAtEnd) => chooseFiles((files) => !made.isDestroyed && takes(files, isAtEnd ? endOf(made) : undefined));
    made.registerPlugin(pasting((words) => speak.current(words), takes));
    made.view.dispatch(atWords(made.state));
    const hide = writing.show({
      get state() {
        return made.state;
      },
      get composing() {
        return made.view.composing || carrying.has(made.view);
      },
      dispatch: (tr) => made.view.dispatch(tr),
    });
    made.on("transaction", ({ transaction }) => {
      draw();
      if (transaction.docChanged && transaction.getMeta(LAID) !== true) writing.changed();
    });
    // The free space below the text belongs to the page around it, also to one that stands beside another.
    const around = writes ? made.view.dom.closest<HTMLElement>("#scroll, #beside") : null;
    const beside = new PressBeside(() => made.state, (tr) => made.view.dispatch(tr));
    const pressed = (event: MouseEvent) => beside.down(gapAt(made.view, event));
    const press = () => void (beside.up(getSelection()?.isCollapsed ?? true) && made.view.focus());
    around?.addEventListener("mousedown", pressed);
    around?.addEventListener("click", press);
    /** Beside the text it stands at the end of the page. The text takes what is dropped in it. */
    const dropped = (event: DragEvent) => {
      const files = event.defaultPrevented || !event.dataTransfer ? undefined : filesIn(event.dataTransfer);
      if (!files) return;
      event.preventDefault();
      takes(files, endOf(made));
    };
    around?.addEventListener("drop", dropped);
    const settled = () => writing.settled();
    made.view.dom.addEventListener("compositionend", settled);
    made.view.dom.addEventListener(BEGIN, () => {
      made.view.dispatch(atWords(made.state));
      made.view.focus();
    });
    // Someone looks for a place that stands in another tab.
    made.view.dom.addEventListener(REVEAL, ({ target }) => {
      const at = made.state.doc.resolve(made.view.posAtDOM(target as globalThis.Node, 0)).index(0);
      const now = tabsIn(made.state.doc).filter((one) => one.at <= at).length;
      if (now !== nowIn(made.state)) made.view.dispatch(turnTo(made.state, now));
    });
    // The keyboard is on its way to something else, and the bar asks where it went.
    made.on("focus", () => setTimeout(draw));
    made.on("blur", () => setTimeout(draw));
    let told = "";
    /** Says which tabs and parts there are, whenever that is something else. */
    const tell = () => {
      const run = (act: Command) => !made.isDestroyed && act(made.state, made.view.dispatch);
      const { doc } = made.state;
      const parts = doc.content.content.filter(({ type }) => type.name === "part").map((one) => one.toJSON() as Doc);
      const [names, now] = [tabsIn(doc).map(({ name }) => name), nowIn(made.state)];
      const lines = doc.content.content.flatMap(linesOf);
      const next = JSON.stringify([names, now, parts, lines]);
      if (next === told) return;
      told = next;
      tells.current.onParts(parts, lines);
      tells.current.onTabs({ names, now, add: (name) => { run(addTab(name)); made.view.focus(); }, rename: (at, name) => void run(nameTab(at, name)), move: (at, by) => run(moveTab(at, by)), takeAway: (at) => void run(takeTabAway(at)), undo: () => void run(undo) });
    };
    made.on("transaction", tell);
    tell();
    setEditor(made);
    return () => {
      setEditor(undefined);
      around?.removeEventListener("mousedown", pressed);
      around?.removeEventListener("click", press);
      around?.removeEventListener("drop", dropped);
      puts.end();
      hide();
      made.destroy();
    };
  }, [writing, writes]);
  // The address leads to a tab, and so does the way back.
  useEffect(() => {
    if (editor && !editor.isDestroyed && nowIn(editor.state) !== tab) editor.view.dispatch(turnTo(editor.state, tab));
  }, [editor, tab]);
  // Others can change a page that was approved, or a value in it, while it is open.
  useEffect(() => {
    if (editor && !editor.isDestroyed) editor.view.dispatch(editor.state.tr);
  }, [editor, opensAll, isPlan, beside, seen, known.values]);
  const all: Beyond = { ...beyond, onFile: onFile && ((isAtEnd) => chooses.current(isAtEnd)) };
  const count = editor ? notesIn(editor.state.doc).length : 0;
  const isShown = editor !== undefined && areShown(editor.state);
  return (
    <>
      {editor && count > 0 && <HiddenNotes count={count} isShown={isShown} onTurn={() => editor.view.dispatch(showNotes(editor.state, !isShown))} />}
      {writes && trouble && (
        <Trouble trouble={trouble} hasToChoose={!!(clash || titles)} />
      )}
      {titles && writes && <BothTitles titles={titles} onChoose={(whose) => writing.chooseTitle(whose)} />}
      {clash && writes && <Both clash={clash} onChoose={(whose) => writing.choose(whose)} />}
      <div id="doc" ref={place} />
      {editor && partsHere(editor).map((one) => createPortal(drawPart(one), one.dom, String(one.id)))}
      {editor && writes && <Adding editor={editor} beyond={all} />}
      {writes && (
        <p id={help} className="unseen">
          Escape and then Tab leaves the text. Alt and Enter opens the menu of a part, or the value or the link where you are. {onGive ? "Control or Command and Enter hands the page over." : "Control or Command and Enter ticks a to-do, and opens or closes a part in whose title you are."}
        </p>
      )}
      {/* Beside the page and not in it: else the page counts as touched while the mouse is on a menu. */}
      {editor &&
        writes &&
        createPortal(
          <>
            <Asking editor={editor} first={first} beyond={all} onMake={onMake} say={say} />
            <Bubble editor={editor} onComment={onComment} />
            {asked && <Leading asked={asked} onGo={onGo} onClose={() => { setAsked(undefined); editor.view.focus(); }} />}
            <Parts editor={editor} suggesting={suggesting} onSettled={() => writing.settled()} />
            <Grip editor={editor} opens={opens} onOpened={() => setOpens(undefined)} say={say} />
          </>,
          document.body,
        )}
    </>
  );
}
