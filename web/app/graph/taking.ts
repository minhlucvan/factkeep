import type { Reviewed, Role } from "../../client/shapes.ts";
import type { Thing } from "../drawing/index.ts";

export const maySayYes = (role: Role): boolean => role === "approve" || role === "manage";

type Seen = Pick<Reviewed, "version" | "latest" | "unchecked" | "gone" | "moved" | "standing" | "shown"> & { unreadable?: string };

/** Whether a no may stand beside this value. It is about exactly what stands there, so the graph and the review have to
 * speak of the same version. */
export const mayRefuse = ({ kind, standing, version }: Thing, review: Seen | undefined, role: Role): boolean =>
  kind === "value" && standing === "waits" && maySayYes(role) && review !== undefined && review.version === version && review.latest === version && !review.gone && !review.unreadable;

/** Whether a yes may stand beside this value. It needs more than a no: all that it rests on, as it is now. Else
 * the server would refuse it. */
export const mayTake = (one: Thing, review: Seen | undefined, role: Role): boolean =>
  mayRefuse(one, review, role) && !review!.unchecked && !review!.moved.length;
