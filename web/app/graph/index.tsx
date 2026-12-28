import { useEffect, useId, useMemo, useRef, useState, type ReactNode } from "react";

import type { Graph, Places } from "../../client/shapes.ts";
import { DrawingButton } from "../../design/drawing.tsx";
import { SideButton, useIsBehind, Waiting } from "../frame/index.tsx";
import { graphOf, placesIn } from "../questions.ts";
import { useAnswer, useGoing, useMedia, useSpace } from "../using.tsx";
import { many, placeName } from "../words.ts";
import { addressTo, whereIn } from "./address.ts";
import { Bar } from "./bar.tsx";
import type { Board } from "./board.ts";
import { beginning, choose, FIRST, withThing, type Filters, type Mode, type ViewName } from "./choosing.ts";
import { settle } from "./layout.ts";
import { Map } from "./map.tsx";
import { Panel } from "./panel.tsx";
import { ShowBox } from "./show-box.tsx";
import { maySayYes } from "./taking.ts";
import { build, needsLook, type GraphPlace, type Thing } from "./things.ts";
import { trace } from "./trace.ts";
import { belowName, sumWords } from "./words.ts";
import "./graph.css";

type Laid = { things: Thing[]; places: GraphPlace[] };

/** All of a space as a drawing: what rests on what, what links to what, and what needs a look. */
export function GraphPage({ query }: { query: URLSearchParams }) {
  useEffect(() => {
    document.title = "Graph · Factkeep";
  }, []);
  const place = query.get("in");
  const { value, why } = useAnswer<Graph>(graphOf(place));
  const { value: known } = useAnswer<Places>(placesIn(""));
  const names = useMemo(() => known?.places.map(({ key, page, written }) => ({ key, name: page?.title ?? placeName(key, written) })) ?? [], [known]);
  // Without any thing it says only how many there are. A place can come without what it is tied to elsewhere.
  const isTooMuch = value !== undefined && !value.complete && !value.things.length;
  const laid = useLaid(isTooMuch ? undefined : value, names);
  if (value && isTooMuch) return <TooMuch place={place} graph={value} names={names} />;
  if (!laid || !value) return <Empty>{<Waiting why={why} />}</Empty>;
  return <Drawn key={place ?? ""} laid={laid} isWhole={value.complete} query={query} />;
}

/** The answer with a place for each thing. A large one takes some moments, and until then the last one stays. */
function useLaid(value: Graph | undefined, names: readonly { key: string; name: string }[]): Laid | undefined {
  const [laid, setLaid] = useState<Laid>();
  const last = useRef<Laid>(undefined);
  useEffect(() => {
    if (!value) return;
    const next = build(value, names, last.current?.things);
    const steps = settle(next.things);
    let timer = 0;
    const go = () => {
      const until = performance.now() + 40;
      while (performance.now() < until) {
        if (!steps.next().done) continue;
        last.current = next;
        return setLaid(next);
      }
      timer = window.setTimeout(go);
    };
    go();
    return () => clearTimeout(timer);
  }, [value, names]);
  return laid;
}

function Empty({ children }: { children: ReactNode }) {
  const isBehind = useIsBehind();
  return (
    <>
      <header className="graph-bar" inert={isBehind}>
        <SideButton />
        <h1>Graph</h1>
      </header>
      <div className="graph-stage" inert={isBehind}>
        <div className="graph-says">{children}</div>
      </div>
    </>
  );
}

/** A part of a graph looks like the whole, so none is drawn. */
export function TooMuch({ place, graph: { total }, names }: { place: string | null; graph: Graph; names: readonly { key: string; name: string }[] }) {
  const { link } = useGoing();
  const title = useId();
  return (
    <Empty>
      <h2 id={title}>{`${many(total, "thing")} are too many for one drawing`}</h2>
      <p>{place ? `“${names.find(({ key }) => key === place)?.name ?? placeName(place)}” has more than people can still read. Choose another place.` : "Choose one place, and see what is in it."}</p>
      <ul aria-labelledby={title}>
        {names
          .filter(({ key }) => key !== place)
          .map(({ key, name }) => {
            const { href, onOpen } = link(addressTo({ mode: "map", view: "all", of: null, place: key }));
            return (
              <li key={key}>
                <a href={href} onClick={onOpen}>
                  <bdi>{name}</bdi>
                </a>
              </li>
            );
          })}
      </ul>
    </Empty>
  );
}

