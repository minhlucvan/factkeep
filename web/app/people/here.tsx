import { People, Person } from "../../design/person.tsx";
import { useGoing } from "../using.tsx";
import { isAgent, nameOf } from "../words.ts";
import { may, pageOf, useEveryone } from "./everyone.ts";

const MOST = 8;

/** Who is in the space, each as a small label with what they may do. */
export function PeopleHere() {
  const { all } = useEveryone();
  const { link } = useGoing();
  if (!all) return null;
  const shown = all.slice(0, MOST);
  return (
    <People label="Who is here" all={{ name: all.length > shown.length ? `All ${all.length}` : "Members", ...link("/people") }}>
      {shown.map((one) => (
        <Person key={one.name} name={nameOf(one.name)} does={may(one).replace(" it", "")} isAgent={isAgent(one.name)} {...link(pageOf(one.name))} />
      ))}
    </People>
  );
}
