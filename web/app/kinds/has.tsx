import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from "react";

import type { Kind, KindProperty, KindShown } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { isSign, Sign } from "../../design/signs.tsx";
import { Small } from "../../design/small.tsx";
import { Tile, type Look } from "../../design/tile.tsx";
import { isChoice, KIND } from "../folder/index.tsx";
import { lookOf } from "../looks.ts";
import { folderAddress } from "../questions.ts";
import { useGoing, useTelling } from "../using.tsx";
import { many } from "../words.ts";
import type { KindActs } from "./acts.ts";
import { allowed, comesFrom, kindName, limitsIn, limitWords } from "./words.ts";

type Own = { kind: KindShown; all: readonly KindShown[]; acts: KindActs; writes: boolean };

/** What one chooses from first. The others come from the pages, and stay as they are. */
const TYPES: readonly Kind[] = ["words", "number", "choice", "date", "who", "page", "check"];
const typeItems = (now?: Kind) => TYPES.map((id) => ({ id, name: KIND[id].name, sign: KIND[id].sign, isChosen: id === now }));

/** What each page of a kind has, and what may stand there. */
export function Has({ kind, all, acts, writes }: Own) {
  const { say } = useTelling();
  /** The one that was added a moment ago. It takes the keyboard, because its name is the next thing. */
  const [fresh, setFresh] = useState<string>();
  const add = async (type: string) => {
    let name = "New";
    for (let at = 2; kind.has.some((one) => one.name === name); at++) name = `New ${at}`;
    if (await acts.has({ add: { name, type } })) setFresh(name);
  };
  const off = async ({ id, name }: KindProperty) => {
    const done = await acts.has({ remove: { property: id } });
    if (done) say({ says: `${name} is off this kind. The pages keep what they have.`, undo: () => void acts.has({ bring_back: { property: id } }, done.saw) });
  };
  return (
    <>
      {!kind.has.length && <p className="soft">Only a title and a text.</p>}
      <ul className="kind-lines" aria-label="What it has">
        {kind.has.map((one) => (
          <li key={one.id} className="kr">
            <Sign name={KIND[one.type].sign} />
            {one.locked || !writes ? <b>{one.name}</b> : <NameBox name={one.name} isFresh={one.name === fresh} onName={(name) => (setFresh(undefined), void acts.has({ rename: { property: one.id, name } }))} />}
            <May one={one} kind={kind} all={all} acts={acts} writes={writes && !one.locked} onOff={() => void off(one)} />
            {one.locked ? <Locked name="It always has this" /> : writes && <SignButton sign="close" name={`Take off ${one.name}`} onClick={() => void off(one)} />}
          </li>
        ))}
      </ul>
      {writes && <Menu trigger={<Button kind="quiet"><Sign name="plus" />Add</Button>} groups={[{ name: "What is it?", items: typeItems().map((one) => ({ ...one, isLeading: true })) }]} onChoose={(id) => void add(id)} />}
      <Connected kind={kind} all={all} />
    </>
  );
}

export const Locked = ({ name }: { name: string }) => (
  <span className="kind-lock" title={name}>
    <Sign name="lock" />
    <span className="unseen">{name}</span>
  </span>
);

/** The name of a thing. Enter, or going on somewhere else, keeps it, and Escape brings the old one back. */
function NameBox({ name, isFresh, onName }: { name: string; isFresh: boolean; onName: (name: string) => void }) {
  const box = useRef<HTMLInputElement>(null);
  const [words, setWords] = useState(name);
  useEffect(() => setWords(name), [name]);
  useEffect(() => {
    if (isFresh) box.current?.select();
  }, [isFresh]);
  const keep = () => {
    const now = words.trim();
    if (now && now !== name) onName(now);
    else setWords(name);
  };
  const press = (event: KeyboardEvent) => {
    if (event.nativeEvent.isComposing) return;
    if (event.key === "Enter") keep();
    if (event.key === "Escape") setWords(name);
  };
  return <input ref={box} aria-label={`Name of ${name}`} maxLength={100} value={words} onChange={(event) => setWords(event.target.value)} onBlur={keep} onKeyDown={press} />;
}

