import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import type { ScriptTrustShown } from "../../client/shapes.ts";
import { type Going, GoingContext, SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { kindOf, MadeFile, shownBy, sizeOf } from "./made.tsx";

/// Scenario: web-frame: A page or a file that is no text
test("a file says in words what it is, and how large", () => {
  expect(kindOf("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")).toBe("Excel");
  expect(kindOf("image/png")).toBe("a picture");
  expect(kindOf("application/octet-stream")).toBe("a file");
  expect(["text/csv", "Plants.csv", "notes.log", "application/json", "a.html", "text/html", "x.zip"].map(kindOf)).toEqual(["CSV", "CSV", "text", "text", "a web page", "a web page", "a file"]);
  expect([sizeOf(12), sizeOf(4300), sizeOf(25_400_000)]).toEqual(["12 bytes", "4.3 KB", "25 MB"]);
});

const trust: ScriptTrustShown = { key: "suppliers/logo", version: 1, title: "Logo", made_by: "people/ana", kind: "page", may_reach: [], scripts_off: false, can: { me: true, everybody: false }, mine: false, mine_for_everybody: false, runs: false };
const drawn = (title: string, file: Parameters<typeof MadeFile>[0]["file"]): string =>
  renderToStaticMarkup(
    <SpaceContext value={{ me: { name: "people/ben" }, answers: { read: () => ({ state: "fresh", answer: { at: 1, value: trust } }), watch: () => () => undefined } } as unknown as Space}>
      <GoingContext value={{ place: { before: "" } } as unknown as Going}>
        <TellingContext value={{} as Telling}>
          <MadeFile at={{ name: "suppliers/logo", version: 1 }} file={file} title={title} who="people/ana" />
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );

test("the name of a file stands in the heading of its page, and not once more below it", () => {
  const logo = { name: "Logo.svg", media: "image/svg+xml", size: 164, show: "frame" };
  expect(drawn("Logo.svg", logo)).toContain("<span>A picture, 164 bytes</span>");
  expect(drawn("Our logo", logo)).toContain("<bdi>Logo.svg</bdi>, a picture, 164 bytes");
});

/// Scenario: file-views: A web page that somebody put in
test("a drawing that somebody put in is no page that an agent made", () => {
  expect(drawn("Logo.svg", { name: "Logo.svg", media: "image/svg+xml", size: 164, show: "frame" })).not.toContain("agent");
  // Of a page it is said, as its words can look like those of the app.
  for (const show of ["frame", "none"]) {
    const page = drawn("Offer.html", { name: "Offer.html", media: "text/html", size: 164, show });
    expect(page).toContain("Ana put this page in. Its scripts are off.");
    expect(page).toContain("Run it");
  }
});

/// Scenario: file-views: Nothing to show
test("whatever may be a text is looked into, and a sound is not", () => {
  const by = (name: string, media = "application/octet-stream") => shownBy({ name, media });
  expect([by("a.csv", "text/csv"), by("a.TSV"), by("a.txt", "text/plain"), by("Offer.html", "text/html"), by("a.json", "application/json")]).toEqual(["table", "table", "text", "page", "text"]);
  expect([by("notes"), by("a.zip", "application/zip")]).toEqual(["any", "any"]);
  expect([by("a.mp3", "audio/mpeg"), by("a.heic", "image/heic"), by("a.woff2", "font/woff2")]).toEqual([undefined, undefined, undefined]);
  expect([by("a.pdf"), by("a.xlsx")]).toEqual(["pdf", "office"]);
});
