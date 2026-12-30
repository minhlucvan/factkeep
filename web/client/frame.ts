import type { FrameOnAnswer, FrameReadAnswer } from "./shapes.ts";
import { Refusal } from "./wire.ts";

/** How often a frame asks whether the rows of a read changed. */
export const POLL = 1_500;

/** The ticket of a frame, out of the address of its page. `/frame/<ticket>` and `/s/<space>/frame/<ticket>` are both.
 * Nothing outside a frame. */
export function ticketIn(pathname: string): string | undefined {
  const parts = pathname.split("/");
  const at = parts.indexOf("frame");
  const ticket = at < 0 ? undefined : parts[at + 1];
  return ticket ? ticket : undefined;
}

/** What a frame needs of the server. The Wire speaks to it; a test gives its own. */
export type Bridge = {
  frameRead: (ticket: string, name: string) => Promise<FrameReadAnswer>;
  frameOn: (ticket: string, name: string, token?: string) => Promise<FrameOnAnswer>;
};

/** What a script inside a trusted frame calls: `read` and `on`, and nothing else. */
export type Factkeep = {
  /** The named rows of the view, with the rights of whoever opened the frame. */
  read: (name: string) => Promise<FrameReadAnswer>;
  /** Calls back when the rows of a read changed, and gives the rows as they are then. */
  on: (name: string, callback: (read: FrameReadAnswer) => void) => () => void;
};

const STOPPED = new Error("the scripts of this frame are stopped");
const OUTSIDE = new Error("this page is not in a frame");

/** Whether the server said that scripts are no longer trusted for this frame. */
const isStopped = (error: unknown): boolean =>
  error instanceof Refusal && error.status === 403 && error.code === "stopped";

type Watch = { callbacks: Set<(read: FrameReadAnswer) => void>; timer: ReturnType<typeof setTimeout> | undefined };

/** The bridge of one frame. A 403 `stopped` ends every read and poll, and says so through `onStopped`. */
export function factkeepOf(ticket: string | undefined, wire: Bridge, onStopped?: () => void, every = POLL): Factkeep {
  let stopped = false;
  const tokens = new Map<string, string>();
  const watches = new Map<string, Watch>();
  const stop = () => {
    if (stopped) return;
    stopped = true;
    for (const watch of watches.values()) clearTimeout(watch.timer);
    watches.clear();
    tokens.clear();
    onStopped?.();
  };
  const later = (name: string, watch: Watch) => {
    if (!stopped && watches.get(name) === watch) watch.timer = setTimeout(() => void poll(name, watch), every);
  };
  const poll = async (name: string, watch: Watch) => {
    if (stopped || !ticket) return;
    try {
      const answer = await wire.frameOn(ticket, name, tokens.get(name));
      if (stopped) return;
      if (!answer.changed) {
        tokens.set(name, answer.token);
      } else {
        const read = await wire.frameRead(ticket, name);
        if (stopped) return;
        tokens.set(name, read.token);
        for (const callback of [...watch.callbacks]) callback(read);
      }
      later(name, watch);
    } catch (error) {
      if (isStopped(error)) stop();
      else later(name, watch);
    }
  };
  const read = async (name: string): Promise<FrameReadAnswer> => {
    if (stopped) throw STOPPED;
    if (!ticket) throw OUTSIDE;
    try {
      const answer = await wire.frameRead(ticket, name);
      tokens.set(name, answer.token);
      return answer;
    } catch (error) {
      if (isStopped(error)) {
        stop();
        throw STOPPED;
      }
      throw error;
    }
  };
  const on = (name: string, callback: (read: FrameReadAnswer) => void): (() => void) => {
    if (stopped || !ticket) return () => undefined;
    let watch = watches.get(name);
    if (!watch) {
      watch = { callbacks: new Set(), timer: undefined };
      watches.set(name, watch);
      void poll(name, watch);
    }
    watch.callbacks.add(callback);
    return () => {
      const own = watches.get(name);
      if (!own) return;
      own.callbacks.delete(callback);
      if (own.callbacks.size) return;
      clearTimeout(own.timer);
      watches.delete(name);
    };
  };
  return { read, on };
}
