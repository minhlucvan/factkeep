import { isTie, OTHERS, type Line, type Thing } from "./things.ts";

const TURNS = 340;
/** What is this far apart does not push each other. */
const FAR = 300;

/** One small step: each pushes the others away, and is drawn to its place and along its lines. */
function turn(things: readonly Thing[], lines: readonly Line[], heat: number, isHeld: (one: Thing) => boolean): void {
  for (let first = 0; first < things.length; first++) {
    const one = things[first]!;
    for (let second = first + 1; second < things.length; second++) {
      const other = things[second]!;
      const [x, y] = [one.x - other.x, one.y - other.y];
      const square = x * x + y * y || 1;
      if (square > FAR * FAR) continue;
      const length = Math.sqrt(square);
      const least = one.r + other.r + 13;
      const force = heat * (420 / square + (length < least ? ((least - length) * 0.34) / length : 0));
      one.vx += x * force;
      one.vy += y * force;
      other.vx -= x * force;
      other.vy -= y * force;
    }
    const home = one.place ?? OTHERS;
    one.vx += (home.x - one.x) * 0.022 * heat;
    one.vy += (home.y - one.y) * 0.022 * heat;
  }
  for (const { from, to } of lines) {
    const [x, y] = [to.x - from.x, to.y - from.y];
    const length = Math.hypot(x, y) || 1;
    // What many lead to must not be torn around by each of them.
    const force = (((length - 75) / length) * 0.012 * heat) / Math.sqrt(1 + Math.min(to.in.length, from.out.length + from.in.length));
    from.vx += x * force;
    from.vy += y * force;
    to.vx -= x * force;
    to.vy -= y * force;
  }
  for (const one of things) {
    if (isHeld(one)) one.vx = one.vy = 0;
    one.x += one.vx *= 0.78;
    one.y += one.vy *= 0.78;
  }
}

/** Finds a place for each thing that has none, one step at a time, so that a large space does not hold up the browser. What
 * stood on the map already stays there. */
export function* settle(things: readonly Thing[]): Generator<void, void> {
  if (things.every(({ isPlaced }) => isPlaced)) return;
  const held = new Set(things.filter(({ isPlaced }) => isPlaced));
  const lines = things.flatMap(({ out }) => out.filter(isTie));
  for (let at = 0; at < TURNS; at++) {
    turn(things, lines, 1 - at / 360, (one) => held.has(one));
    yield;
  }
  for (const one of things) {
    one.isPlaced = true;
    if (held.has(one)) continue;
    one.nowX = one.x;
    one.nowY = one.y;
  }
}
