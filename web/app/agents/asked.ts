import type { PluginAsked, PluginAsks, PluginLine, PluginTrigger } from "../../client/shapes.ts";

/** One thing that a plugin asks an agent. */
export type Asked = {
  /** Its key, such as `plugins/care/round`. */
  tool: string;
  about: string;
  /** What to ask now: the question that the plugin asks by itself, or else the last one. */
  question: string | undefined;
  /** The one that is on its way. */
  open: PluginAsked | undefined;
  /** The last one that was answered. */
  done: PluginAsked | undefined;
  /** The newest one, if it failed. */
  failed: PluginAsked | undefined;
  starts: { name: string; how: PluginTrigger; stopped: PluginAsks["stopped"] }[];
};

const isOpen = ({ stage }: PluginAsked): boolean => stage !== "done" && stage !== "dropped";
/** The server writes the tool before the question. */
const questionIn = ({ title }: PluginAsked, tool: string): string => (title.startsWith(`${tool}: `) ? title.slice(tool.length + 2) : title);

/** All that approved plugins ask this agent. A version that nobody approved asks nothing. */
export function askedOf(plugins: readonly PluginLine[], agent: string): Asked[] {
  return plugins.flatMap(({ key, versions, last, triggers }) => {
    const bundle = versions.find(({ state }) => state === "approved" || state === "let_on")?.bundle;
    if (!bundle) return [];
    return Object.entries(bundle.tools)
      .filter(([, tool]) => tool.agent === agent)
      .map(([name, { about }]) => {
        const own = last.filter((one) => (one.tool ? one.tool === name : one.title.startsWith(`${name}: `))).toSorted((one, two) => Date.parse(two.asked_at) - Date.parse(one.asked_at));
        const starts = Object.entries(bundle.triggers)
          .filter(([, how]) => how.ask === name)
          .map(([trigger, how]) => ({ name: trigger, how, stopped: triggers?.[trigger]?.stopped ?? null }));
        const [newest] = own;
        return {
          tool: `${key}/${name}`,
          about,
          question: starts.find(({ how }) => how.question)?.how.question ?? (newest && questionIn(newest, name)),
          open: own.find(isOpen),
          done: own.find(({ stage, refused }) => stage === "done" && !refused),
          failed: newest && (newest.stage === "dropped" || newest.refused) ? newest : undefined,
          starts,
        };
      });
  });
}
