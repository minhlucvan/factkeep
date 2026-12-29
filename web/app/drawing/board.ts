import { DOTS, type Mark } from "../../design/drawing.tsx";
import { lineOf, type SignName } from "../../design/signs.tsx";
import { around, besideIt, middle, zoomed, type Camera, type Point, type Room } from "./camera.ts";
import { carriesOld, dotOf, followsFrom, needsLook, type ColorsBy, type Drawn, type GraphPlace, type Thing } from "./things.ts";
import type { Trace } from "./trace.ts";

/** What is to be drawn. React makes a new one with each change. */
export type Scene = Drawn & {
  things: readonly Thing[];
  places: readonly GraphPlace[];
  /** Whether the names of the places stand among their things. */
  hasPlaceNames: boolean;
  by: ColorsBy;
  chosen: Thing | undefined;
  /** With one it is drawn as cards in columns, and else as a map. */
  trace: Trace | undefined;
  /** What a card says below its name. */
  below: (one: Thing) => string;
  /** How much of each edge lies below something else, in a drawing of this size. */
  covers: (width: number, height: number) => Covered;
  isCalm: boolean;
};
export type Covered = { left: number; right: number; below: number };
/** Only a little room at each edge. */
export const NOTHING: Covered = { left: 14, right: 14, below: 22 };
export type Hands = { onChoose: (one: Thing | undefined) => void; onTrace?: ((one: Thing) => void) | undefined; onMore?: ((id: string) => void) | undefined };

/** A card of a trace, and how far its columns stand apart. */
const [WIDE, HIGH, COLUMN] = [205, 46, 285];
/** With less room the cards of a trace may be smaller. */
const NARROW = 720;
const INKS = ["bg", "ink", "soft", "line", "act", "sel", "hover", "edge", "strong", ...DOTS.map((dot) => `dot-${dot}` as const)] as const;
type Ink = (typeof INKS)[number];
const FONT = 'Inter, -apple-system, "Segoe UI", sans-serif';
const LONGEST = 34;
/** In a smaller circle nobody could tell one sign from another. */
const SIGN_FROM = 6.5;

/** Draws the graph, and knows what lies under a hand. It draws only while something moves. */
export class Board {
  readonly #canvas: HTMLCanvasElement;
  readonly #pen: CanvasRenderingContext2D;
  readonly #inks = {} as Record<Ink, string>;
  readonly #hands: () => Hands;
  #scene: Scene | undefined;
  #width = 0;
  #height = 0;
  #camera: Camera = { x: 0, y: 0, scale: 0.7 };
  #goal: Camera | undefined;
  #hovered: Thing | undefined;
  #frame = 0;
  readonly #fingers = new Map<number, Point>();
  #start: Point = [0, 0];
  #hasMoved = false;
  #held: Thing | undefined;

  constructor(canvas: HTMLCanvasElement, hands: () => Hands) {
    this.#canvas = canvas;
    this.#pen = canvas.getContext("2d")!;
    this.#hands = hands;
  }

  /** Reads the colours of the page as they are now: light or dark, and as someone chose them. */
  readInks(sample: HTMLElement): void {
    for (const name of INKS) {
      sample.style.color = `var(--${name})`;
      this.#inks[name] = getComputedStyle(sample).color;
    }
    this.draw();
  }