/** What may stand there, beside the name. Whoever may write changes it right here. */
function May({ one, kind, all, acts, writes, onOff }: Own & { one: KindProperty; onOff: () => void }) {
  const [step, setStep] = useState<"type" | undefined>();
  const [isOpen, setOpen] = useState(false);
  const called = (key: string) => {
    const to = all.find((one) => one.key === key);
    return to && kindName(to.name);
  };
  const says = allowed(one, called);
  const unfit = one.unfit ? <small>{many(one.unfit, "page does not fit", "pages do not fit")}</small> : undefined;
  const from = comesFrom(one);
  if (from) return <span className="kind-may soft">{from}</span>;
  if (!writes) return <span className="kind-may soft">{says} {unfit}</span>;
  const property = one.id;
  const change = async (what: unknown) => {
    if (await acts.has(what)) setStep(undefined);
  };
  return (
    <Small
      name={`What ${one.name} may be`}
      isOpen={isOpen}
      onOpen={(is) => (setOpen(is), setStep(undefined))}
      takes={isChoice(one.type) || one.type === "number"}
      trigger={
        <button type="button" className="kind-may soft" aria-label={`What ${one.name} may be: ${says}`}>
          <span>{says}</span> {unfit}
          <Sign name="forward" />
        </button>
      }
    >
      <div className="kind-may-box">
        {step === "type" ? (
          typeItems(one.type).map(({ id, name, sign, isChosen }) => <Pick key={id} sign={sign} name={name} isChosen={isChosen} onPick={() => void change({ type: { property, type: id } })} />)
        ) : (
          <>
            {isChoice(one.type) && <Choices one={one} onKeep={(words) => void change({ choices: { property, words } })} />}
            {one.type === "number" && <Limits one={one} onKeep={({ min, max }) => void change({ limits: { property, min: min ?? null, max: max ?? null } })} />}
            {one.type === "page" && (
              <>
                <p className="soft">Leads to</p>
                <Pick sign="doc" name="Any page" isChosen={!one.to} onPick={() => void change({ leads_to: { property, kind: null } })} />
                <div className="kind-to">
                  {all.map((to) => (
                    <Pick key={to.key} kind={to} name={kindName(to.name)} isChosen={one.to === to.key} onPick={() => void change({ leads_to: { property, kind: to.key } })} />
                  ))}
                </div>
              </>
            )}
            <Pick sign="check" name="Needed" isChosen={!!one.needed} onPick={() => void change({ needed: { property, is: !one.needed } })} />
            <Pick sign={KIND[one.type].sign} name={`It is: ${KIND[one.type].name}`} onPick={() => setStep("type")} />
            <div className="kind-off">
              <Pick sign="close" name="Take it off" onPick={() => (setOpen(false), onOff())} />
            </div>
          </>
        )}
        {kind.pages > 0 && <p className="soft">Pages that do not fit keep what they have.</p>}
      </div>
    </Small>
  );
}

function Pick({ sign, kind, name, isChosen, onPick }: { sign?: Parameters<typeof Sign>[0]["name"]; kind?: KindShown; name: string; isChosen?: boolean; onPick: () => void }) {
  return (
    <button type="button" {...(isChosen !== undefined && { "aria-pressed": isChosen })} onClick={onPick}>
      {kind ? <Tile look={lookIn(kind)} /> : sign && <Sign name={sign} />}
      <span>{name}</span>
      {isChosen && (
        <span className="on">
          <Sign name="check" />
        </span>
      )}
    </button>
  );
}

function Choices({ one, onKeep }: { one: KindProperty; onKeep: (words: string[]) => void }) {
  const now = (one.choices ?? []).filter(({ removed }) => !removed).map(({ word }) => word);
  return <Line name="The words to choose" hint="for sale, tested, sold out" was={now.join(", ")} onKeep={(words) => (onKeep([...new Set(words.split(/[,\n]/).map((word) => word.trim()).filter(Boolean))]), true)} />;
}

function Limits({ one, onKeep }: { one: KindProperty; onKeep: (limits: { min?: number; max?: number }) => void }) {
  const keep = (words: string) => {
    const limits = limitsIn(words);
    if (limits) onKeep(limits);
    return limits !== undefined;
  };
  return <Line name="From which number to which" hint="0 to 100" was={limitWords(one.min, one.max)} onKeep={keep} wrong="Write it like this: 0 to 100, from 5, or up to 9." />;
}

/** One line to write in, and Enter keeps it. */
function Line({ name, hint, was, wrong, onKeep }: { name: string; hint: string; was: string; wrong?: string; onKeep: (words: string) => boolean }) {
  const [words, setWords] = useState(was);
  const [isWrong, setWrong] = useState(false);
  const keep = (event: FormEvent) => {
    event.preventDefault();
    setWrong(!onKeep(words));
  };
  return (
    <form onSubmit={keep}>
      <input aria-label={name} placeholder={hint} value={words} onChange={(event) => (setWords(event.target.value), setWrong(false))} />
      <Button isSubmit>Keep</Button>
      {isWrong && <p role="alert">{wrong}</p>}
    </form>
  );
}

/** The sign of a kind. Those with Factkeep have some that no page can choose. */
export function lookIn({ key, icon, color }: KindShown): Look {
  const look = lookOf(key, { ...(icon && { icon }), ...(color && { color }) });
  return isSign(icon) ? { sign: icon, tone: look.tone } : look;
}

/** The kinds that this one leads to, and those that lead to it. */
function Connected({ kind, all }: { kind: KindShown; all: readonly KindShown[] }) {
  const to = kind.has.flatMap((one) => all.filter(({ key }) => key === one.to).map((other) => ({ other, by: one.name })));
  const from = all.filter(({ key }) => key !== kind.key).flatMap((other) => other.has.filter((one) => one.to === kind.key).map((one) => ({ other, by: one.name })));
  return (
    <>
      <Ends name="Leads to" all={to} />
      <Ends name="What leads here" all={from} />
    </>
  );
}

function Ends({ name, all }: { name: string; all: readonly { other: KindShown; by: string }[] }) {
  const { link } = useGoing();
  if (!all.length) return null;
  return (
    <section aria-label={name}>
      <h2 className="kind-more">{name}</h2>
      <ul className="kind-lines">
        {all.map(({ other, by }) => {
          const { href, onOpen } = link(folderAddress(other.key));
          return (
            <li key={`${other.key} ${by}`} className="kr">
              <Tile look={lookIn(other)} />
              <b>
                <a href={href} onClick={onOpen}>
                  <bdi>{kindName(other.name)}</bdi>
                </a>
              </b>
              <span className="soft">by the property {by}</span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
