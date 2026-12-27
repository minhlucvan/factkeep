import type { MouseEvent, ReactNode } from "react";

import { Sign, type SignName } from "./signs.tsx";
import { Tile, type Look } from "./tile.tsx";

export type TableColumn = { id: string; name: string; sign: SignName; isNumber?: boolean };
export type TableRow = { id: string; look: Look; name: string; href: string; cells: Record<string, ReactNode> };

/** Pages with their properties. `name` says what they are, for a screen reader. */
export function Table({ name, first, columns, rows, onOpen }: { name: string; first: string; columns: readonly TableColumn[]; rows: readonly TableRow[]; onOpen: (id: string, event: MouseEvent) => void }) {
  return (
    // It can be wider than the page. Whoever has only keys moves it with the arrows.
    <div className="table" role="region" aria-label={name} tabIndex={0}>
      <table>
        <thead>
          <tr>
            <th scope="col">{first}</th>
            {columns.map((column) => (
              <th scope="col" key={column.id}>
                <span>
                  <Sign name={column.sign} />
                  {column.name}
                </span>
              </th>
            ))}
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
