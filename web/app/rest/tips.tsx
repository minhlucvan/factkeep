import { useState } from "react";

import type { Tip, TipLine, Tips as Answer } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Menu } from "../../design/menu.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { tipsOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { many, nameOf } from "../words.ts";
import { Judge } from "./judge.tsx";
import { getsIt, partsOf, scopesOf } from "./tips.ts";
import "./rest.css";

/** So many are drawn at first. What waits for a decision comes first of all. */
const PART = 40;

/** What agents learned while they worked. */
export function Tips({ scope }: { scope: string }) {
  const question = tipsOf(scope);
  const { value, why } = useAnswer<Answer>(question);
  const { go } = useGoing();
  const [most, setMost] = useState(PART);
  const choices = scopesOf(value?.scopes ?? {}, scope);
  const chosen = choices.find(({ id }) => id === scope);
  return (
    <Page look={LOOKS.tips} title="Tips">
      <p className="soft">What agents learned while they worked. An agent that takes a task gets the ones that fit.</p>
      <div className="rest-bar">
        <Menu
          trigger={<Button kind="quiet" aria-label={`${chosen?.name}. Choose a place`}>{chosen?.name}</Button>}
          groups={[{ items: choices.map((one) => ({ ...one, isChosen: one.id === scope })) }]}
          onChoose={(id) => go(id ? `/tips?${new URLSearchParams({ scope: id })}` : "/tips", "beside")}
        />
      </div>
      {!value ? (
        <Waiting why={why} />
      ) : value.tips.length ? (
        <>
          {value.tips.slice(0, most).map((line) => (
            <OneTip key={line.key} line={line} question={question} />
          ))}
          {value.tips.length > most && <Button onClick={() => setMost(most + PART)}>Show more</Button>}
        </>
      ) : (
        <p className="soft">{scope ? "Nobody has learned anything here yet." : "No agent has written a tip yet."}</p>
      )}
    </Page>
  );
}

function OneTip({ line, question }: { line: TipLine; question: string }) {
  const { me } = useSpace();
  const decides = me.role === "approve" || me.role === "manage";
  const { key, version, reach, by, helped, judged, tip, used_by: users, newer } = line;
  const { label, tone, more } = getsIt(line);
  const { link } = useGoing();
  const exact = (version: number) => {
    const { href, onOpen } = link(`/w/${key}?v=${version}`);
    return { href, onClick: onOpen };
  };
  return (
    <article className="tip" aria-label={tip.title}>
      <h2>
        <a {...exact(version)}>
          <bdi>{tip.title}</bdi>
        </a>
      </h2>
      <p className="tip-about">
        <Label tone={tone}>{label}</Label>
        <span className="soft">
          {by && (
            <>
              <bdi>{nameOf(by)}</bdi> wrote it.{" "}
            </>
          )}
          <bdi>{more}</bdi> {judged ? `It helped in ${helped} of ${many(judged, "judged task")}.` : "Nobody has judged a result with it yet."}
        </span>
      </p>
      <Parts tip={tip} />
      {users.length > 0 && (
        <p className="soft small">
          Used by{" "}
          {users.map(({ name, tasks, owner }, at) => (
            <span key={name}>
              {at > 0 && ", "}
              <bdi>{nameOf(name)}</bdi> in {many(tasks, "task")}
              {owner && (
                <>
                  {" "}
                  (looked after by {owner === me.name ? "you" : <bdi>{nameOf(owner)}</bdi>})
                </>
              )}
            </span>
          ))}
          .
        </p>
      )}
      {decides && <Judge name={tip.title} about={key} version={version} mayYes={reach !== "proven"} mayNo={reach !== "retired"} question={question} />}
      {newer && (
        <section className="tip-newer" aria-label={`Newer words for ${tip.title}`}>
          <h3>
            <a {...exact(newer.version)}>{decides ? "Newer words wait for your yes" : "Newer words wait for a yes"}</a>
          </h3>
          {newer.by && (
            <p className="soft small">
              <bdi>{nameOf(newer.by)}</bdi> wrote them.
            </p>
          )}
          {newer.tip.title !== tip.title && (
            <p>
              <strong>
                <bdi>{newer.tip.title}</bdi>
              </strong>
            </p>
          )}
          <Parts tip={newer.tip} older={tip} />
          {decides && <Judge name={newer.tip.title} about={key} version={newer.version} mayYes mayNo question={question} />}
        </section>
      )}
    </article>
  );
}

function Parts({ tip, older }: { tip: Tip; older?: Tip }) {
  return (
    <dl className="tip-parts">
      {partsOf(tip, older).map(({ name, words, isOther }) => (
        <div key={name}>
          <dt className="soft">{name}</dt>
          <dd className={older && !isOther ? "soft" : undefined}>
            {words === null ? "Taken out" : <bdi>{words}</bdi>} {isOther && <Label tone="blue">changed</Label>}
          </dd>
        </div>
      ))}
    </dl>
  );
}
