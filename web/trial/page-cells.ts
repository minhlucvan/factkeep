/** One cell and what ends it. In marks it can hold lines and tabs, and a mark inside is written twice. */
const CELL = /"((?:[^"]|"")*)"(?=[\t\n]|$)|[^\t\n]*/y;

/** The cells that a spreadsheet copied, or nothing if these are only words. */
export function cellsOf(copied: string): string[][] | undefined {
  const words = copied.replace(/\n$/, "");
  if (!words.includes("\t")) return undefined;
  const rows: string[][] = [[]];
  for (let at = 0; at <= words.length; at++) {
    CELL.lastIndex = at;
    const [all = "", inside] = CELL.exec(words) ?? [];
    // Marks stand around a cell only if it needs them. Else a person wrote them.
    const cell = inside !== undefined && /[\t\n"]/.test(inside) ? inside.replaceAll('""', '"') : all;
    // A cell of a page is one line.
    rows.at(-1)?.push(cell.replace(/[\t\n]+/g, " "));
    at += all.length;
    if (words[at] === "\n") rows.push([]);
  }
  const width = rows[0]?.length ?? 0;
  // Lines of a program begin with a tab too.
  const isTable = width > 1 && rows.every((row) => row.length === width) && rows.some(([first]) => first !== "");
  return isTable ? rows : undefined;
}
