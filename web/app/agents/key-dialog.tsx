import { useState } from "react";

import { Box } from "../../design/box.tsx";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { accessOf, MODELS, VAULT } from "../questions.ts";
import { useSpace } from "../using.tsx";
import { whyOf } from "../words.ts";

/** Where a person gets a DeepSeek key, as the Vault recipe says. */
export const GET_KEY = "https://platform.deepseek.com/api_keys";

export type KeyBodyProps = {
  /** The short name of the agent that it starts, such as `researcher`. */
  name: string;
  value: string;
  onValue: (value: string) => void;
  /** Save key: keep it in the Vault and come back to the page. */
  onSave: () => void;
  /** Save and start: keep it in the Vault, then go on with the same click. */
  onSaveAndStart: () => void;
  onNotNow: () => void;
  isSending: boolean;
  why: string;
};

/** The one small dialog of a built-in agent: one DeepSeek key, asked once, never shown again. */
export function KeyBody({ name, value, onValue, onSave, onSaveAndStart, onNotNow, isSending, why }: KeyBodyProps) {
  return (
    <>
      <p>{`${name} runs on DeepSeek. Factkeep keeps the key in the Vault and adds it to model calls — ${name} never sees it.`}</p>
      <Box name="DeepSeek key" type="password" autoComplete="off" spellCheck={false} maxLength={4096} value={value} onChange={(event) => onValue(event.target.value)} />
      <p className="soft">Saved once, sealed in Settings → Access → Vault. Never shown again.</p>
      <p>
        <a href={GET_KEY} target="_blank" rel="noopener noreferrer">
          Where to get a DeepSeek key ↗
        </a>
      </p>
      <p className="soft">{`What ${name} reads is sent to DeepSeek and worked on there. A daily limit (5 million tokens a day) lives in Settings — it is not a question here.`}</p>
      {why && <p role="alert">{why}</p>}
      <div className="acts">
        <Button kind="main" disabled={isSending || !value} onClick={onSaveAndStart}>
          Save and start
        </Button>
        <Button disabled={isSending || !value} onClick={onSave}>
          Save key
        </Button>
        <Button kind="quiet" disabled={isSending} onClick={onNotNow}>
          Not now
        </Button>
      </div>
    </>
  );
}

/** Adds the DeepSeek key to the Vault, then comes back, or goes on with the start that was pressed. */
export function KeyDialog({ agent, name, onClose, onStart }: { agent: string; name: string; onClose: () => void; onStart: () => void }) {
  const space = useSpace();
  const [value, setValue] = useState("");
  const [why, setWhy] = useState("");
  const [isSending, setSending] = useState(false);
  const save = async (andStart: boolean) => {
    if (isSending || !value) return;
    setSending(true);
    setWhy("");
    try {
      await space.act("/v1/do/vault.add", { kind: "model", recipe: "deepseek", value }, [VAULT, MODELS, accessOf(agent)]);
      setValue("");
      setSending(false);
      onClose();
      if (andStart) onStart();
    } catch (error) {
      setWhy(whyOf(error));
      setSending(false);
    }
  };
  return (
    <Dialog name="Add your DeepSeek key once" isOpen onOpen={(isOpen) => { if (!isOpen) onClose(); }}>
      <KeyBody name={name} value={value} onValue={setValue} onSave={() => void save(false)} onSaveAndStart={() => void save(true)} onNotNow={onClose} isSending={isSending} why={why} />
    </Dialog>
  );
}
