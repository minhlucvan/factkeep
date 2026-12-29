import { Button } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { useOpening, useSpace } from "../using.tsx";

/** Someone new. Whoever may only read brings nobody in. */
export function New() {
  const { me } = useSpace();
  const { invite } = useOpening();
  if (me.role === "read") return null;
  return (
    <Button kind="main" onClick={invite}>
      <Sign name="plus" />
      Invite
    </Button>
  );
}
