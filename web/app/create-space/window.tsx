import { Dialog } from "../../design/dialog.tsx";
import { useGoing } from "../using.tsx";
import { CreateSpaceForm } from "./index.tsx";

/** The query that opens the one form over Home. */
export const CREATE_SPACE = "create-space";
/** What the dialog is called. */
export const CREATE_SPACE_NAME = "Create a space";
/** Whether the form stands over Home, from the query of the address. */
export const createSpaceOpen = (query: URLSearchParams): boolean => query.has(CREATE_SPACE);
/** Where closing the form leads: back to Home, without the dialog's query in the address. */
export const createSpaceClose = (): string => "/home";
/** The dialog's own props: its name, whether it is open, and that closing it leads back to Home. */
export function dialogOf(query: URLSearchParams, onClose: () => void): { name: string; isOpen: boolean; onOpen: (isOpen: boolean) => void } {
  return {
    name: CREATE_SPACE_NAME,
    isOpen: createSpaceOpen(query),
    onOpen: (isOpen) => {
      if (!isOpen) onClose();
    },
  };
}

/** The one form of a new space, as a dialog over Home. It is loaded only when someone opens it. */
export function CreateSpaceWindow({ onClose }: { onClose: () => void }) {
  const { place } = useGoing();
  return (
    <Dialog {...dialogOf(place.query, onClose)} isWide>
      <CreateSpaceForm />
    </Dialog>
  );
}
