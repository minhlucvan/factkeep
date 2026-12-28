import type { Reviewed, Role } from "../../client/shapes.ts";
import type { Thing } from "../drawing/index.ts";

export const maySayYes = (role: Role): boolean => role === "approve" || role === "manage";

type Seen = Pick<Reviewed, "version" | "latest" | "unchecked" | "gone" | "moved" | "standing" | "shown"> & { unreadable?: string };

/** Whether a yes may stand beside this value. It is one to exactly what stands there, so the graph and the review have to
 * speak of the same version. Else the server would refuse it. */
export const mayTake = ({ kind, standing, version }: Thing, review: Seen | undefined, role: Role): boolean =>
  kind === "value" &&
  standing === "waits" &&
  maySayYes(role) &&
  review !== undefined &&
  review.version === version &&
  review.latest === version &&
  !review.unchecked &&
  !review.gone &&
  !review.unreadable &&
  !review.moved.length;
