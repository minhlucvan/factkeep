import { useEffect, useLayoutEffect, useRef, useState } from "react";

import type { Computer } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { AGENTS } from "../questions.ts";
import { toPage } from "../heights.ts";
import { useSpace, useWords } from "../using.tsx";
import { whyOf } from "../words.ts";

export type Stage = "typing" | "asked" | "in" | "refused";

/** Takes the code that a computer shows, and says which computer it is. Only the second press lets it in. The page never
 * shows a code by itself: whoever types it has seen that computer, and so nobody lets in the one of a stranger. */
export function LetIn({ onStage, by = "agent" }: { onStage: (stage: Stage) => void; by?: "agent" | "terminal" }) {
  const space = useSpace();
  const own = useRef<HTMLDivElement>(null);
  const words = useRef<HTMLParagraphElement>(null);
  const box = useRef<HTMLInputElement>(null);
  const [stage, setStage] = useState<Stage>("typing");
  // It stays when the login ends while someone types, and is there again after they signed in.
  const [code, setCode] = useWords("join", "code");
  const [computer, setComputer] = useState<string | null>(null);
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);

  // What had the keyboard goes away with each stage. The first one takes nothing from anybody.
  const before = useRef<Stage>("typing");
  useEffect(() => {
    if (before.current === stage) return;
    before.current = stage;
    (stage === "asked" || stage === "in" ? words : box).current?.focus();
  }, [stage]);
  useLayoutEffect(() => {
    const part = own.current;
    return () => {
      if (part?.contains(document.activeElement)) toPage();
    };
  }, []);

  const send = async (path: string, then: (said: unknown) => void) => {
    setSending(true);
    setWhy("");
    try {
      then(await space.act<unknown>(path, { code }, [AGENTS]));
    } catch (error) {
      setWhy(whyOf(error));
      show("typing");
    }
    setSending(false);
  };
  const show = (next: Stage) => {
    setStage(next);
    onStage(next);
  };
  const look = () =>
    send("/api/join", (said) => {
      setComputer((said as Computer).computer);
      show("asked");
    });
  const decide = (way: "allow" | "refuse") =>
    send(`/api/join/${way}`, () => {
      setCode("");
      show(way === "allow" ? "in" : "refused");
    });

  return (
    <div ref={own} className="let-in">
      {stage === "asked" ? (
        <>
          <p ref={words} tabIndex={-1}>
            {computer ? <>A computer that calls itself “<bdi>{computer}</bdi>” asks to come in. </> : "A computer without a name asks to come in. "}
            {by === "terminal" ? "Did your own Terminal show you this code just now?" : "Did your own agent show you this code just now?"}
          </p>
          <p className="paste">{code.toUpperCase()}</p>
          <p className="soft small">For 90 days it could read everything here, suggest changes and take tasks. It can never say yes. If someone sent you the code, say no.</p>
          <div className="acts">
            <Button kind="main" disabled={isSending} onClick={() => void decide("allow")}>
              Yes, let it in
            </Button>
            <Button disabled={isSending} onClick={() => void decide("refuse")}>
              No
            </Button>
          </div>
        </>
      ) : stage === "in" ? (
        <p ref={words} tabIndex={-1}>{by === "terminal" ? "The computer is in. Go on in Terminal." : "The computer is in. Your agent goes on by itself."}</p>
      ) : (
        <form
          onSubmit={(event) => {
            event.preventDefault();
            if (!isSending) void look();
          }}
        >
          <Box
            ref={box}
            name="The code that it shows"
            placeholder="BCDF-GHJK"
            required
            maxLength={20}
            autoComplete="off"
            autoCapitalize="characters"
            spellCheck={false}
            value={code}
            onChange={(event) => setCode(event.target.value)}
            isWrong={why !== ""}
            {...(why && { says: why })}
          />
          <Button isSubmit>Go on</Button>
        </form>
      )}
      <p role="status" className="soft small">
        {stage === "refused" && "It got nothing, and its code works no more."}
      </p>
    </div>
  );
}
