import { useState, type ReactNode } from "react";

import { Page, useFinder } from "../frame/index.tsx";
import { keys } from "../keys.ts";
import { LOOKS } from "../looks.ts";
import { useNewPage, type NewPage } from "../new-page.tsx";
import { useGoing, useOpening, useSpace, type SettingsPart } from "../using.tsx";
import "./tour.css";

export type StepId = "write" | "find" | "history" | "bring" | "helper" | "yours";

/** One step of the tour: a real picture of a screen, 2–4 sentences, and a Try it action. */
export type TourStep = {
  id: StepId;
  name: string;
  /** Two to four sentences, with **bold** around the words that the app shows. */
  text: string;
  picture: { file: string; alt: string };
};

export const STEPS: readonly TourStep[] = [
  {
    id: "write",
    name: "Write a page",
    text: "Press **Write a page** on Home, or **New page** at the side, and start typing. Factkeep saves as you go and keeps every version, so there is no Save button and no template to pick first. Begin with a title and a line; a table, a picture or a link can come later.",
    picture: { file: "tour-1-write-a-page.webp", alt: "The Spring seed list page being written, with Saved beside its title and the list of pages at the side." },
  },
  {
    id: "find",
    name: "Find anything",
    text: "Press **⌘K**, or **Search** at the side, and type a word you remember — the name of a page or a phrase from inside it. The same box runs actions too: New page, Hand work to the team, Settings, Go to Today. It is the quickest way around once you have more than a page or two.",
    picture: { file: "tour-2-find-anything.webp", alt: "Search open over a page after typing spring: it finds the page Spring seed list, with New page “spring” and Ask “spring” on this page below." },
  },
  {
    id: "history",
    name: "Look back",
    text: "Every save is a version. Open the panel beside a page, choose **History**, and see what changed, who wrote it and when. Bringing an old version back adds a new version instead of overwriting what is here — you can look back without losing now.",
    picture: { file: "tour-3-look-back.webp", alt: "A page with its History panel open beside it, showing the newest version and the versions before it." },
  },
  {
    id: "bring",
    name: "Bring in notes",
    text: "If your notes live in Markdown files in a folder, **Bring in notes** makes a copy of them here; the folder stays where it is and is not changed. Factkeep lists what it found first, and names that may hold private information or a secret start unticked. Tick the ones you want and press **Bring in** — they become ordinary pages you can search and edit.",
    picture: { file: "tour-4-bring-in-notes.webp", alt: "Bring in notes after choosing the Seed notes folder: four notes found, one other file stays out, and customer-list.md is marked and left unticked." },
  },
  {
    id: "helper",
    name: "Ask a helper",
    text: "Helpers are optional; add one when you want a hand. To ask, press **H** or choose **Hand work to the team**, write what you want in a line and send it. Its suggestions wait for you in **Today**: read what would change, then say yes or no. Only a person approves — a helper can draft, suggest and ask, but it cannot approve its own work.",
    picture: { file: "tour-5-ask-a-helper.webp", alt: "Today with one thing waiting for a yes or no: admin would make 2 pages for the question “Which seeds should we order first?”" },
  },
  {
    id: "yours",
    name: "Make it yours",
    text: "That is the whole tour: start with one space, and add people, helpers or a folder only when they help. Your name and this space’s name can be changed any time in **Settings**. Make another space for another part of your work with **Create a space** — say, Juniper Studio — and take the tour again from the quiet link on Home whenever you like.",
    picture: { file: "tour-6-make-it-yours.webp", alt: "The Create a space form over Home: name, what the space should be, files and how to make it." },
  },
];

/** The real actions that a Try it runs: the same ones as the app's own controls. Exported so a test can prove the wiring. */
export type TourDo = {
  /** Absent for someone who may only read, who gets no write action. */
  writePage?: () => void;
  find: () => void;
  hand: () => void;
  settings: () => void;
};

export function tourActions({
  newPage,
  find,
  settings,
}: {
  newPage?: NewPage;
  find: (words?: string) => void;
  settings: (at?: SettingsPart) => void;
}): TourDo {
  return {
    ...(newPage && { writePage: () => newPage("", { isAtOnce: true }) }),
    find: () => find(),
    hand: () => void keys.run("hand", "click"),
    settings: () => settings("space"),
  };
}

const LAST = STEPS.length - 1;
/** Where a step is, kept inside the six. */
const atFirst = (startAt: number): number => (Number.isFinite(startAt) ? Math.min(Math.max(Math.trunc(startAt), 0), LAST) : 0);

/** The words of a step's text, with the parts between ** drawn as the app shows them. */
function Words({ text }: { text: string }) {
  return <>{text.split("**").map((part, at) => (at % 2 ? <b key={at}>{part}</b> : part))}</>;
}

function Try({ children }: { children: ReactNode }) {
  return (
    <div className="tour-try">
      <span className="tour-try-tag">Try it</span>
      {children}
    </div>
  );
}

function TryLink({ id, label, to }: { id: string; label: string; to: string }) {
  const { link } = useGoing();
  return (
    <a className="tour-try-link" data-tour-try={id} {...link(to)}>
      {label} <span aria-hidden="true">→</span>
    </a>
  );
}

function TryButton({ id, label, onClick, command }: { id: string; label: string; onClick: () => void; command?: string }) {
  return (
    <button type="button" className="tour-try-link" data-tour-try={id} {...(command && { "data-command": command })} onClick={onClick}>
      {label} <span aria-hidden="true">→</span>
    </button>
  );
}

