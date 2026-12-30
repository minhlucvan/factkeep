import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { Invites } from "./invite.tsx";

const inSpace = (what: ReactNode): string => {
  const read = () => ({});
  const space = { me: { name: "people/ana", role: "approve" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined }, watch: () => () => undefined } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>{what}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};

test("what nobody can press is not offered to whoever invites", () => {
  const html = inSpace(<Invites all={[]} isManager={false} onClose={() => undefined} onAsk={() => undefined} onCopy={() => undefined} />);
  expect(html).toContain("An agent you already have");
  expect(html).not.toMatch(/admin has to be in the team|Only who may manage/);
});
