import type { PluginAsked, PluginLine, PluginTrigger } from "../../client/shapes.ts";
import { placeName, wayName } from "../words.ts";

/** What a person pastes into a terminal to bring a computer in. It names the space, because a computer logs in to one. */
export const loginLine = (origin: string, space: string): string => `factkeep login ${origin}/s/${space}`;

/** What a person pastes into an agent program that they use already. */
export const agentLine = (origin: string, space: string): string => `Work with our Factkeep: run \`${loginLine(origin, space)}\`, tell me the code that it shows, and wait until I let you in. Then run \`factkeep init --skills\` and read the skills.`;

/** A plugin in the words of its card. */
export type PluginCard = {
  name: string;
  says: string;
  /** The places whose pages it gets. */
  reads: string[];
  /** Whether a person said yes to a version, so that it answers. */
  isOn: boolean;
  /** The version that waits for a yes. */
  waits: number | undefined;
};

export function pluginCard({ key, versions, problem }: PluginLine): PluginCard {
  const on = versions.find(({ state }) => state === "approved" || state === "let_on");
  const waiting = versions.find(({ state }) => state === "waiting");
  const shown = on ?? waiting ?? versions[0];
  const tools = Object.values(shown?.bundle?.tools ?? {});
  return {
    name: placeName(key),
    says: problem ?? shown?.problem ?? tools[0]?.about ?? "It has no tool yet.",
    reads: [...new Set(tools.flatMap(({ reads = [] }) => reads))],
    isOn: on !== undefined,
    waits: waiting?.version,
  };
}

/** When it asks by itself. */
export function whenAsks({ on, at, scope }: PluginTrigger): string {
  if (on === "time") return `Every day at ${at} UTC`;
  return on === "changed" ? `When something changes in ${wayName(scope ?? "")}` : `When a person says yes to something in ${wayName(scope ?? "")}`;
}

/** How a question to it ended. */
export function howEnded({ stage, refused }: Pick<PluginAsked, "stage" | "refused">): string {
  if (refused) return "The answer was refused";
  if (stage === "done") return "Answered";
  if (stage === "dropped") return "Failed";
  return stage === "claimed" ? "In work" : "Open";
}
