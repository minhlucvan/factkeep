import type { MouseEvent, ReactNode } from "react";

import { Sign, type SignName } from "./signs.tsx";
import { Tile, type Look } from "./tile.tsx";

export type TableColumn = { id: string; name: string; sign: SignName; isNumber?: boolean; unit?: string | undefined };
/** `says` stands at the end of the line of the name. */
export type TableRow = { id: string; look: Look; name: ReactNode; says?: ReactNode; href: string; cells: Record<string, ReactNode> };

/** Pages with their properties. `name` says what they are, for a screen reader. `sign` stands before the word `first`. `heading` draws what stands above a column,
 * such as a button that has the sign and the name inside. */
export function Table({ name, first, sign, columns, rows, heading, onOpen }: { name: string; first: string; sign?: SignName; columns: readonly TableColumn[]; rows: readonly TableRow[]; heading?: (column: TableColumn, inside: ReactNode) => ReactNode; onOpen: (id: string, event: MouseEvent) => void }) {
  return (
    // It can be wider than the page. Whoever has only keys moves it with the arrows.
    <div className="tw2" role="region" aria-label={name} tabIndex={0}>
      <table className="grid2">
        <thead>
          <tr>
            <th scope="col">
              <span>
                {sign && <Sign name={sign} />}
                {first}
              </span>
            </th>
            {columns.map((column) => {
              const inside = (
                <>
                  <Sign name={column.sign} />
                  {column.name}
                  {column.unit && <small className="soft">{column.unit}</small>}
                </>
              );
              return (
                <th scope="col" key={column.id}>
                  {heading?.(column, inside) ?? <span>{inside}</span>}
                </th>
              );
            })}
          </tr>
        </thead>
        <tbody data-list="">
          {rows.map((row) => (
            <tr key={row.id}>
              <th scope="row">
                <div className="named">
                  <a className="nm" href={row.href} onClick={(event) => onOpen(row.id, event)}>
                    <Tile look={row.look} />
                    <span>{row.name}</span>
                  </a>
                  {row.says}
                </div>
              </th>
              {columns.map((column) => (
                <td key={column.id} className={column.isNumber ? "num" : undefined}>
                  {row.cells[column.id]}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
