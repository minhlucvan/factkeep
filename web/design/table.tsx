import type { MouseEvent, ReactNode } from "react";

import { Sign, type SignName } from "./signs.tsx";
import { Tile, type Look } from "./tile.tsx";

export type TableColumn = { id: string; name: string; sign: SignName; isNumber?: boolean };
/** `says` stands small behind the name. */
export type TableRow = { id: string; look: Look; name: ReactNode; says?: ReactNode; href: string; cells: Record<string, ReactNode> };

/** Pages with their properties. `name` says what they are, for a screen reader. `heading` draws what stands above a column,
 * such as a button that has the sign and the name inside. */
export function Table({ name, first, columns, rows, heading, onOpen }: { name: string; first: string; columns: readonly TableColumn[]; rows: readonly TableRow[]; heading?: (column: TableColumn, inside: ReactNode) => ReactNode; onOpen: (id: string, event: MouseEvent) => void }) {
  return (
    // It can be wider than the page. Whoever has only keys moves it with the arrows.
    <div className="table" role="region" aria-label={name} tabIndex={0}>
      <table>
        <thead>
          <tr>
            <th scope="col">{first}</th>
            {columns.map((column) => {
              const inside = (
                <span>
                  <Sign name={column.sign} />
                  {column.name}
                </span>
              );
              return (
                <th scope="col" key={column.id} className={heading && "pressed"}>
                  {heading?.(column, inside) ?? inside}
                </th>
              );
            })}
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => (
            <tr key={row.id}>
              <th scope="row">
                <a href={row.href} onClick={(event) => onOpen(row.id, event)}>
                  <Tile look={row.look} />
                  {row.name}
                </a>
                {row.says}
              </th>
              {columns.map((column) => (
                <td key={column.id} className={column.isNumber ? "number" : undefined}>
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
