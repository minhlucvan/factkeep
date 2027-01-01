import { useState, type ReactElement, type ReactNode } from "react";

import type { Agents, Face } from "../../client/shapes.ts";
import { CoverPicture } from "../../design/covers.tsx";
import type { Property } from "../../design/properties.tsx";
import { isPageSign, Sign } from "../../design/signs.tsx";
import type { Look } from "../../design/tile.tsx";
import { lookOfAgent, programOf, type Program } from "../looks.ts";
import { coverOf, imageOf } from "../cover.ts";
import { useCover } from "../cover-menu.tsx";
import { IconMenu } from "../icon-menu.tsx";
import { AGENTS } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { WITH, withOf } from "./one-click.ts";

type Line = Agents["agents"][number];
/** What `Page` takes of it. */
type Parts = { look: Look; tile?: ReactElement; cover?: ReactNode; adds?: ReactNode };

/** What is sent if somebody chooses. A colour goes with a sign, and the mark of a program is none that a page can have. */
export const sent = (now: Face): Face => (now.icon !== undefined && !isPageSign(now.icon) ? { ...now, icon: "agent" } : now);

/** The icon and the cover of an agent, chosen as on each page. */
export function useFace(line: Line): Parts {
  const space = useSpace();
  const { tell } = useTelling();
  /** What this person chose, until the list says it too. */
  const [chosen, setChosen] = useState<{ was: Face | undefined; now: Face }>();
  const now = chosen && chosen.was === line.look ? chosen.now : (line.look ?? {});
  const onLook = async (wanted: Face): Promise<boolean> => {
    const next = sent(wanted);
    try {
      setChosen({ was: line.look, now: next });
      await space.act("/v1/do/page.look", { key: line.agent, was: now, now: next }, [AGENTS]);
      return true;
    } catch (error) {
      setChosen(undefined);
      space.answers.again(AGENTS);
      tell(whyOf(error));
      return false;
    }
  };
  return useFaceOf(now, lookOfAgent({ ...line, look: now }), programOf(line), space.me.role === "read" ? undefined : onLook);
}

/** The large icon, the cover, and what changes them. Without `onLook` nobody may. */
export function useFaceOf(now: Face, look: Look, program: Program | undefined, onLook: ((now: Face) => Promise<boolean>) | undefined): Parts {
  const { me } = useSpace();
  const { cover: change, add } = useCover(onLook && { look: now, onLook });
  const shown = coverOf(now);
  return {
    look,
    ...(onLook && { tile: <IconMenu look={now} shown={look} rule={program} onLook={onLook} />, adds: add }),
    ...((shown || now.picture) && {
      cover: (
        <>
          {now.picture ? <img className="own" src={`/s/${me.workspace}${imageOf(now.picture)}`} alt="" /> : shown && <CoverPicture name={shown} />}
          {change}
        </>
      ),
    }),
  };
}

/** What stands below the name of each agent, in the same words: its With and its Model. `model` is its model in words;
 * `null` leaves the model row out, such as on the Settings tab, where the section has the way to change it. `builtin`
 * comes from GET /v1/agent/setup, which knows admin before its yes. No Profile stands here. */
export function propertiesOf(line: Pick<Line, "seat" | "program">, model?: string | null, builtin?: boolean): Property[] {
  const program = WITH[withOf(line, builtin)];
  return [
    { id: "with", name: "With", sign: "chip" as const, value: <span className="with"><Sign name={program.sign} /> <bdi>{program.name}</bdi></span> },
    ...(model !== null && model !== undefined
      ? [{ id: "model", name: "Model", sign: "bolt" as const, value: <span className="with"><bdi>{model}</bdi></span> }]
      : []),
  ];
}
