import { Button } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { useGoing, useOpening, useSpace } from "../using.tsx";
import { NEW_AGENT } from "../words.ts";

/** Someone new. Only who looks after the space lets people in, and whoever may only read brings nobody. */
export function New() {
  const { me } = useSpace();
  const { invite } = useOpening();
  const { go } = useGoing();
  if (me.role === "read") return null;
  return (
    <span className="come-in">
      {me.role === "manage" && <Button onClick={invite}>Invite a person</Button>}
      <Button kind="main" onClick={() => go(NEW_AGENT)}>
        <Sign name="plus" />
        New agent
      </Button>
    </span>
  );
}
