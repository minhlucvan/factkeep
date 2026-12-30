import { useLayoutEffect } from "react";

/** Says whether the page has the keyboard in the moment in which its frame goes. */
export function Leaving({ onLeave }: { onLeave: (isHere: boolean) => void }) {
  useLayoutEffect(() => () => onLeave(document.activeElement?.id === "scroll"), []);
  return null;
}
