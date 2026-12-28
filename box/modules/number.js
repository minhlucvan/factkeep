const { add, subtract, multiply, compare, divide: share, readNumber, mustBeText, mustBeList, mustBePlaces, exact, given } = globalThis.inside;

const each = (numbers, who) => mustBeList(numbers, who).map((number, at) => exact(number, `${who}, place ${at + 1}`));
const total = (all) => all.reduce((sum, one) => add(sum, one), "0");
const size = (number) => (number.startsWith("-") ? number.slice(1) : number);

export const sum = (numbers) => given(total(each(numbers, "sum")));
export const minus = (from, what) => given(subtract(exact(from, "minus"), exact(what, "minus")));
export const times = (one, other) => given(multiply(exact(one, "times"), exact(other, "times")));

export function divide(what, by, how) {
  const [top, below] = [exact(what, "divide"), exact(by, "divide")];
  const places = mustBePlaces(how, "divide");
  if (compare(below, "0") === 0) throw new Error("divide: nothing can be divided by zero. Look at the number first");
  return given(share(top, below, places, false));
}

export const round = (number, how) => given(share(exact(number, "round"), "1", mustBePlaces(how, "round"), false));

export function average(numbers, how) {
  const all = each(numbers, "average");
  const places = mustBePlaces(how, "average");
  if (!all.length) throw new Error("average: the list is empty. Look at its length first");
  return given(share(total(all), String(all.length), places, false));
}

export function median(numbers) {
  const all = each(numbers, "median").sort(compare);
  if (!all.length) throw new Error("median: the list is empty. Look at its length first");
  const middle = all.length >> 1;
  return given(all.length % 2 ? all[middle] : multiply(add(all[middle - 1], all[middle]), "0.5"));
}

export function change(before, after, how) {
  const [from, to] = [exact(before, "change"), exact(after, "change")];
  if (compare(from, "0") === 0) throw new Error("change: a move from 0 has no percent. Use `minus`, or answer that it cannot be told");
  const moved = multiply(subtract(to, from), "100");
  return given(how === undefined ? share(moved, size(from), 2, true) : share(moved, size(from), mustBePlaces(how, "change"), false));
}

export function within(number, of, limit) {
  const [one, other] = [exact(number, "within"), exact(of, "within")];
  const kinds = ["percent", "by"].filter((kind) => limit?.[kind] !== undefined);
  if (kinds.length !== 1) throw new Error("within: give one of `{ percent: 2 }` and `{ by: 0.1 }` as the limit");
  const most = exact(limit[kinds[0]], "within");
  if (compare(most, "0") < 0) throw new Error(`within: a limit cannot be below zero, and this one is ${most}`);
  const far = size(subtract(one, other));
  // Without a division, so nothing is rounded.
  return (kinds[0] === "by" ? compare(far, most) : compare(multiply(far, "100"), multiply(most, size(other)))) <= 0;
}

export function read(words, how) {
  const text = mustBeText(words, "read").trim();
  return given(readNumber(text, how?.decimal, "read"));
}
