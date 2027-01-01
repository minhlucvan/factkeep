import { useState, type ReactNode } from "react";

import { Sign, type SignName } from "../../design/signs.tsx";
import { Page } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { useNewPage } from "../new-page.tsx";
import { useGoing } from "../using.tsx";
import "./tour.css";

/** A point under a step's lead: a sign, a short name and one line of what it means. */
function Point({ sign, name, children }: { sign: SignName; name: string; children: ReactNode }) {
  return (
    <li>
      <Sign name={sign} />
      <div>
        <b>{name}</b>
        <span>{children}</span>
      </div>
    </li>
  );
}

/** An invented example, drawn as text and never as a live control. */
function Example({ children }: { children: ReactNode }) {
  return (
    <figure className="tour-sample">
      <figcaption className="tour-tag">Example</figcaption>
      {children}
    </figure>
  );
}

type Step = { id: string; name: string; lead: string; body: ReactNode };

const STEPS: readonly Step[] = [
  {
    id: "welcome",
    name: "Welcome to Factkeep",
    lead: "A calm place for notes, and for the people and helpers around them. Start with a page; everything else is optional.",
    body: (
      <ul className="tour-points">
        <Point sign="doc" name="Write anything">
          Pages save as you go. Start blank; there is no template to pick first.
        </Point>
        <Point sign="clock" name="Keep the story">
          Every version stays. See who changed what, and when.
        </Point>
        <Point sign="ask" name="Helpers ask first">
          Assistants suggest. Nothing changes until a person says yes.
        </Point>
      </ul>
    ),
  },
  {
    id: "write",
    name: "Write anything",
    lead: "A page is a title and some words. Make one from Home or with New page, and it saves as you type.",
    body: (
      <>
        <ul className="tour-points">
          <Point sign="plus" name="Start blank">
            Write a page on Home, or press New page at the side. Nothing has to be chosen first.
          </Point>
          <Point sign="folder" name="Folders are optional">
            Keep pages together in Pages, or group them in folders whenever they help.
          </Point>
          <Point sign="find" name="Search from anywhere">
            Press ⌘K to find a page by its words.
          </Point>
        </ul>
        <Example>
          <div className="tour-paper">
            <p className="tour-paper-title">Tea notes</p>
            <p>We sell three teas: Spring, Evening and Mint.</p>
            <span className="tour-saved">
              <Sign name="check" /> Saved
            </span>
          </div>
        </Example>
      </>
    ),
  },
  {
    id: "history",
    name: "Every page keeps its story",
    lead: "Every save is a version. Open History beside a page to see what changed, who did it, and when.",
    body: (
      <>
        <ul className="tour-points">
          <Point sign="panel" name="History sits beside the page">
            Open the panel beside a page and choose History.
          </Point>
          <Point sign="back" name="Look back without losing now">
            Bringing an old version back adds a new one. Nothing is overwritten.
          </Point>
        </ul>
        <Example>
          <div className="tour-history">
            <p className="tour-history-name">
              <Sign name="clock" /> History <span className="soft">· Tea notes</span>
            </p>
            <ol>
              <li>
                <span className="tour-dot now" aria-hidden="true" />
                <div>
                  <b>Newest</b>
                  <p>You changed “Spring” to “Spring and Early”</p>
                  <small>just now</small>
                </div>
              </li>
              <li>
                <span className="tour-dot" aria-hidden="true" />
                <div>
                  <p>You added the price list</p>
                  <small>5 minutes ago</small>
                </div>
              </li>
              <li>
                <span className="tour-dot" aria-hidden="true" />
                <div>
                  <p>You wrote the page</p>
                  <small>6 minutes ago</small>
                </div>
              </li>
            </ol>
          </div>
        </Example>
      </>
    ),
  },
  {
    id: "helpers",
    name: "Helpers ask first",
    lead: "Assistants are optional. Add one when you want a hand; it suggests, and you stay in charge.",
    body: (
      <>
        <ul className="tour-points">
          <Point sign="sun" name="Suggestions wait in Today">
            A helper's suggestion waits for your decision in Today.
          </Point>
          <Point sign="ask" name="You decide">
            Say yes, no, or what should be different. You can see what changed first.
          </Point>
          <Point sign="shield" name="Only a person approves">
            A helper can draft, suggest and ask. It cannot approve its own work.
          </Point>
        </ul>
        <Example>
          <div className="tour-today">
            <div className="tour-today-head">
              <Sign name="sun" />
              <b>Waiting for you</b>
              <span>· Spring tea price</span>
            </div>
            <p className="tour-today-change">
              Suggested change: <b>2.10 → 2.25</b>
            </p>
            <div className="tour-choice">
              <span className="tour-yes">Yes, this one</span>
              <span>No, and say why</span>
            </div>
          </div>
        </Example>
      </>
    ),
  },
  {
    id: "yours",
    name: "Make it yours",
    lead: "That's the whole idea. Start with one space; add people, helpers or a folder only when you want them.",
    body: (
      <>
        <ul className="tour-points">
          <Point sign="home" name="Home">
            Your pages and anything that waits, in one calm place.
          </Point>
          <Point sign="find" name="Search">
            Press ⌘K to jump to a page from anywhere.
          </Point>
          <Point sign="star" name="Pages">
            Star favourites, and add folders when they help.
          </Point>
        </ul>
        <p className="tour-note">
          <Sign name="check" /> The desktop app is free, and needs no sign-in to write.
        </p>
        <p className="tour-note">
          <Sign name="open" /> Take this tour again from Home whenever you like.
        </p>
      </>
    ),
  },
];

const LAST = STEPS.length - 1;
/** Where a step is, kept inside the five. */
const atFirst = (startAt: number): number => (Number.isFinite(startAt) ? Math.min(Math.max(Math.trunc(startAt), 0), LAST) : 0);

/** The five-step walkthrough. `startAt` is for tests; the app always opens at the first step. */
export function Tour({ startAt = 0 }: { startAt?: number }) {
  const { link } = useGoing();
  const open = useNewPage();
  const [at, setAt] = useState(() => atFirst(startAt));
  const step = STEPS[at] ?? STEPS[0]!;
  const isLast = at === LAST;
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
        <div className="tour-dots" aria-hidden="true">
          {STEPS.map((one, i) => (
            <span key={one.id} className={i === at ? "now" : i < at ? "past" : undefined} />
          ))}
        </div>
        <section className="tour-step" aria-labelledby={`tour-${step.id}`} aria-live="polite">
          <h2 id={`tour-${step.id}`}>{step.name}</h2>
          <p className="tour-lead">{step.lead}</p>
          {step.body}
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
              {open && (
                <button type="button" className="button main" onClick={() => open("", { isAtOnce: true })}>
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
