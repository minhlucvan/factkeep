import { factkeepOf, ticketIn } from "./frame.ts";
import { Wire } from "./wire.ts";

/** The script that the server puts into a trusted frame. It defines `factkeep.read` and `factkeep.on` and nothing else. */
const stopRendering = () => {
  if (typeof document !== "undefined") document.documentElement.replaceChildren();
  if (typeof window !== "undefined" && typeof window.stop === "function") window.stop();
};

const ticket = typeof location === "undefined" ? undefined : ticketIn(location.pathname);
const factkeep = factkeepOf(ticket, new Wire(""), stopRendering);
(globalThis as unknown as { factkeep: typeof factkeep }).factkeep = factkeep;
