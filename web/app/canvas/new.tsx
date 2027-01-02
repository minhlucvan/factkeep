//! The way to a new, empty canvas from the New page window.

import { useRef, useState } from "react";

import { Refusal } from "../../client/wire.ts";
import { Sign } from "../../design/signs.tsx";
import { reviewOf, touchedBy } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { letters, whyOf } from "../words.ts";
import { emptyCanvas } from "./model.ts";

const TITLE = "Untitled canvas";

/** Makes an empty canvas and goes to it. The key is free, so nobody's canvas is ever replaced. */
export function NewCanvasButton({ onDone }: { onDone?: () => void } = {}) {
    const space = useSpace();
    const { go } = useGoing();
    const { tell } = useTelling();
    const isMaking = useRef(false);
    const [isBusy, setBusy] = useState(false);
    if (space.me.role === "read") return null;
    const make = async (): Promise<void> => {
        if (isMaking.current) return;
        isMaking.current = true;
        setBusy(true);
        try {
            let key = "";
            for (let turn = 0; turn < 5; turn += 1) {
                key = `canvases/untitled-${letters(6)}`;
                try {
                    await space.act(
                        "/v1/team/push",
                        { artifacts: [{ key, artifact: { _artifact: { title: TITLE, body: { canvas: emptyCanvas() } } } }] },
                        [...touchedBy(key), reviewOf(key)],
                    );
                    break;
                } catch (error) {
                    // Another canvas took this name. Try another one; nothing of anyone else is replaced.
                    if (error instanceof Refusal && error.status === 409 && turn < 4) continue;
                    throw error;
                }
            }
            go(`/w/${key}`);
            onDone?.();
        } catch (error) {
            tell(whyOf(error));
        } finally {
            isMaking.current = false;
            setBusy(false);
        }
    };
    return (
        <button type="button" className="nav" disabled={isBusy} onClick={() => void make()}>
            <Sign name="plus" />
            {isBusy ? "Making a canvas…" : "New canvas"}
        </button>
    );
}
