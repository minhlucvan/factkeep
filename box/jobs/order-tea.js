import { start, yes, no } from "box:start";

export default start(({ facts }) => {
  const low = facts.filter(({ value }) => value.stock < value.minimum);
  if (low.length < 3) return no(`only ${low.length} teas are below their minimum`);
  const ordered = low.filter(({ value }) => value.ordered).map(({ name }) => name);
  return ordered.length ? no(`already on order: ${ordered.join(", ")}`) : yes({ teas: low.map(({ name }) => name) });
});
