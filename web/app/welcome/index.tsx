import { useEffect } from "react";

import type { HandIns, Places as Answer, Today as Day } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Page, Waiting, addressOf, isApart } from "../frame/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { useNewPage } from "../new-page.tsx";
import { coming } from "../on-need.ts";
import { HAND_INS, TODAY, placesIn } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { waitsForMe } from "../waits.ts";
import { many, namesIn, ownName } from "../words.ts";
import "./home.css";

/** So many pages stand at Home before the side list has the rest. */
const MOST = 8;

/** The page that a new space starts with, of the person's own. A space with only it is still new. */
const STARTER = "start-here";

const hello = (now: Date): string => (now.getHours() < 12 ? "Good morning" : now.getHours() < 18 ? "Good afternoon" : "Good evening");

/** The one form of a new space, which comes over Home only when someone opens it. */
const useCreateSpace = coming(() => import("../create-space/index.tsx"));

/** What a person sees first: a way to write, their pages, and only what waits when something does. */
export function Home() {
  const { me } = useSpace();
  const { link, place, go } = useGoing();
  const { tell } = useTelling();
  const isCreating = place.query.has("create-space");
  const { part: createSpace, why: createWhy } = useCreateSpace(isCreating);
  const CreateSpaceWindow = createSpace?.CreateSpaceWindow;
  useEffect(() => {
    if (createWhy !== undefined) tell("The form for a new space did not come. Load the page again.");
  }, [createWhy, tell]);
  const open = useNewPage();
  const { value, why } = useAnswer<Answer>(placesIn(""));
  const { value: handbook } = useAnswer<Answer>(placesIn("handbook"));
  const { value: day } = useAnswer<Day>(TODAY);
  const decides = me.role === "approve" || me.role === "manage";
  const { value: handed } = useAnswer<HandIns>(decides ? HAND_INS : null);
  const waiting = day ? waitsForMe(day, decides, handed?.hand_ins) : 0;
  const pages = (value?.places ?? []).filter(({ key }) => !isApart(key));
  const nameOfPlace = namesIn(value?.places ?? []);
  const starters = handbook?.places ?? [];
  const nameOfStarter = namesIn(starters);
  const shown = pages.slice(0, MOST);
  const isNew = pages.every(({ key }) => key === STARTER);
  const write = () => open?.("", { isAtOnce: true });
  return (
    <Page look={LOOKS.home} title="Home" short="Home">
      <div className="home" data-home>
        {waiting > 0 && (
          <section className="home-waits" aria-label="Waiting for you">
            <p>
              <b>{waiting === 1 ? "1 thing waits for you." : `${waiting} things wait for you.`}</b>
            </p>
            <a className="button line" {...link("/today")}>
              Open Today
            </a>
          </section>
        )}
        <section className="home-hello">
          <h2>{isNew ? "Welcome to Factkeep" : `${hello(new Date())}, ${ownName(me.name)}`}</h2>
          <p className="lead">{isNew ? "Write anything here. It saves as you go, and every version is kept." : "Pick up where you left off, or start something new."}</p>
          {open && (
            <div className="home-acts">
              <button type="button" className="button main" onClick={write}>
                Write a page
              </button>
            </div>
          )}
        </section>
        {!value ? (
          <Waiting why={why} />
        ) : (
          pages.length > 0 && (
            <section className="home-pages" aria-labelledby="home-pages">
              <h2 id="home-pages">Your pages</h2>
              <ul className="home-list">
                {shown.map(({ key, page, below }) => (
                  <li key={key}>
                    <a className="home-page" {...link(addressOf(key, page))}>
                      <Sign name={lookOf(key, page).sign} />
                      <bdi>{nameOfPlace(key)}</bdi>
                      {below > 0 && <span className="soft small">{many(below, "page")}</span>}
                    </a>
                  </li>
                ))}
              </ul>
              {pages.length > shown.length && <p className="home-quiet">{`${pages.length - shown.length} more are in the side list.`}</p>}
            </section>
          )
        )}
        {value && isNew && starters.length > 0 && (
          <section className="home-pages" aria-labelledby="home-company">
            <h2 id="home-company">Company</h2>
            <p className="home-quiet">Every person and helper in this space reads these; fill them in as you go.</p>
            <ul className="home-list">
              {starters.map(({ key, page }) => (
                <li key={key}>
                  <a className="home-page" {...link(addressOf(key, page))}>
                    <Sign name={lookOf(key, page).sign} />
                    <bdi>{nameOfStarter(key)}</bdi>
                  </a>
                </li>
              ))}
            </ul>
          </section>
        )}
        {value &&
          (isNew ? (
            <section className="home-start" aria-labelledby="home-start">
              <h2 id="home-start">Get started</h2>
              <p className="home-quiet">New here? Take a quick look around. Nothing changes until you choose.</p>
              <a className="home-tour" {...link("/tour")}>
                <span className="home-tour-icon">
                  <Sign name="bulb" />
                </span>
                <span className="home-tour-copy">
                  <b>Take the 3-minute tour</b>
                  <span className="soft">Six short steps with the real screens: write a page, find it, keep its history, and see how helpers ask first.</span>
                </span>
                <span className="home-tour-go">
                  <Sign name="open" />
                </span>
              </a>
              <a className="home-tour" {...link("/bring-in")}>
                <span className="home-tour-icon home-tour-icon-notes">
                  <Sign name="folder" />
                </span>
                <span className="home-tour-copy">
                  <b>Bring in notes</b>
                  <span className="soft">Bring in a copy of Markdown notes from a folder. You choose the files first.</span>
                </span>
                <span className="home-tour-go">
                  <Sign name="open" />
                </span>
              </a>
              {me.role === "manage" && (
                <a className="home-tour" {...link("/home?create-space")}>
                  <span className="home-tour-icon home-tour-icon-create">
                    <Sign name="home" />
                  </span>
                  <span className="home-tour-copy">
                    <b>Create a space</b>
                    <span className="soft">Make a new space from folders and files. Start on your own, or let an assistant plan it.</span>
                  </span>
                  <span className="home-tour-go">
                    <Sign name="open" />
                  </span>
                </a>
              )}
            </section>
          ) : (
            <p className="home-tour-quiet">
              {me.role === "manage" && (
                <>
                  <a {...link("/home?create-space")}>Create a space</a>
                  <span className="home-tour-dot" aria-hidden="true">
                    {" · "}
                  </span>
                </>
              )}
              <a {...link("/bring-in")}>Bring in notes from a folder</a>
              <span className="home-tour-dot" aria-hidden="true">
                {" · "}
              </span>
              <a {...link("/tour")}>Take the 3-minute tour</a>.
            </p>
          ))}
      </div>
      {isCreating && CreateSpaceWindow && <CreateSpaceWindow onClose={() => go("/home", "instead")} />}
    </Page>
  );
}

export default Home;
