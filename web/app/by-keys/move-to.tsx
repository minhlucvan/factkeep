import { useState } from "react";

import type { Found, MovedPlace, Places } from "../../client/shapes.ts";
import { Finder } from "../../design/finder.tsx";
import { Tile } from "../../design/tile.tsx";
import { isApart, movedSays, putInto, targetsFor, usePlaceActs } from "../frame/index.tsx";
import { lookOf } from "../looks.ts";
import { foundBy, placesIn, touchedBy } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { many, namesIn, whyOf } from "../words.ts";

/** Asks where some pages go, and puts them there. */
export function MoveTo({ all, onClose, onDone }: { all: ReadonlyMap<string, string>; onClose: () => void; onDone: () => void }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [words, setWords] = useState("");
  const { value: places } = useAnswer<Places>(placesIn(""));
  const { value: found } = useAnswer<Found>(words.trim() ? foundBy(words.trim()) : null);
  const keys = [...all.keys()];
  const nameOf = namesIn(places?.places ?? []);
  const first = (places?.places ?? []).filter(({ key }) => key === "handbook" || !isApart(key)).map(({ key }) => ({ key, name: nameOf(key) }));
  const fits = first.filter(({ name }) => name.toLowerCase().includes(words.trim().toLowerCase()));
  const others = (words.trim() ? (found?.found ?? []) : []).filter(({ key }) => !fits.some((one) => one.key === key)).map(({ key, title }) => ({ key, name: title }));
  const targets = targetsFor(keys[0]!, [...fits, ...others]).filter(({ key }) => !all.has(key) && !keys.some((one) => key.startsWith(`${one}/`)) && (key || !words.trim()));
  const what = keys.length === 1 ? `“${all.get(keys[0]!)}”` : many(keys.length, "page");
  // Whoever reads the page that moves goes along with it.
  const one = usePlaceActs({ key: keys[0]!, name: all.get(keys[0]!)! });
  const move = async (to: string) => {
    onClose();
    if (keys.length === 1) return void one.move(to).then(onDone);
    const done: { from: string; to: string }[] = [];
    const got: MovedPlace[] = [];
    const put = (from: string, goal: string) => space.act<MovedPlace>("/v1/do/place.move", { key: from, to: goal }, [...touchedBy(from), ...touchedBy(goal)]);
    try {
      // One after the other, because each can change what may lie there.
      for (const from of keys) {
        const { goal, got: moved } = await putInto(from, to, (goal) => put(from, goal));
        done.push({ from, to: goal });
        got.push(moved);
      }
      onDone();
    } catch (error) {
      tell(whyOf(error));
    }
    if (!done.length) return;
    const undo = () =>
      void (async () => {
        try {
          for (const one of [...done].reverse()) await put(one.to, one.from);
        } catch (error) {
          tell(whyOf(error));
        }
      })();
    say({ says: movedSays(many(done.length, "page"), togetherOf(got)), undo });
  };
  return (
    <Finder name={`Move ${what} to`} hint={`Move ${what} to`} isOpen onOpen={(isOpen) => !isOpen && onClose()} words={words} onWords={setWords}>
      {targets.map(({ key, name }) => (
        <button key={key} type="button" onClick={() => void move(key)}>
          <Tile look={key ? lookOf(key, places?.places.find((one) => one.key === key)?.page ?? null) : { sign: "home", tone: "grey" }} />
          <bdi>{name}</bdi>
        </button>
      ))}
      {places && !targets.length && <p className="soft">No place has this name.</p>}
    </Finder>
  );
}

const togetherOf = (all: readonly MovedPlace[]): MovedPlace => {
  const together = <Name extends "needs_yes" | "tasks" | "mandates_new" | "mandates_gone" | "stayed">(name: Name) => all.flatMap((one) => (one[name] ?? []) as readonly unknown[]);
  return { ...all[0]!, needs_yes: together("needs_yes"), tasks: together("tasks"), mandates_new: together("mandates_new"), mandates_gone: together("mandates_gone"), stayed: together("stayed") } as MovedPlace;
};