  show(scene: Scene): void {
    this.#scene = scene;
    if (this.#hovered && !scene.shown.has(this.#hovered)) this.#hovered = undefined;
    this.draw();
  }

  end(): void {
    cancelAnimationFrame(this.#frame);
  }

  /** The drawing has this much room now. */
  size(width: number, height: number): void {
    [this.#width, this.#height] = [width, height];
    const sharp = devicePixelRatio || 1;
    this.#canvas.width = width * sharp;
    this.#canvas.height = height * sharp;
    // A canvas with a new size is empty, and must not be seen like that.
    this.#paint();
  }

  // ---- Where one looks ----

  /** What no box covers. */
  get #room(): Room {
    const { left, right, below } = this.#scene?.covers(this.#width, this.#height) ?? NOTHING;
    return { left, top: 22, width: this.#width - left - right, height: this.#height - 22 - below };
  }

  #spot(one: Thing): Point {
    const card = this.#scene?.trace?.cards.get(one);
    return card ? [card.column * COLUMN, card.y] : [one.x, one.y];
  }

  /** Everything that is shown comes into sight. `isAtOnce` is for the first time, when nothing was there before. */
  fit(isAtOnce = false): void {
    const scene = this.#scene;
    if (!scene || !this.#width) return;
    const { trace, chosen } = scene;
    if (trace && chosen) {
      const points = [...[...trace.cards.keys()].map((one) => this.#spot(one)), ...trace.more.map(({ column, y }): Point => [column * COLUMN, y])];
      const { isWider, ...goal } = around(points, this.#room, [WIDE / 2 + 16, 66], this.#width > NARROW ? 0.9 : 0.7, 1.15);
      // There is no room for all columns. The one in the middle counts, and then those beside it.
      if (isWider) goal.x = besideIt({ ...goal, x: middle(this.#spot(chosen), this.#room, goal.scale).x }, points, this.#room, WIDE / 2 + 16).x;
      this.#goTo(goal, isAtOnce);
    } else this.#fitOn(scene.shown, 1.6, isAtOnce);
  }

  #fitOn(things: Iterable<Thing>, most: number, isAtOnce = false): void {
    const points = [...things].map((one) => this.#spot(one));
    if (!points.length) return;
    const { isWider: _, ...goal } = around(points, this.#room, [46, 40], 0.12, most);
    this.#goTo(goal, isAtOnce);
  }

  #goTo(goal: Camera, isAtOnce = false): void {
    if (isAtOnce) [this.#camera, this.#goal] = [goal, undefined];
    else this.#goal = goal;
    this.draw();
  }

  /** Puts one thing in the middle, close enough to read what is around it. */
  center(one: Thing): void {
    this.#goTo(middle(this.#spot(one), this.#room, Math.max(this.#camera.scale, 1.15)));
  }

  /** Moves only if something that belongs to the chosen thing is out of sight. */
  bringNear(): void {
    const { left, top, width, height } = this.#room;
    const { x, y, scale } = this.#camera;
    const near = [...(this.#near() ?? [])].slice(0, 40);
    const isOut = (one: Thing) => {
      const [atX, atY] = [one.x * scale + x, one.y * scale + y];
      return atX < left || atX > left + width || atY < 0 || atY > top + height;
    };
    if (near.some(isOut)) this.#fitOn(near, scale);
  }

  zoom(by: number, at: Point = [this.#width / 2, this.#height / 2]): void {
    this.#goal = undefined;
    this.#camera = zoomed(this.#camera, by, at);
    this.draw();
  }

  move(x: number, y: number): void {
    this.#goal = undefined;
    this.#camera = { ...this.#camera, x: this.#camera.x + x, y: this.#camera.y + y };
    this.draw();
  }

  // ---- Hands ----

  #point({ clientX, clientY }: { clientX: number; clientY: number }): Point {
    const { left, top } = this.#canvas.getBoundingClientRect();
    return [clientX - left, clientY - top];
  }

  /** What lies there: a thing, or the button for the rest of a column. */
  #under([atX, atY]: Point): { thing?: Thing; more?: string } {
    const { trace, shown = new Set<Thing>() } = this.#scene ?? {};
    const { x: left, y: top, scale } = this.#camera;
    const [x, y] = [(atX - left) / scale, (atY - top) / scale];
    if (trace) {
      const thing = [...trace.cards.keys()].find((one) => Math.abs(one.nowX - x) < WIDE / 2 && Math.abs(one.nowY - y) < HIGH / 2);
      const more = trace.more.find((one) => Math.abs(one.column * COLUMN - x) < WIDE / 2 && Math.abs(one.y - y) < 18)?.id;
      return thing ? { thing } : more === undefined ? {} : { more };
    }
    let [best, least] = [undefined as Thing | undefined, 7];
    for (const one of shown) {
      const length = Math.hypot(one.nowX - x, one.nowY - y) * scale - radius(one, scale);
      if (length < least) [best, least] = [one, length];
    }
    return best ? { thing: best } : {};
  }

  down(event: PointerEvent): void {
    this.#canvas.setPointerCapture(event.pointerId);
    this.#start = this.#point(event);
    this.#fingers.set(event.pointerId, this.#start);
    this.#hasMoved = false;
    this.#held = !this.#scene?.trace ? this.#under(this.#start).thing : undefined;
    this.#goal = undefined;
  }

  over(event: PointerEvent): void {
    const now = this.#point(event);
    const before = this.#fingers.get(event.pointerId);
    if (!before) return this.#hover(now);
    const other = [...this.#fingers].find(([id]) => id !== event.pointerId)?.[1];
    const [x, y] = [now[0] - before[0], now[1] - before[1]];
    if (other) {
      const apart = ([atX, atY]: Point) => Math.hypot(atX - other[0], atY - other[1]);
      this.zoom(apart(now) / Math.max(1, apart(before)), [(now[0] + other[0]) / 2, (now[1] + other[1]) / 2]);
      this.#hasMoved = true;
    } else if (this.#hasMoved || Math.hypot(now[0] - this.#start[0], now[1] - this.#start[1]) > 4) {
      this.#hasMoved = true;
      const held = this.#held;
      if (held) {
        held.x = held.nowX = held.x + x / this.#camera.scale;
        held.y = held.nowY = held.y + y / this.#camera.scale;
        this.draw();
      } else this.move(x, y);
    }
    this.#fingers.set(event.pointerId, now);
  }

  up(event: PointerEvent, isLost = false): void {
    this.#fingers.delete(event.pointerId);
    this.#held = undefined;
    if (isLost || this.#hasMoved || this.#fingers.size) return;
    const { thing, more } = this.#under(this.#point(event));
    if (more !== undefined) this.#hands().onMore?.(more);
    // Beside the cards of a trace there is nothing that a press could mean.
    else if (thing || !this.#scene?.trace) this.#hands().onChoose(thing);
  }

  twice(event: MouseEvent): void {
    const { thing } = this.#under(this.#point(event));
    if (thing) this.#hands().onTrace?.(thing);
  }

  leave(): void {
    if (!this.#hovered) return;
    this.#hovered = undefined;
    this.draw();
  }

  /** A wheel comes in large steps and zooms. Two fingers on a plate come in small ones and move, or pinch. */
  wheel(event: WheelEvent): void {
    event.preventDefault();
    const { deltaX, deltaY, ctrlKey, metaKey } = event;
    if (ctrlKey || metaKey || (!deltaX && Math.abs(deltaY) >= 40)) this.zoom(Math.exp(-Math.max(-60, Math.min(60, deltaY)) * (ctrlKey ? 0.012 : 0.004)), this.#point(event));
    else this.move(-deltaX, -deltaY);
  }

  #hover(at: Point): void {
    const { thing, more } = this.#under(at);
    this.#canvas.style.cursor = thing || more !== undefined ? "pointer" : "grab";
    if (thing === this.#hovered) return;
    this.#hovered = thing;
    this.draw();
  }

  // ---- Drawing ----

  /** Draws with the next picture of the screen, and goes on until nothing moves. */
  draw(): void {
    this.#frame ||= requestAnimationFrame(() => {
      this.#frame = 0;
      if (this.#paint()) this.draw();
    });
  }

  /** What belongs to the thing under the hand, or to the chosen one. All else steps back. */
  #near(): Set<Thing> | undefined {
    const { trace, chosen, lines = [] } = this.#scene ?? {};
    const one = this.#hovered ?? (trace ? undefined : chosen);
    if (!one) return undefined;
    const near = new Set([one]);
    for (const { from, to } of lines) {
      if (from === one) near.add(to);
      if (to === one) near.add(from);
    }
    if (needsLook(one)) for (const next of followsFrom(one)) near.add(next);
    return near;
  }

  /** Whether something still moves. */
  #paint(): boolean {
    const scene = this.#scene;
    const [pen, sharp] = [this.#pen, devicePixelRatio || 1];
    pen.setTransform(sharp, 0, 0, sharp, 0, 0);
    pen.clearRect(0, 0, this.#width, this.#height);
    if (!scene) return false;
    const isMoving = this.#step(scene);
    const near = this.#near();
    this.#paintLines(scene, near);
    if (scene.trace) this.#paintCards(scene, scene.trace, near);
    else this.#paintMap(scene, near);
    pen.globalAlpha = 1;
    return isMoving;
  }

  #step({ things, shown, trace, isCalm }: Scene): boolean {
    let isMoving = false;
    const part = isCalm ? 1 : 0.16;
    const goal = this.#goal;
    if (goal) {
      const { x, y, scale } = this.#camera;
      this.#camera = { x: x + (goal.x - x) * part, y: y + (goal.y - y) * part, scale: scale + (goal.scale - scale) * part };
      if (Math.abs(goal.x - x) > 0.4 || Math.abs(goal.y - y) > 0.4 || Math.abs(goal.scale - scale) > 0.001) isMoving = true;
      else this.#goal = undefined;
    }
    for (const one of things) {
      const [x, y] = this.#spot(one);
      const wanted = shown.has(one) && (!trace || trace.cards.has(one)) ? 1 : 0;
      one.nowX += (x - one.nowX) * part;
      one.nowY += (y - one.nowY) * part;
      one.seen += (wanted - one.seen) * (isCalm ? 1 : 0.2);
      if (Math.abs(x - one.nowX) + Math.abs(y - one.nowY) > 0.4 || Math.abs(wanted - one.seen) > 0.01) isMoving = true;
    }
    return isMoving;
  }

  #at(one: Thing): Point {
    const { x, y, scale } = this.#camera;
    return [one.nowX * scale + x, one.nowY * scale + y];
  }

  #paintLines({ lines, trace }: Scene, near: Set<Thing> | undefined): void {
    const [pen, inks] = [this.#pen, this.#inks];
    for (const line of lines) {
      const { from, to, kind } = line;
      const seen = Math.min(from.seen, to.seen);
      const cards = trace && ([trace.cards.get(from), trace.cards.get(to)] as const);
      if (seen < 0.05 || (cards && !(cards[0] && cards[1]))) continue;
      const isNear = near?.has(from) && near.has(to);
      const isOld = carriesOld(line);
      pen.globalAlpha = seen * (near && !isNear ? 0.12 : kind === "rests" || isNear ? 0.95 : 0.75);
      pen.strokeStyle = isOld ? inks["dot-old"] : isNear ? inks.act : kind === "rests" ? inks.strong : inks.edge;
      pen.lineWidth = isOld || isNear ? 1.8 : kind === "rests" ? 1.3 : 1;
      pen.setLineDash(kind === "made" ? [2, 4] : kind === "approved" ? [7, 4] : []);
      pen.beginPath();
      const [[fromX, fromY], [toX, toY]] = [this.#at(from), this.#at(to)];
      if (!cards) {
        pen.moveTo(fromX, fromY);
        pen.lineTo(toX, toY);
        pen.stroke();
        continue;
      }
      if (cards[0]!.column === cards[1]!.column) continue;
      const { scale } = this.#camera;
      const way = cards[0]!.column > cards[1]!.column ? 1 : -1;
      const [begin, end] = [toX + ((way * WIDE) / 2) * scale, fromX - ((way * WIDE) / 2) * scale];
      pen.moveTo(begin, toY);
      pen.bezierCurveTo(begin + way * 34 * scale, toY, end - way * 34 * scale, fromY, end, fromY);
      pen.stroke();
      pen.setLineDash([]);
      pen.fillStyle = pen.strokeStyle;
      pen.beginPath();
      pen.moveTo(end, fromY);
      pen.lineTo(end - way * 7, fromY - 4);
      pen.lineTo(end - way * 7, fromY + 4);
      pen.fill();
    }
    pen.setLineDash([]);
  }

  #paintCards({ things, chosen, by, below }: Scene, { cards, heads, more }: Trace, near: Set<Thing> | undefined): void {
    const [pen, inks, { x: left, y: top, scale }] = [this.#pen, this.#inks, this.#camera];
    const [wide, high] = [WIDE * scale, HIGH * scale];
    pen.textBaseline = "middle";
    for (const one of things) {
      if (one.seen <= 0.05 || !cards.has(one)) continue;
      const [x, y] = this.#at(one);
      const isChosen = one === chosen;
      pen.globalAlpha = one.seen * (near && !near.has(one) ? 0.35 : 1);
      pen.fillStyle = isChosen ? inks.sel : inks.bg;
      pen.strokeStyle = isChosen || one === this.#hovered ? inks.act : needsLook(one) ? this.#inkOf(one, by) : inks.line;
      pen.lineWidth = isChosen ? 2 : 1.4;
      pen.beginPath();
      pen.roundRect(x - wide / 2, y - high / 2, wide, high, 9 * scale);
      pen.fill();
      pen.stroke();
      pen.fillStyle = this.#inkOf(one, by);
      if (one.mark) this.#sign(one.mark, x - wide / 2 + 16 * scale, y, 17 * scale, this.#inkOf(one, by));
      else this.#shape(one, x - wide / 2 + 16 * scale, y, 5.5 * scale);
      pen.textAlign = "left";
      const [start, room] = [x - wide / 2 + 30 * scale, wide - 40 * scale];
      pen.fillStyle = inks.ink;
      this.#font(14 * scale, 600);
      pen.fillText(this.#cut(one.title, room), start, y - 8 * scale);
      pen.fillStyle = inks.soft;
      this.#font(12.5 * scale);
      pen.fillText(this.#cut(below(one), room), start, y + 10 * scale);
    }
    pen.globalAlpha = 1;
    pen.textAlign = "center";
    for (const { says, column, y } of heads) {
      pen.fillStyle = inks.soft;
      this.#font(13.5 * scale, 500);
      pen.fillText(says, column * COLUMN * scale + left, y * scale + top);
    }
    for (const { count, column, y } of more) {
      const [atX, atY] = [column * COLUMN * scale + left, y * scale + top];
      pen.fillStyle = inks.hover;
      pen.beginPath();
      pen.roundRect(atX - wide / 2, atY - 17 * scale, wide, 34 * scale, 9 * scale);
      pen.fill();
      pen.fillStyle = inks.ink;
      this.#font(14 * scale);
      pen.fillText(`Show ${count} more`, atX, atY);
    }
  }

  #paintMap({ things, places, chosen, by, hasPlaceNames }: Scene, near: Set<Thing> | undefined): void {
    const [pen, inks, { scale }] = [this.#pen, this.#inks, this.#camera];
    const names: { rank: number; one: Thing; x: number; y: number }[] = [];
    for (const one of things) {
      const [x, y] = this.#at(one);
      if (one.seen < 0.05 || x < -60 || y < -60 || x > this.#width + 60 || y > this.#height + 60) continue;
      const r = radius(one, scale);
      const isBack = near !== undefined && !near.has(one);
      const alpha = one.seen * (isBack ? 0.16 : 1);
      if (needsLook(one)) {
        pen.fillStyle = this.#inkOf(one, by);
        pen.globalAlpha = alpha * 0.25;
        this.#ring(x, y, r + 8);
        pen.fill();
      }
      pen.globalAlpha = alpha;
      pen.fillStyle = this.#inkOf(one, by);
      this.#shape(one, x, y, r);
      if (one.mark && r >= SIGN_FROM) {
        if ("own" in one.mark) {
          pen.fillStyle = inks.bg;
          this.#ring(x, y, r - 1.5);
          pen.fill();
        }
        this.#sign(one.mark, x, y, r * 1.45, inks.bg);
      }
      if (by === "place" && one.standing === "approved" && one.kind === "page") {
        pen.strokeStyle = inks["dot-approved"];
        pen.lineWidth = 2;
        this.#ring(x, y, r + 3);
        pen.stroke();
      }
      if (one === chosen) {
        pen.strokeStyle = inks.act;
        pen.lineWidth = 2.5;
        this.#ring(x, y, r + 6);
        pen.stroke();
      }
      const rank = one === this.#hovered || one === chosen ? 999 : near ? 500 + one.r : needsLook(one) ? 300 : one.r * scale;
      if (!isBack) names.push({ rank, one, x, y: y + r + 4 });
    }
    // The names of places come first, and the more a thing matters, the sooner its name gets the room.
    const taken: Room[] = [];
    if (!near && hasPlaceNames) this.#paintPlaces(things, places, taken);
    pen.textAlign = "center";
    pen.textBaseline = "top";
    this.#font(12.5);
    for (const { rank, one, x, y } of names.sort((first, second) => second.rank - first.rank)) {
      if (rank < 5.2) break;
      const title = one.title.length > LONGEST ? `${one.title.slice(0, LONGEST - 1)}…` : one.title;
      const half = pen.measureText(title).width / 2 + 3;
      const room = { left: x - half, top: y, width: half * 2, height: 16 };
      if (rank < 900 && taken.some((other) => isOver(room, other))) continue;
      taken.push(room);
      pen.globalAlpha = one.seen;
      this.#outlined(title, x, y, 4, rank >= 300 ? inks.ink : inks.soft);
    }
  }

  #paintPlaces(things: readonly Thing[], places: readonly GraphPlace[], taken: Room[]): void {
    const [pen, { x: left, y: top, scale }] = [this.#pen, this.#camera];
    pen.textAlign = "center";
    pen.textBaseline = "middle";
    this.#font(15, 700);
    pen.globalAlpha = Math.max(0, Math.min(1, (1.7 - scale) / 0.5));
    if (pen.globalAlpha < 0.05) return;
    for (const place of places) {
      const own = things.filter((one) => one.seen > 0.5 && one.place === place);
      if (own.length < 5) continue;
      const x = (own.reduce((sum, { nowX }) => sum + nowX, 0) / own.length) * scale + left;
      const y = Math.min(...own.map(({ nowY }) => nowY)) * scale + top - 24;
      const half = pen.measureText(place.name).width / 2 + 5;
      this.#outlined(place.name, x, y, 5, this.#inks[`dot-${place.dot}`]);
      taken.push({ left: x - half, top: y - 11, width: half * 2, height: 22 });
    }
  }

  /** Words with the ground around them, so that a line behind them does not disturb. */
  #outlined(words: string, x: number, y: number, width: number, ink: string): void {
    const pen = this.#pen;
    pen.strokeStyle = this.#inks.bg;
    pen.lineWidth = width;
    pen.lineJoin = "round";
    pen.strokeText(words, x, y);
    pen.fillStyle = ink;
    pen.fillText(words, x, y);
  }

  #inkOf(one: Thing, by: ColorsBy): string {
    return this.#inks[`dot-${dotOf(one, by)}`];
  }

  #ring(x: number, y: number, r: number): void {
    this.#pen.beginPath();
    this.#pen.arc(x, y, r, 0, 7);
  }

  /** A value is a diamond, a task a square, and all else is round. */
  #shape({ kind }: Thing, x: number, y: number, r: number): void {
    const pen = this.#pen;
    pen.beginPath();
    if (kind === "value") {
      pen.moveTo(x, y - r * 1.2);
      pen.lineTo(x + r * 1.2, y);
      pen.lineTo(x, y + r * 1.2);
      pen.lineTo(x - r * 1.2, y);
      pen.closePath();
    } else if (kind === "task") pen.roundRect(x - r * 0.85, y - r * 0.85, r * 1.7, r * 1.7, r * 0.35);
    else pen.arc(x, y, r, 0, 7);
    pen.fill();
  }

  readonly #signs = new Map<SignName, Path2D>();
  #sign(mark: Mark, x: number, y: number, size: number, ink: string): void {
    const pen = this.#pen;
    if ("own" in mark) {
      pen.fillStyle = this.#inks.ink;
      pen.textAlign = "center";
      pen.textBaseline = "middle";
      this.#font(size * 0.8);
      pen.fillText(mark.own, x, y);
      return;
    }
    const line = this.#signs.get(mark.sign) ?? new Path2D(lineOf(mark.sign));
    this.#signs.set(mark.sign, line);
    pen.save();
    pen.translate(x - size / 2, y - size / 2);
    pen.scale(size / 24, size / 24);
    pen.strokeStyle = ink;
    pen.lineWidth = 2;
    pen.lineCap = pen.lineJoin = "round";
    pen.stroke(line);
    pen.restore();
  }

  #font(size: number, weight = 400): void {
    this.#pen.font = `${weight} ${size}px ${FONT}`;
  }

  #cut(all: string, room: number): string {
    // A value can be very long, and no room holds more than this.
    const words = all.length > MOST_LETTERS ? `${all.slice(0, MOST_LETTERS)}…` : all;
    if (this.#pen.measureText(words).width <= room) return words;
    const letters = [...words];
    while (letters.length && this.#pen.measureText(`${letters.join("")}…`).width > room) letters.pop();
    return `${letters.join("")}…`;
  }
}

const MOST_LETTERS = 120;
const radius = ({ r }: Thing, scale: number): number => Math.max(2.6, r * Math.pow(scale, 0.8));
const isOver = (one: Room, other: Room): boolean => one.left < other.left + other.width && one.left + one.width > other.left && one.top < other.top + other.height && one.top + one.height > other.top;
