import { useContext } from "react";

import { SignButton } from "../../design/button.tsx";
import { SideContext } from "./side.tsx";

/** Shows or hides the list at the side, for a page that has a bar of its own. */
export function SideButton() {
  const { isShown, turn, button } = useContext(SideContext);
  return <SignButton ref={button} sign="side" name="Show or hide the list of pages" aria-controls="side" aria-expanded={isShown} onClick={turn} />;
}
/** Whether the list lies above the page, so that nobody can press what is below it. */
export const useIsBehind = (): boolean => useContext(SideContext).isAbove;
