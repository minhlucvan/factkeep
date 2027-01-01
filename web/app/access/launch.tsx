import { useState } from "react";

import type { LaunchPreview } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Note } from "../../design/note.tsx";
import { Sign } from "../../design/signs.tsx";
import { Waiting } from "../frame/index.tsx";
import { launchOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { launchWarning, programName, type LaunchProgram } from "./lines.ts";
import { LAUNCH_LOOKS } from "./looks.ts";

type Body = {
  preview: LaunchPreview;
  /** What the last press of Copy said. */
  status?: string;
  onCopy: () => void;
  onOpen?: () => void;
  onCancel?: () => void;
};

/** What a window would get: names, the warning, the command and the buttons. No value is in it. */
export function LaunchBody({ preview, status = "", onCopy, onOpen, onCancel }: Body) {
  const name = programName(preview.program);
  return (
    <>
      <p className="soft">A new terminal window starts with these settings. Nothing is typed, and no provider key is shown.</p>
      <dl className="access-env" aria-label={`Settings for ${name}`}>
        {preview.env.map(({ name: env, about }) => (
          <div className="access-env-row" key={env}>
            <dt><code className="access-env-name">{env}</code></dt>
            <dd>{about}</dd>
          </div>
        ))}
      </dl>
      <div className="access-warn">
        <Note>{launchWarning(name)}</Note>
      </div>
      <p className="soft small">
        The command carries no secret: <code className="access-command">{preview.command}</code>
      </p>
      {preview.why && <p className="soft small">{preview.why}</p>}
      <div className="access-actions">
        {preview.may_open && (
          <Button kind="main" disabled={!onOpen} onClick={() => onOpen?.()}>
            Open {name}
          </Button>
        )}
        <Button kind={preview.may_open ? "line" : "main"} onClick={onCopy}>
          Copy command
        </Button>
        {onCancel && (
          <Button kind="quiet" onClick={onCancel}>
            Cancel
          </Button>
        )}
      </div>
      <p role="status" className="soft small">{status}</p>
    </>
  );
}

export type LaunchDialogOwn = { profile: string; name: string; program: LaunchProgram; onClose: () => void; onOpen?: () => void };

/** Opens Claude Code or Codex with a profile: this pass copies the command for a terminal on this Mac. */
export function LaunchDialog({ profile, name, program, onClose, onOpen }: LaunchDialogOwn) {
  const { value, why } = useAnswer<LaunchPreview>(launchOf(profile, program));
  const [status, setStatus] = useState("");
  const copy = async () => {
    if (!value) return;
    try {
      await navigator.clipboard.writeText(value.command);
      setStatus("The command is copied. Run it in Terminal on this Mac.");
    } catch {
      setStatus("The browser did not allow it. Select the command above and copy it yourself.");
    }
  };
  return (
    <Dialog name={`Open ${LAUNCH_LOOKS[program].name} with ${name}`} isOpen onOpen={(isOpen) => !isOpen && onClose()}>
      {value ? (
        <LaunchBody preview={value} status={status} onCopy={() => void copy()} onOpen={onOpen} onCancel={onClose} />
      ) : (
        <Waiting why={why} />
      )}
    </Dialog>
  );
}

/** One press to see what a profile would give a window agent, and the command to run it. */
export function OpenWithProfile({ profile, name, program, kind = "main" }: { profile: string; name: string; program: LaunchProgram; kind?: "main" | "line" }) {
  const [isOpen, setOpen] = useState(false);
  return (
    <>
      <Button kind={kind} onClick={() => setOpen(true)}>
        <Sign name={LAUNCH_LOOKS[program].sign} />
        Open {programName(program)}
      </Button>
      {isOpen && <LaunchDialog profile={profile} name={name} program={program} onClose={() => setOpen(false)} />}
    </>
  );
}

