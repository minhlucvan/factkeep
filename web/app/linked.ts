import { createContext } from "react";

/** What the pages are called to which the values lead. */
export const LinkedContext = createContext<Readonly<Record<string, string>>>({});
