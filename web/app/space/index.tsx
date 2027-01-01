import type { Places } from "../../client/shapes.ts";
import { Line, Lines } from "../../design/line.tsx";
import { addressOf, isApart, Page, usePersonalSpace, Waiting } from "../frame/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { PeopleHere } from "../people/index.tsx";
import { placesIn } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { many, namesIn } from "../words.ts";
import { HowTheWorkRuns } from "../work/index.tsx";
import { FirstSteps } from "./first-steps.tsx";
import "./space.css";

export { Start } from "./start.tsx";

/** The page of a space: who is here, how far it is with its first steps, and what stands in it. */
export function SpacePage() {
  const { me } = useSpace();
  const isPersonal = usePersonalSpace();
  return (
    <Page look={LOOKS.space} title={me.title}>
      {isPersonal !== true && <PeopleHere />}
      {isPersonal !== true && <FirstSteps />}
      <HowTheWorkRuns />
      <Below />
    </Page>
  );
}

function Below() {
  const { link } = useGoing();
  const { value, why } = useAnswer<Places>(placesIn(""));
  if (!value) return <Waiting why={why} />;
  const nameOf = namesIn(value.places);
  const places = value.places.filter(({ key }) => !isApart(key));
  return (
    <>
      <h2 className="pages-here">Pages</h2>
      {places.length ? (
        <Lines label="Pages">
      {places.map(({ key, page, below }) => (
        <Line key={key} look={lookOf(key, page)} name={<bdi>{nameOf(key)}</bdi>} {...link(addressOf(key, page))} beside={below > 0 && <span className="soft small">{many(below, "page")}</span>} />
      ))}
      {value.total > value.places.length && <li className="soft small rest">{`${many(value.total - value.places.length, "more place", "more places")} at the side`}</li>}
        </Lines>
      ) : (
        <p className="soft">There are no pages yet.</p>
      )}
    </>
  );
}
