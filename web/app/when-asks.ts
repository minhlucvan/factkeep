import type { PluginTrigger } from "../client/shapes.ts";
import { wayName } from "./words.ts";

/** When a plugin asks by itself. */
export function whenAsks({ on, at, scope }: PluginTrigger): string {
  if (on === "time") return `Every day at ${at} UTC`;
  return on === "changed" ? `When something changes in ${wayName(scope ?? "")}` : `When a person says yes to something in ${wayName(scope ?? "")}`;
}
