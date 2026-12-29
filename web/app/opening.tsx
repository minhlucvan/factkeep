import { useEffect, useMemo, useState, type ReactNode } from "react";

import { besideIn, withBeside } from "./beside.ts";
import { coming } from "./on-need.ts";
import { useNewPage } from "./new-page.tsx";
import { copyPage } from "./page/index.tsx";
import { folderAddress } from "./questions.ts";
import { OpeningContext, useGoing, useSpace, useTelling, type Opening, type SettingsPart } from "./using.tsx";
import { whyOf } from "./words.ts";

/** Few people come here, so it is no part of the first load. */
const useSettings = coming(() => import("./settings/index.tsx"));

/** Says how the app opens what more than one of its parts needs, so that none of them has to know the others. */
export function Openings({ onTab, children }: { onTab: NonNullable<Opening["tab"]>; children: ReactNode }) {
  const space = useSpace();
  const { go, place } = useGoing();
  const { say, tell } = useTelling();
  const newPage = useNewPage();
  const [part, setPart] = useState<SettingsPart>();
  const [isInviting, setInviting] = useState(false);
  const { part: settings, why } = useSettings(part !== undefined || isInviting);
  useEffect(() => {
    if (why === undefined) return;
    setPart(undefined);
    setInviting(false);
    tell("The settings did not come. Load the page again.");
  }, [why, tell]);
  useEffect(() => {
    const listen = (event: KeyboardEvent) => {
      if (event.key !== "," || !(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey) return;
      event.preventDefault();
      setPart((now) => (now ? undefined : "look"));
    };
    document.addEventListener("keydown", listen);
    return () => document.removeEventListener("keydown", listen);
  }, []);
  // An address of before leads to the plugins in this window.
  const isAsked = place.query.get("show") === "plugins";
  useEffect(() => {
    if (!isAsked) return;
    setPart("plugins");
    go(place.path, "instead");
  }, [isAsked, go, place.path]);
  const opening = useMemo<Opening>(() => {
    const failed = (error: unknown) => tell(whyOf(error));
    return {
      settings: (at = "look") => setPart(at),
      invite: () => {
        setPart(undefined);
        setInviting(true);
      },
      tab: onTab,
      // Only a page has room beside it. The way back closes it, however many pages somebody looked at.
      ...(withBeside(place, undefined) !== undefined && {
        beside: (key: string) => go(withBeside(place, key)!, besideIn(place.query).beside === undefined ? "beside" : "instead"),
      }),
      newPage: (at, how) => newPage?.(at, how),
      copy: (key) =>
        void copyPage(space, key).then(({ key: made, title, isLost }) => {
          go(folderAddress(made));
          say({ says: isLost ? "Nobody can tell what some of its words say now. The copy has them as they were written." : `This is ${title}.` });
        }, failed),
    };
  }, [space, go, place, say, tell, onTab, newPage]);
  return (
    <OpeningContext value={opening}>
      {children}
      {isInviting && settings && <settings.Invite onClose={() => setInviting(false)} />}
      {part && settings && <settings.Settings at={part} onChoose={setPart} onClose={() => setPart(undefined)} />}
    </OpeningContext>
  );
}
