import { useState } from "react";

import type { Block } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { many } from "../words.ts";
import { Gone, New } from "./marks.tsx";

/** Nobody reads more rows than this at once, and a browser takes long to draw them. */
const MOST = 200;

/** A table, with a mark at each cell, row and column that is not as it was. Without `isWhole`, rows that are the same
 * are only counted. */
export function TableOf({ block, isWhole }: { block: Extract<Block, { shape: "table" }>; isWhole: boolean }) {
  const [isLong, setLong] = useState(false);
  const { columns, change, cells = [], new_rows = [], gone_rows = [], new_columns = [], gone_columns = [], reordered } = block;
  const before = new Map(cells.map(([row, column, was]) => [`${row} ${column}`, was]));
  const [freshRows, freshColumns] = [new Set(new_rows), new Set(new_columns)];
  const touched = new Set([...new_rows, ...cells.map(([row]) => row)]);
  const all = block.rows.map((row, at) => ({ row, at }));
  // In a new column every row has something new.
  const now = isWhole || change !== "changed" || new_columns.length ? all : all.filter(({ at }) => touched.has(at));
  const alike = all.length - now.length;
  const [shown, gone] = isLong ? [now, gone_rows] : [now.slice(0, MOST), gone_rows.slice(0, MOST)];
  const rest = now.length + gone_rows.length - shown.length - gone.length;
  return (
    <>
      {(now.length > 0 || gone_rows.length > 0 || change !== "changed") && (
        <div className="table" role="region" aria-label={block.heading ?? "Table"} tabIndex={0}>
          <table>
            <thead>
              <tr>
                {columns.map((name, at) => (
                  <th key={at} scope="col">
                    {freshColumns.has(at) ? <New says="New column">{name}</New> : name}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {shown.map(({ row, at }) => (
                <tr key={at}>
                  {row.map((cell, place) => {
                    const was = before.get(`${at} ${place}`);
                    if (was !== undefined) {
                      return (
                        <td key={place}>
                          <Gone says="gone">{was || "empty"}</Gone> <New says="new">{cell || "empty"}</New>
                        </td>
                      );
                    }
                    const isFresh = freshRows.has(at);
                    return <td key={place}>{isFresh || freshColumns.has(place) ? <New says={isFresh && place === 0 ? "New row" : undefined}>{cell}</New> : cell}</td>;
                  })}
                </tr>
              ))}
              {gone.map((row, at) => (
                <tr key={`gone ${at}`}>
                  {row.map((cell, place) => (
                    <td key={place}>
                      <Gone says={place === 0 ? "Gone row" : undefined}>{cell}</Gone>
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      {rest > 0 && <Button onClick={() => setLong(true)}>{`Show the other ${many(rest, "row")}`}</Button>}
      {alike > 0 && <p className="soft small">{`${many(alike, "row is", "rows are")} the same.`}</p>}
      {gone_columns.length > 0 && (
        <p className="small">
          {"Columns that are gone: "}
          <Gone>{gone_columns.join(", ")}</Gone>
        </p>
      )}
      {reordered && <p className="small">{`The ${reordered} are in another order than before.`}</p>}
    </>
  );
}
