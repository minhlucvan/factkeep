import { useState, type ReactElement, type ReactNode } from "react";

import type { Agents, Face, ProfileView } from "../../client/shapes.ts";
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

/** What stands below the name of each agent, in the same words. `profile` is its profile; `null` leaves the profile row out,
 * such as on the Settings tab, where the row has the way to change it. */
export function propertiesOf(line: Pick<Line, "seat" | "program" | "profile" | "profile_name">, profile?: Pick<ProfileView, "name" | "route"> | null): Property[] {
  const program = programOf(line);
  const profileName = profile === null ? undefined : (profile?.name ?? line.profile_name);
  const routeName = profile === null ? undefined : profile?.route?.name;
  return [
    ...(program ? [{ id: "with", name: "With", sign: "chip" as const, value: <span className="with"><Sign name={program.sign} /> <bdi>{program.name}</bdi></span> }] : []),
    ...(profileName
      ? [{ id: "profile", name: "Profile", sign: "shield" as const, value: <span className="with"><bdi>{profileName}</bdi>{routeName && <span className="soft"> · {routeName}</span>}</span> }]
      : []),
  ];
}
