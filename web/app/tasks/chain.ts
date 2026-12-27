export type Place = { x: number; y: number };

/** In the units of the drawing, which are pixels until someone makes their letters larger. */
export const SIZE = { wide: 186, tall: 56, between: 46, below: 14, edge: 4 } as const;

/** Where each task of a chain stands: one step after the last one that it follows. */
export function drawn(keys: readonly string[], arrows: readonly { from: string; to: string }[]): { boxes: Map<string, Place>; lines: { from: Place; to: Place; at: number }[]; width: number; height: number } {
  const step = new Map(keys.map((key) => [key, 0]));
  // A circle cannot be stored, but nothing here may go on for ever.
  for (let turn = 0, isMoved = true; isMoved && turn < keys.length; turn++) {
    isMoved = false;
    for (const { from, to } of arrows) {
      const [before, after] = [step.get(from), step.get(to)];
      if (before === undefined || after === undefined || after > before) continue;
      step.set(to, before + 1);
      isMoved = true;
    }
  }
  const columns = [...new Set(step.values())].sort((one, two) => one - two).map((at) => keys.filter((key) => step.get(key) === at));
  const { wide, tall, between, below, edge } = SIZE;
  const long = (many: number) => many * (tall + below) - below;
  const whole = long(Math.max(...columns.map(({ length }) => length)));
  const boxes = new Map(
    columns.flatMap((column, x) => column.map((key, y): [string, Place] => [key, { x: edge + x * (wide + between), y: edge + (whole - long(column.length)) / 2 + y * (tall + below) }])),
  );
  const lines = arrows.flatMap(({ from, to }, at) => {
    const [one, two] = [boxes.get(from), boxes.get(to)];
    return one && two ? [{ from: { x: one.x + wide, y: one.y + tall / 2 }, to: { x: two.x, y: two.y + tall / 2 }, at }] : [];
  });
  return { boxes, lines, width: columns.length * (wide + between) - between + 2 * edge, height: whole + 2 * edge };
}
