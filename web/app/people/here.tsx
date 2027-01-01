import { People, Person } from "../../design/person.tsx";
import { useGoing, useSpace } from "../using.tsx";
import { isAgent, nameOf, ownName } from "../words.ts";
import { may, pageOf, useEveryone, type One } from "./everyone.ts";

const MOST = 8;

/** Who may do most stands first, so that one sees whom to ask, however many there are. */
const rank = ({ name, role }: One): number => (name === "agents/admin" ? 2 : isAgent(name) || !role ? 3 : { manage: 0, approve: 1, work: 3, read: 4 }[role]);

/** Who is in the space, each as a small label with what they may do. */
export function PeopleHere() {
  const { me } = useSpace();
  const { all } = useEveryone();
  const { link } = useGoing();
  if (!all) return null;
  const shown = [...all].sort((one, two) => rank(one) - rank(two)).slice(0, MOST);
  return (
    <People label="Who is here" all={{ name: all.length > shown.length ? `All ${all.length}` : "Members", ...link("/people") }}>
      {shown.map((one) => (
        <Person key={one.name} name={one.name === me.name ? ownName(one.name) : nameOf(one.name)} does={may(one).replace(" it", "")} isAgent={isAgent(one.name)} {...link(pageOf(one.name))} />
      ))}
    </People>
  );
}
