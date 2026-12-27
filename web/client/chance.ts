/** Numbers that look random and are the same on every computer, for tests. */
export function chance(seed: number): (below: number) => number {
  let now = seed >>> 0 || 1;
  return (below) => {
    now ^= now << 13;
    now ^= now >>> 17;
    now = (now ^ (now << 5)) >>> 0;
    return now % below;
  };
}
