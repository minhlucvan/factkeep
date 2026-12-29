import type { RefObject } from "react";

import { Setting } from "../../design/controls.tsx";
import { Dialog } from "../../design/dialog.tsx";

/** The keys that everyone should know. */
export const KeysToKnow = ({ back, isOpen, onOpen }: { back?: RefObject<HTMLElement | null>; isOpen: boolean; onOpen: (isOpen: boolean) => void }) => (
  <Dialog {...(back && { back })} name="Keys to know" isOpen={isOpen} onOpen={onOpen}>
    {KEYS.map(([key, says]) => (
      <Setting key={key} name={says}>
        <kbd>{key}</kbd>
      </Setting>
    ))}
  </Dialog>
);

const KEYS = [
  ["⌘K", "Search, or do something"],
  ["⌘\\", "Side list"],
  ["⌘,", "Settings"],
  ["⌘ click", "Open in a tab"],
  ["/", "Blocks, in a text"],
  ["@", "A page, a person, an agent"],
  ["Esc", "Close what is open"],
] as const;
