import type { Kind } from "../../client/shapes.ts";
import type { ShownColumn, ShownValue } from "../../client/views.ts";
import { isDay } from "../folder/index.tsx";
import { dayWords, withUnit } from "../words.ts";

/** The number as people write it. All its digits stay, because the server has rounded it already. */
export function numberWords(number: string): string {
  const [, sign = "", whole = "", rest = ""] = /^(-?)(\d+)(\.\d+)?$/.exec(number) ?? [];
  return whole ? `${sign && "\u2212"}${whole.replace(/\B(?=(\d{3})+$)/g, ",")}${rest}` : number;
}

const MONTH = /^\d{4}-\d{2}$/;
const monthName = new Intl.DateTimeFormat("en-GB", { month: "short", year: "numeric", timeZone: "UTC" });

/** One word of a value. A group of days can be a month, such as `2026-12`. */
export function wordOf(word: string, kind: Kind): string {
  if (kind === "number") return numberWords(word);
  if (kind === "check") return word === "true" ? "Yes" : word === "false" ? "No" : word;
  if (kind === "date" && isDay(word)) return dayWords(word).replaceAll(" ", "\u00a0");
  if (kind === "date" && MONTH.test(word) && !Number.isNaN(Date.parse(`${word}-01`))) return monthName.format(new Date(`${word}-01`)).replaceAll(" ", "\u00a0");
  return word;
}

/** All of a value in one line. */
export const lineOf = ({ words = [], unit }: ShownValue, column?: Partial<ShownColumn>): string => withUnit(words.map((one) => wordOf(one, column?.type ?? "words")).join(", "), unit ?? column?.unit);

/** What a bar or a point stands for. Nothing if there is no value: then none is drawn, and never one of nought. */
export function amountOf(value: ShownValue | undefined): number | undefined {
  const number = value?.words?.length === 1 ? Number(value.words[0]) : NaN;
  return Number.isFinite(number) ? number : undefined;
}

/** Where each amount stands between the least and the most, in percent. Nought is always within, so that a bar twice as long
 * is twice as much. */
export function scaleOf(all: readonly number[]): (amount: number) => number {
  const [least, most] = [Math.min(0, ...all), Math.max(0, ...all)];
  return (amount) => (most === least ? 0 : ((amount - least) / (most - least)) * 100);
}
