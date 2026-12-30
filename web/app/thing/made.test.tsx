import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { kindOf, MadeFile, sizeOf } from "./made.tsx";

// Scenario: web-frame: A page or a file that is no text
test("a file says in words what it is, and how large", () => {
  expect(kindOf("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")).toBe("Excel");
  expect(kindOf("image/png")).toBe("a picture");
  expect(kindOf("application/octet-stream")).toBe("a file");
  expect([sizeOf(12), sizeOf(4300), sizeOf(25_400_000)]).toEqual(["12 bytes", "4.3 KB", "25 MB"]);
});

const drawn = (title: string, file: Parameters<typeof MadeFile>[0]["file"]): string =>
  renderToStaticMarkup(
    <SpaceContext value={{} as Space}>
      <GoingContext value={{ place: { before: "" } } as unknown as Going}>
        <TellingContext value={{} as Telling}>
          <MadeFile at={{ name: "suppliers/logo", version: 1 }} file={file} title={title} />
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );

test("the name of a file stands in the heading of its page, and not once more below it", () => {
  const logo = { name: "Logo.svg", media: "image/svg+xml", size: 164, show: "frame" };
  expect(drawn("Logo.svg", logo)).toContain("<span>A picture, 164 bytes</span>");
  expect(drawn("Our logo", logo)).toContain("<bdi>Logo.svg</bdi>, a picture, 164 bytes");
});

test("a drawing that somebody put in is no page that an agent made", () => {
  expect(drawn("Logo.svg", { name: "Logo.svg", media: "image/svg+xml", size: 164, show: "frame" })).not.toContain("agent");
  // Of a page it is said, as its words can look like those of the app.
  expect(drawn("Offer.html", { name: "Offer.html", media: "text/html", size: 164, show: "frame" })).toContain("It is shown without scripts, forms or network.");
});
