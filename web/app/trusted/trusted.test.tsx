import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { ScriptTrustShown } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { HtmlFrame } from "./index.tsx";
import { QuestionAsk, scriptPaths } from "./question.tsx";
import { frameSandbox, lineStatus, pastNote, questionLines, reachSaid, readsSaid, stoppedAfter, trustLines, trustQuestion, trustSet } from "./trust.ts";

const BASE: ScriptTrustShown = {
  key: "pages/hello",
  version: 2,
  title: "Hello",
  made_by: "agents/penna",
  kind: "page",
  may_reach: [],
  scripts_off: false,
  can: { me: true, everybody: false },
  mine: false,
  mine_for_everybody: false,
  runs: false,
};

const PAGE_TEXT = "Penna made this page. Its scripts are off.";

function drawn(state: ScriptTrustShown | undefined, opts: { by?: string; past?: boolean; me?: string; onTable?: () => void } = {}): string {
  const at = { name: state?.key ?? "pages/hello", version: state?.version ?? 2 };
  const question = trustQuestion(at.name, at.version, opts.past);
  const answers = {
    read: (asked: string) => asked === question && state ? { state: "fresh", answer: { at: 1, value: state } } : { state: "fresh" },
    watch: () => () => undefined,
    again: () => undefined,
  };
  const space = { me: { name: opts.me ?? "people/ben" }, answers } as unknown as Space;
  const going = { place: { before: "", path: "/", query: new URLSearchParams() }, link: () => ({ href: "", onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={{} as Telling}>
          <HtmlFrame at={at} kind={state?.kind ?? "page"} {...(opts.by && { by: opts.by })} {...(opts.past && { past: true })} {...(opts.onTable && { onTable: opts.onTable })} />
        </TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
}

const ask = (state: ScriptTrustShown, opts: { past?: boolean; me?: string } = {}): string =>
  renderToStaticMarkup(
    <QuestionAsk state={state} kind={state.kind} me={opts.me ?? "people/ben"} at={{ name: state.key, version: state.version }} {...(opts.past && { past: true })} />,
  );

test("the trust question names the version and asks the server as the viewer", () => {
  expect(trustQuestion("pages/hello", 2)).toBe("/v1/trust/script?key=pages%2Fhello&version=2");
  expect(trustQuestion("views/seed-map", 1, true)).toBe("/v1/trust/script?key=views%2Fseed-map&version=1&as_of=true");
  expect(trustSet("pages/hello", 2, "everybody", true)).toEqual({ key: "pages/hello", version: 2, for: "everybody", trusted: true });
});

test("the question names the maker, what it reads, every address and that nobody checked it", () => {
  const lines = questionLines({ ...BASE, made_by: "agents/penna", may_reach: ["https://cdn.example.org"], reads: { beds: { kind: "bed", fields: ["title", "Variety", "Row"] } } }, "people/ben").join(" ");
  expect(lines).toContain("It holds scripts that penna wrote. Factkeep has not checked what they do.");
  expect(lines).toContain("It reads the title, Variety and Row of all Beds, as far as you may read them.");
  expect(lines).toContain("It may call or load https://cdn.example.org. What it reads could be sent there.");
  expect(lines).toContain("It can send what it reads by making this frame go to another address; browsers do not stop that.");
  expect(lines).toContain("It cannot get your login, or any other page.");
  expect(lines).toContain("Never type a password in it.");
  // A page reads nothing of the space, and still says so.
  expect(questionLines({ ...BASE }, "people/ben").join(" ")).toContain("It reads nothing from the space.");
  expect(reachSaid(["anywhere"])).toBe("It may call or load anywhere. It can send what it reads to anyone.");
  expect(reachSaid(["anywhere", "https://cdn.example.org"])).toBe("It may call or load anywhere and https://cdn.example.org. It can send what it reads to anyone.");
  expect(reachSaid(["https://a.example", "https://b.example"])).toBe("It may call or load https://a.example and https://b.example. What it reads could be sent there.");
  expect(reachSaid([])).toBe("It may call or load no other address.");
  expect(readsSaid(undefined)).toBe("It reads nothing from the space.");
});

test("who trusted it is shown, and the viewer's own trust can be taken back", () => {
  expect(trustLines({ ...BASE, everybody: { by: "people/ana", at: "2026-12-30T09:00:00Z" } }, "people/ben")).toEqual(["Ana trusted this for everybody."]);
  expect(trustLines({ ...BASE, everybody: { by: "people/ben", at: "2026-12-30T09:00:00Z" }, mine: true, mine_for_everybody: true }, "people/ben")).toEqual(["You trusted this for everybody."]);
  expect(trustLines({ ...BASE, mine: true }, "people/ben")).toEqual(["You trusted this."]);
  expect(trustLines({ ...BASE, everybody: { by: "people/ana", at: "2026-12-30T09:00:00Z" }, mine: true, mine_for_everybody: true }, "people/ben")).toEqual(["Ana trusted this for everybody.", "You trusted this for everybody."]);
  expect(lineStatus({ ...BASE, runs: false }, false)).toBe("Its scripts are off.");
  expect(lineStatus({ ...BASE, runs: true }, false)).toBe("Its scripts run.");
  expect(lineStatus({ ...BASE, runs: true }, true)).toBe("Its scripts are stopped.");
  expect(lineStatus({ ...BASE, scripts_off: true }, false)).toBe("Scripts are switched off here.");
  // A frame gets scripts only while it runs, and never the app's origin.
  expect([frameSandbox(true, false), frameSandbox(true, true), frameSandbox(false, false)]).toEqual(["allow-scripts", "", ""]);
});

test("a frame that loses its trust stops, and runs again only when trusted again", () => {
  // was running, runs now, stopped before
  expect([stoppedAfter(false, false, false), stoppedAfter(false, true, false), stoppedAfter(true, true, false), stoppedAfter(true, false, false), stoppedAfter(false, true, true)]).toEqual([false, false, false, true, false]);
  expect(pastNote({ ...BASE, runs: false }, true)).toBe("In a view of a past day, scripts run only if you trusted this version yourself.");
  expect(pastNote({ ...BASE, runs: true }, true)).toBeUndefined();
  expect(pastNote({ ...BASE, runs: false }, false)).toBeUndefined();
});

test("the line shows the maker, the state of the scripts, who trusted them and the buttons", () => {
  const untrusted = drawn({ ...BASE });
  expect(untrusted).toContain(PAGE_TEXT);
  expect(untrusted).toContain("Run it");
  expect(untrusted).not.toContain("Take it back");
  expect(untrusted).not.toContain("Stop");
  const running = drawn({ ...BASE, runs: true });
  expect(running).toContain("Penna made this page. Its scripts run.");
  expect(running).toContain("Stop");
  expect(running).not.toContain(">Run it<");
  const everybody = drawn({ ...BASE, everybody: { by: "people/ana", at: "2026-12-30T09:00:00Z" } });
  expect(everybody).toContain("Ana trusted this for everybody.");
  const mine = drawn({ ...BASE, mine: true });
  expect(mine).toContain("You trusted this.");
  expect(mine).toContain("Take it back");
  const off = drawn({ ...BASE, scripts_off: true });
  expect(off).toContain("Scripts are switched off here.");
  expect(off).not.toContain(">Run it<");
  const file = drawn({ ...BASE, made_by: "people/ana" }, { by: "people/ana" });
  expect(file).toContain("Ana put this page in. Its scripts are off.");
});

test("a view in HTML has its line, its past note and the fallback to a table", () => {
  const view: ScriptTrustShown = { ...BASE, key: "views/seed-map", title: "Where our seed grows", made_by: "people/ana", kind: "view", may_reach: ["anywhere"], reads: { beds: { kind: "bed", fields: ["title", "Variety"] } } };
  const html = drawn(view, { past: true, onTable: () => undefined });
  expect(html).toContain("Ana made this view. Its scripts are off.");
  expect(html).toContain("In a view of a past day, scripts run only if you trusted this version yourself.");
  expect(html).toContain("Show as a table");
  expect(drawn({ ...BASE, kind: "view", reads: {} }, { onTable: () => undefined })).not.toContain("Show as a table");
});

test("the question offers each way to run only where it may be given", () => {
  const mine = ask({ ...BASE, made_by: "people/ana" }, { me: "people/ben" });
  expect(mine).toContain("Run it for me");
  expect(mine).not.toContain("Run it for everybody");
  expect(mine).toContain("See the script");
  expect(mine).toContain("No");
  expect(mine).toContain("It holds scripts that Ana wrote. Factkeep has not checked what they do.");
  expect(mine).not.toContain("<input");
  const both = ask({ ...BASE, can: { me: true, everybody: true } });
  expect(both).toContain("Run it for me");
  expect(both).toContain("Run it for everybody");
  const past = ask({ ...BASE, can: { me: true, everybody: true } }, { past: true });
  expect(past).toContain("Run it for me");
  expect(past).not.toContain("Run it for everybody");
  expect(past).toContain("In a view of a past day");
  const nobody = ask({ ...BASE, can: { me: false, everybody: false } });
  expect(nobody).not.toContain("Run it for me");
  expect(nobody).toContain("Only a person who may read this can run its scripts.");
  const off = ask({ ...BASE, scripts_off: true });
  expect(off).toContain("Scripts are switched off here, so nothing will run.");
});

test("the script of a view is its page and the scripts that it loads", () => {
  expect(scriptPaths({ "index.html": { sha256: "a", size: 1 }, "app.js": { sha256: "b", size: 1 }, "style.css": { sha256: "c", size: 1 } }, "index.html")).toEqual(["index.html", "app.js"]);
  expect(scriptPaths(undefined, "index.html")).toEqual(["index.html"]);
  expect(scriptPaths({ "a.mjs": { sha256: "a", size: 1 }, "b.js": { sha256: "b", size: 1 } }, "page.html")).toEqual(["page.html", "a.mjs", "b.js"]);
});
