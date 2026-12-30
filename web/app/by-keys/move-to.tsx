import { useState } from "react";

import type { Found, Places } from "../../client/shapes.ts";
import { Finder } from "../../design/finder.tsx";
import { Tile } from "../../design/tile.tsx";
import { isApart, targetsFor } from "../frame/index.tsx";
import type { Change } from "../keys.ts";
import { lookOf } from "../looks.ts";
import { foundBy, placesIn } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { many, namesIn } from "../words.ts";

/** Asks where some pages go. */
export function MoveTo({ all, onClose, onMove }: { all: ReadonlyMap<string, string>; onClose: () => void; onMove: (to: Change) => void }) {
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
  const move = (to: string, name: string) => {
    onClose();
    onMove({ is: "move", to, name });
  };
  return (
    <Finder name={`Move ${what} to`} hint={`Move ${what} to`} isOpen onOpen={(isOpen) => !isOpen && onClose()} words={words} onWords={setWords}>
      {targets.map(({ key, name }) => (
        <button key={key} type="button" onClick={() => move(key, name)}>
          <Tile look={key ? lookOf(key, places?.places.find((one) => one.key === key)?.page ?? null) : { sign: "home", tone: "grey" }} />
          <bdi>{name}</bdi>
        </button>
      ))}
      {places && !targets.length && <p className="soft">No place has this name.</p>}
    </Finder>
  );
}
