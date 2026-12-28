import { query } from "box:query";
import { sum } from "box:number";

export const needs = { fields: ["tea", "day", "moved"] };

export default query(({ rows }) => {
  const stock = {};
  const lowest = {};
  const byDay = [...rows].sort((one, other) => (one.value.day < other.value.day ? -1 : one.value.day > other.value.day ? 1 : 0));
  byDay.forEach(({ value: { tea, day, moved } }, at) => {
    stock[tea] = sum([stock[tea] ?? 0, moved]);
    // Only the end of a day counts, so a sale before a delivery on one day is no low.
    if (byDay.slice(at + 1).some(({ value }) => value.tea === tea && value.day === day)) return;
    if (!lowest[tea] || stock[tea] < lowest[tea].left) lowest[tea] = { tea, day, left: stock[tea] };
  });
  return Object.values(lowest);
});