/** The six-step walkthrough with a real picture and a real Try it on every step. `startAt` is for tests; the app opens at 1. */
export function Tour({ startAt = 0 }: { startAt?: number }) {
  const { link } = useGoing();
  const { me } = useSpace();
  const open = useNewPage();
  const find = useFinder();
  const opening = useOpening();
  const acts = tourActions({ newPage: open, find, settings: opening.settings });
  const [at, setAt] = useState(() => atFirst(startAt));
  const step = STEPS[at] ?? STEPS[0]!;
  const isLast = at === LAST;
  const canWrite = me.role !== "read";
  const canManage = me.role === "manage";
  const tries = (() => {
    switch (step.id) {
      case "write":
        return canWrite ? (
          <>
            <Try>
              <TryButton id="write" label="Write a page" onClick={() => acts.writePage?.()} />
            </Try>
            <p className="tour-note">
              Opens a new page with its title ready. It is the same action as Home’s <b>Write a page</b>.
            </p>
          </>
        ) : null;
      case "find":
        return (
          <>
            <Try>
              <TryButton id="find" label="Open Search" onClick={acts.find} />
            </Try>
            <p className="tour-note">
              Opens the command palette with the cursor in the search field; <b>⌘K</b> does the same from anywhere in the space.
            </p>
          </>
        );
      case "history":
        return (
          <>
            <Try>
              <TryLink id="history" label="Open History beside Start here" to="/pages/start-here?panel=history" />
            </Try>
            <p className="tour-note">
              Opens <b>Start here</b> with its History panel beside it. Every page has History in its panel.
            </p>
          </>
        );
      case "bring":
        return canWrite ? (
          <>
            <Try>
              <TryLink id="bring" label="Bring in notes" to="/bring-in" />
            </Try>
            <p className="tour-note">
              Opens Bring in notes and asks for a folder of Markdown notes; nothing comes in until you press <b>Bring in</b>.
            </p>
          </>
        ) : null;
      case "helper":
        return (
          <>
            {canWrite ? (
              <>
                <Try>
                  <TryButton id="hand" command="hand" label="Hand work to a helper" onClick={acts.hand} />
                </Try>
                <p className="tour-note">
                  Opens the hand-over line; <b>H</b> does the same. What it suggests then waits in Today for your yes.
                </p>
                <p className="tour-alt">
                  or see what waits for you: <TryLink id="today" label="Open Today" to="/today" />
                </p>
              </>
            ) : (
              <>
                <Try>
                  <TryLink id="today" label="Open Today" to="/today" />
                </Try>
                <p className="tour-note">Opens Today, where a helper’s suggestion waits for your yes or no.</p>
              </>
            )}
          </>
        );
      case "yours":
        return canManage ? (
          <>
            <Try>
              <TryLink id="create" label="Create a space" to="/home?create-space" />
            </Try>
            <p className="tour-note">Opens the one form: name, prompt, files and how to make it.</p>
            <p className="tour-alt">
              or change names and looks: <TryButton id="settings" label="Open Settings" onClick={acts.settings} />
            </p>
          </>
        ) : (
          <>
            <Try>
              <TryButton id="settings" label="Open Settings" onClick={acts.settings} />
            </Try>
            <p className="tour-note">Opens Settings, where this space’s name and yours can be changed.</p>
          </>
        );
    }
  })();
  return (
    <Page look={LOOKS.tips} title="A three-minute tour" short="Tour">
      <div className="tour" data-tour>
        <header className="tour-head">
          <span className="tour-where" aria-live="polite">
            Step {at + 1} of {STEPS.length} · about 3 minutes
          </span>
          <a className="tour-skip" {...link("/home")}>
            Skip tour
          </a>
        </header>
        <nav className="tour-steps" aria-label="Tour steps">
          {STEPS.map((one, i) => (
            <button key={one.id} type="button" className={`tour-step-link${i === at ? " now" : i < at ? " past" : ""}`} aria-current={i === at ? "step" : undefined} onClick={() => setAt(i)}>
              <span className="tour-step-number">{i + 1}</span>
              <span className="tour-step-name">{one.name}</span>
            </button>
          ))}
        </nav>
        <section className="tour-step" aria-labelledby={`tour-${step.id}`} aria-live="polite">
          <div>
            <p className="tour-kicker">Step {at + 1} · {step.name}</p>
            <h2 id={`tour-${step.id}`}>{step.name}</h2>
            <p className="tour-copy">
              <Words text={step.text} />
            </p>
            {tries}
          </div>
          <figure className="tour-shot">
            <img src={`/built/${step.picture.file}`} alt={step.picture.alt} width={1200} height={750} decoding="async" />
            <figcaption>A real screen of the app.</figcaption>
          </figure>
        </section>
        <footer className="tour-foot">
          <button type="button" className="button line" disabled={at === 0} onClick={() => setAt(Math.max(at - 1, 0))}>
            Back
          </button>
          {isLast ? (
            <div className="tour-end">
              <a className="button line" {...link("/home")}>
                Back to Home
              </a>
              {canWrite && (
                <button type="button" className="button main" onClick={() => acts.writePage?.()}>
                  Write your first page
                </button>
              )}
            </div>
          ) : (
            <button type="button" className="button main" onClick={() => setAt(Math.min(at + 1, LAST))}>
              Next
            </button>
          )}
        </footer>
      </div>
    </Page>
  );
}

export default Tour;
