import { useLayoutEffect, useRef, type KeyboardEvent, type RefObject } from "react";

import { Board, NARROW, type Hands, type Scene } from "./board.ts";

type Own = Hands & {
  board: RefObject<Board | null>;
  canvas: RefObject<HTMLCanvasElement | null>;
  scene: Scene;
  /** When these words change, all that is shown comes into sight again. */
  refits: string;
  /** Whether a thing that is chosen comes into the middle, or only into sight. */
  aim: RefObject<"center" | "near">;
  onSize: (isWide: boolean) => void;
};

const MOVES: Record<string, [number, number]> = { ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] };

/** The drawing itself. All that it says stands beside it in words too. */
export function Map({ board, canvas, scene, refits, aim, onSize, ...hands }: Own) {
  const sample = useRef<HTMLElement>(null);
  /** Nothing is in its place yet. With the size it is known which boxes lie above the drawing, and then it is put there. */
  const isFirst = useRef(true);
  const now = useRef({ hands, onSize });
  useLayoutEffect(() => {
    now.current = { hands, onSize };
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
      now.current.onSize(width > NARROW);
      one.size(width, height);
      if (!isFirst.current) one.fit();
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
      if (aim.current === "center") one.center(scene.chosen);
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
        aria-label="The graph. Arrow keys move it, plus and minus zoom. Use the search to choose a page."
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
