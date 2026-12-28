const { kindOf, mustBeList, show } = globalThis.inside;

export const query = (look) =>
  kindOf("query", look, (rows) => {
    mustBeList(rows, "query").forEach((row, at) => {
      if (typeof row !== "object" || row === null || Array.isArray(row)) throw new Error(`query: row ${at + 1} has no names: ${show(row)}. Give an object, such as { sum: 4 }`);
    });
    return rows;
  });
