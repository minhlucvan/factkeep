import type { Page } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";

/** The line below the title: which file of a folder outside this page is. The design also says "in step" there, and it
    comes when the server knows whether the program of that folder still runs. */
export function LivesIn({ page: { from_file: file } }: { page: Pick<Page, "from_file"> }) {
  if (!file) return null;
  return (
    <div id="strip">
      <p className="soft path">
        <Sign name="folder" />
        <span>
          <span className="unseen">Its file: </span>
          <bdi>{`${file.folder.split("/").at(-1)}/${file.path}`}</bdi>
        </span>
      </p>
    </div>
  );
}
