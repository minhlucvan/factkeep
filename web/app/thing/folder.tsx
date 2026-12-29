import { folderAddress } from "../questions.ts";
import { To } from "../link.tsx";
import { nameOf, wayName } from "../words.ts";
import { heldSays, officeSays, partName, type FolderRule } from "./rules.ts";

/** Which parts of a folder on a computer come in, where they go, and what stays out. */
export function FolderWords({ rule }: { rule: FolderRule }) {
  const { parts, out = [], held, kept_by } = rule;
  const office = officeSays(rule);
  return (
    <>
      <p>What is in these parts of the folder on the computer comes in and stays in step, in both directions. Everything else stays out.</p>
      {office && <p>{office}</p>}
      <div className="table" role="region" aria-label="What comes in" tabIndex={0}>
        <table>
          <thead>
            <tr>
              <th scope="col">In the folder</th>
              <th scope="col">Goes to</th>
              <th scope="col">Files</th>
            </tr>
          </thead>
          <tbody>
            {parts.map(({ path, to, files }) => (
              <tr key={path}>
                <th scope="row">
                  <bdi>{partName(path)}</bdi>
                </th>
                <td>
                  <To to={folderAddress(to)}>
                    <bdi>{wayName(to)}</bdi>
                  </To>
                </td>
                <td>{files.toLocaleString("en-GB")}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {out.length > 0 && (
        <>
          <h2>What stays out</h2>
          <ul>
            {out.map(({ path, why }) => (
              <li key={path}>
                <bdi>{partName(path)}</bdi>: <bdi>{why}</bdi>
              </li>
            ))}
          </ul>
        </>
      )}
      <h2>What the program holds back</h2>
      {held === undefined ? (
        <p>This rule does not say how many files it holds back. On the computer of the folder, <code>factkeep folder look FOLDER</code> lists them.</p>
      ) : held.length ? (
        <>
          <ul>
            {held.map((one) => (
              <li key={one.why}>{heldSays(one)}</li>
            ))}
          </ul>
          <p className="soft small">
            Their names stay on that computer. <code>factkeep folder look FOLDER</code> lists them there.
          </p>
        </>
      ) : (
        <p>Nothing in these parts.</p>
      )}
      <p className="soft small">
        Kept in step by <bdi>{nameOf(kept_by)}</bdi>.
      </p>
    </>
  );
}