function Drawn({ laid: { things, places }, isWhole, query }: { laid: Laid; isWhole: boolean; query: URLSearchParams }) {
  const { go } = useGoing();
  const { me } = useSpace();
  const isBehind = useIsBehind();
  const isCalm = useMedia("(prefers-reduced-motion: reduce)");
  const decides = maySayYes(me.role);
  const board = useRef<Board>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const panel = useRef<HTMLElement>(null);
  const [filters, setFilters] = useState<Filters>(FIRST);
  const [opened, setOpened] = useState<ReadonlySet<string>>(new Set());
  const [isWide, setWide] = useState<boolean>();
  const [isBoxOpen, setBoxOpen] = useState(true);

  // Where one is stands in the address, so the way back from a page leads to the same thing.
  const where = whereIn(query);
  const { mode, view, of } = where;
  const named = things.find(({ key }) => key === of);
  const chosen = named ?? (mode === "trace" ? beginning(things) : undefined);
  const turn = (to: { mode?: Mode; view?: ViewName; chosen?: Thing | undefined }) => {
    const { chosen: next, ...more } = { chosen, ...to };
    go(addressTo({ ...where, ...more, of: next?.key ?? null }), "instead");
  };

  const seen = withThing(filters, chosen);
  const chosenNow = useMemo(() => choose(things, seen, view, chosen), [things, filters, view, chosen]);
  const traced = useMemo(() => (mode === "trace" && chosen ? trace(chosen, chosenNow.shown, seen.lines, opened) : undefined), [mode, chosen, chosenNow, opened]);

  /** What the picture does after the next drawing. */
  const aim = useRef<"center" | "near">("near");
  const choice = (one: Thing | undefined, how: "center" | "near") => {
    aim.current = how;
    if (one) setFilters((now) => withThing(now, one));
    turn({ chosen: one, view: one && !choose(things, withThing(filters, one), view).shown.has(one) ? "all" : view });
  };
  /** Whoever chose from a list goes on beside the drawing, where its name and all about it stand. */
  const fromList = (one: Thing) => {
    choice(one, "center");
    setTimeout(() => panel.current?.focus());
  };
  const toMode = (next: Mode, one = chosen) => {
    if (isWide && next !== mode) setBoxOpen(next === "map");
    turn({ mode: next, view: next === "trace" ? "all" : view, chosen: one ?? (next === "trace" ? beginning(things) : undefined) });
  };
  const close = () => {
    turn({ mode: "map", chosen: undefined });
    canvas.current?.focus();
  };
  const back = useRef(() => {});
  back.current = () => {
    if (isBehind) return;
    if (mode === "trace") toMode("map");
    else if (chosen) close();
  };
  useEffect(() => {
    // Also when nothing has the focus, as after opening an address. What something in front or the search took is over.
    const listen = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented || event.isComposing || (event.target instanceof HTMLElement && event.target.closest("[role=dialog], [role=menu]"))) return;
      back.current();
    };
    document.addEventListener("keydown", listen);
    return () => document.removeEventListener("keydown", listen);
  }, []);
  const filter = (next: Filters) => {
    setFilters(next);
    // Whoever hides what is chosen does not want it any more.
    if (chosen && withThing(next, chosen) !== next) turn({ chosen: undefined });
  };

  const hasBox = isWide !== undefined && isBoxOpen;
  const scene = { ...chosenNow, things, places, mode, view, by: filters.by, chosen, trace: traced, below: (one: Thing) => belowName(one, decides), hasBox, hasPanel: !!chosen, isCalm };
  const says = traced ? `${sideOf(traced, -1)} below it, ${sideOf(traced, 1)} that follow` : sumWords(chosenNow.shown.size, chosenNow.lines.length, isWhole);
  const refits = [isWide, mode, view, isBoxOpen, mode === "trace" ? [chosen?.id, [...opened], Object.values(seen.lines)] : ""].join(" ");
  return (
    <>
      <header className="graph-bar" inert={isBehind}>
        <SideButton />
        <h1>Graph</h1>
        <Bar
          things={things}
          filters={seen}
          mode={mode}
          view={view}
          onMode={toMode}
          onView={(next) => turn({ mode: "map", view: next, chosen: next === "waits" ? (things.find(({ standing }) => standing === "waits") ?? things.find(needsLook)) : undefined })}
          onChoose={fromList}
        />
      </header>
      <div className={["graph-stage", hasBox && "has-box", chosen && "has-panel"].filter(Boolean).join(" ")} inert={isBehind}>
        <Map
          board={board}
          canvas={canvas}
          scene={scene}
          refits={refits}
          aim={aim}
          onSize={(now) => {
            // On a small screen it would cover the drawing, and a trace needs the width.
            if (isWide === undefined) setBoxOpen(now && mode === "map");
            setWide(now);
          }}
          onChoose={(one) => (mode === "trace" ? one && choice(one, "center") : choice(one, "near"))}
          onTrace={(one) => toMode("trace", one)}
          onMore={(id) => setOpened((now) => new Set(now).add(id))}
        />
        {isWide !== undefined && <ShowBox things={things} places={places} filters={seen} decides={decides} isOpen={isBoxOpen} onOpen={setBoxOpen} onChange={filter} />}
        {chosen && <Panel key={chosen.id} part={panel} one={chosen} isTrace={mode === "trace"} onChoose={fromList} onTrace={() => toMode(mode === "trace" ? "map" : "trace")} onClose={close} />}
        <p className="graph-box graph-sum" role="status">
          {says}
        </p>
        <div className="graph-box graph-zoom">
          <DrawingButton sign="closer" name="Closer" onClick={() => board.current?.zoom(1.35)} />
          <DrawingButton sign="further" name="Further away" onClick={() => board.current?.zoom(0.74)} />
          <DrawingButton sign="all" name="Show all" onClick={() => board.current?.fit()} />
        </div>
      </div>
    </>
  );
}

const sideOf = ({ cards, more }: NonNullable<ReturnType<typeof trace>>, way: 1 | -1): number => [...cards.values()].filter(({ column }) => column * way > 0).length + more.filter(({ column }) => column * way > 0).reduce((sum, { count }) => sum + count, 0);
