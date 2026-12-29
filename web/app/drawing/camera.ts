/** Which part of the drawing is in sight: where its middle stands on the screen, and how large it is. */
export type Camera = { x: number; y: number; scale: number };
export type Room = { left: number; top: number; width: number; height: number };
export type Point = readonly [x: number, y: number];

const [LEAST, MOST] = [0.12, 5];
const between = (least: number, value: number, most: number) => Math.max(least, Math.min(most, value));

/** So that all these points are in the room, with this much around them, and no larger than `most`. */
export function around(points: readonly Point[], room: Room, [padX, padY]: Point, least: number, most: number): Camera & { isWider: boolean } {
  const [xs, ys] = [points.map(([x]) => x), points.map(([, y]) => y)];
  const [left, right] = [Math.min(...xs) - padX, Math.max(...xs) + padX];
  const [top, bottom] = [Math.min(...ys) - padY, Math.max(...ys) + padY];
  const scale = Math.max(least, Math.min(most, room.width / (right - left), room.height / (bottom - top)));
  return { ...middle([(left + right) / 2, (top + bottom) / 2], room, scale), isWider: (right - left) * scale > room.width };
}

/** So that this point stands in the middle of the room. */
export const middle = ([x, y]: Point, { left, top, width, height }: Room, scale: number): Camera => ({ scale, x: left + width / 2 - x * scale, y: top + height / 2 - y * scale });

/** For points that need more width than the room has: moves them so far to one side that none of the room stays empty while
 * others are out of sight on the other side. */
export function besideIt(camera: Camera, points: readonly Point[], room: Room, padX: number): Camera {
  const at = points.map(([x]) => x * camera.scale + camera.x);
  const pad = padX * camera.scale;
  const [atLeft, atRight] = [Math.min(...at) - pad - room.left, room.left + room.width - Math.max(...at) - pad];
  return { ...camera, x: camera.x + (atLeft > 0 ? -atLeft : atRight > 0 ? atRight : 0) };
}

/** Closer or further away, while the point under the hand stays there. */
export function zoomed(camera: Camera, by: number, [x, y]: Point): Camera {
  const scale = between(LEAST, camera.scale * by, MOST);
  const change = scale / camera.scale;
  return { scale, x: x - (x - camera.x) * change, y: y - (y - camera.y) * change };
}
