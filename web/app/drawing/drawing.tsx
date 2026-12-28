import { useLayoutEffect, useMemo, useRef, type KeyboardEvent, type RefObject } from "react";

import { useMedia } from "../using.tsx";
import { Board, NOTHING, type Hands, type Scene } from "./board.ts";
import { allOf, type Drawn, type GraphPlace, type Thing } from "./things.ts";
import "./drawing.css";

type Own = Hands & {
  things: readonly Thing[];
  places?: readonly GraphPlace[];
  /** What of it is seen. Without this it is everything. */
  drawn?: Drawn;
  chosen?: Thing | undefined;
  /** The words of a screen reader. All that the drawing says has to stand beside it in words too. */
  name: string;
  /** For whoever moves it from outside. */
  board?: RefObject<Board | null>;
  canvas?: RefObject<HTMLCanvasElement | null>;
  /** When these words change, all that is shown comes into sight again. The first ones do not count: whoever gives some knows
   * only from `onSize` what lies above the drawing. Without any it comes into sight at once. */
  refits?: string;
  /** Whether a thing that is chosen comes into the middle, or only into sight. */
  aim?: "center" | "near";
  onSize?: (width: number) => void;
} & Partial<Pick<Scene, "trace" | "by" | "below" | "hasPlaceNames" | "covers">>;

const MOVES: Record<string, [number, number]> = { ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] };

const noWords = () => "";
const nothing = () => NOTHING;

/** Things and the lines between them. It fills what it stands in, and a hand can move it, come closer and choose. */
export function Drawing({ things, places = [], drawn, chosen, trace, by = "place", below = noWords, hasPlaceNames = true, covers = nothing, name, board: boardOutside, canvas: canvasOutside, refits, aim = "near", onSize, ...hands }: Own) {
  const [ownBoard, ownCanvas] = [useRef<Board>(null), useRef<HTMLCanvasElement>(null)];
  const [board, canvas] = [boardOutside ?? ownBoard, canvasOutside ?? ownCanvas];
  const isCalm = useMedia("(prefers-reduced-motion: reduce)");
  const all = useMemo(() => drawn ?? allOf(things), [drawn, things]);
  const scene: Scene = { ...all, things, places, chosen, trace, by, below, hasPlaceNames, covers, isCalm };
  const sample = useRef<HTMLElement>(null);
  /** Nothing is in its place yet. */
  const isFirst = useRef(true);
  const now = useRef({ hands, onSize, refits });
  useLayoutEffect(() => {
    now.current = { hands, onSize, refits };
  });

  useLayoutEffect(() => {
    const own = canvas.current!;
    const one = new Board(own, () => now.current.hands);
    board.current = one;
    const read = () => one.readInks(sample.current!);
    read();
    const looks = matchMedia("(prefers-color-scheme: dark)");
    looks.addEventListener("change", read);
    const changes = new MutationObserver(read);
    changes.observe(document.documentElement, { attributes: true });
    const sizes = new ResizeObserver(([entry]) => {
      const { width, height } = entry!.contentRect;
      if (!width || !height) return;
      now.current.onSize?.(width);
      one.size(width, height);
      if (isFirst.current && now.current.refits !== undefined) return;
      one.fit(isFirst.current);
      isFirst.current = false;
    });
    sizes.observe(own);
    // React listens to a wheel without the right to stop the page from moving.
    const wheel = (event: WheelEvent) => one.wheel(event);
    own.addEventListener("wheel", wheel, { passive: false });
    return () => {
      one.end();
      looks.removeEventListener("change", read);
      changes.disconnect();
      sizes.disconnect();
      own.removeEventListener("wheel", wheel);
    };
  }, [board, canvas]);

  const last = useRef({ refits, chosen: scene.chosen?.id });
  useLayoutEffect(() => {
    const one = board.current!;
    one.show(scene);
    const { refits: before, chosen } = last.current;
    last.current = { refits, chosen: scene.chosen?.id };
    if (before !== refits) {
      one.fit(isFirst.current);
      isFirst.current = false;
    }
    if (before === refits && scene.chosen && scene.chosen.id !== chosen) {
      if (aim === "center") one.center(scene.chosen);
      else one.bringNear();
    }
  });

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.metaKey || event.ctrlKey || event.altKey) return;
    const move = MOVES[event.key];
    if (move) {
      board.current?.move(...move);
      event.preventDefault();
    } else if (event.key === "+" || event.key === "=") board.current?.zoom(1.25);
    else if (event.key === "-") board.current?.zoom(0.8);
  };
  return (
    <>
      <canvas
        ref={canvas}
        tabIndex={0}
        role="img"
        className="drawing-canvas"
        aria-label={name}
        onKeyDown={onKeyDown}
        onPointerDown={({ nativeEvent }) => board.current?.down(nativeEvent)}
        onPointerMove={({ nativeEvent }) => board.current?.over(nativeEvent)}
        onPointerUp={({ nativeEvent }) => board.current?.up(nativeEvent)}
        onPointerCancel={({ nativeEvent }) => board.current?.up(nativeEvent, true)}
        onPointerLeave={() => board.current?.leave()}
        onDoubleClick={({ nativeEvent }) => board.current?.twice(nativeEvent)}
      />
      <i ref={sample} hidden />
    </>
  );
}
