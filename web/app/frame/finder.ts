import { createContext, useContext } from "react";

import type { Space } from "../../client/space.ts";

/** Opens the box to look for something, with words in it if there are some. */
export const FinderContext = createContext<(words?: string) => void>(() => undefined);
export const useFinder = () => useContext(FinderContext);

/** Makes a page with this title, where one lies for whoever reads `here`, and gives its address. */
export type Makes = (space: Pick<Space, "act">, here: string | null, title: string) => Promise<string>;
