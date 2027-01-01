import { useId, useState } from "react";

import type { Space } from "../../client/space.ts";
import { Button } from "../../design/button.tsx";
import { Setting } from "../../design/controls.tsx";
import { AGENTS, AT_WORK, LOGINS, MEMBERS, SPACES } from "../questions.ts";
import { useSpace } from "../using.tsx";
import { whyOf } from "../words.ts";

/** The two actions that change a name: the space's, and the one that others see for the person who asks. */
export const SPACE_NAME = "/v1/do/space.rename";
export const YOUR_NAME = "/v1/do/person.rename";
/** What shows a name, and is asked again after a change: the spaces, the members, the agents and their owners, and the logins. */
export const NAME_QUESTIONS = [SPACES, MEMBERS, AGENTS, AT_WORK, LOGINS] as const;

/** Sends a new name, asks again for what shows it, and asks again who this is, so the side list and the greeting change too. */
export async function saveName(space: Pick<Space, "act" | "refreshMe">, kind: "space" | "you", typed: string): Promise<void> {
  await space.act(kind === "space" ? SPACE_NAME : YOUR_NAME, { name: typed.trim() }, NAME_QUESTIONS);
  await space.refreshMe();
}

/** The field of a name while it is being changed: Save, Cancel, and why it did not work in plain words. */
export function NameEditor({ label, typed, why, isSaving, onChange, onSave, onCancel }: { label: string; typed: string; why: string; isSaving: boolean; onChange: (typed: string) => void; onSave: () => void; onCancel: () => void }) {
  const id = useId();
  return (
    <form
      className="settings-name settings-name-edit"
      onSubmit={(event) => {
        event.preventDefault();
        if (typed.trim() && !isSaving) onSave();
      }}
    >
      <div className="settings-name-fields">
        <input
          type="text"
          aria-label={label}
          autoComplete="off"
          maxLength={60}
          value={typed}
          aria-invalid={why !== "" || undefined}
          aria-describedby={why ? `${id}-why` : undefined}
          onChange={(event) => onChange(event.target.value)}
        />
        <Button kind="main" isSubmit disabled={isSaving || !typed.trim()}>
          Save
        </Button>
        <Button onClick={onCancel} disabled={isSaving}>
          Cancel
        </Button>
      </div>
      {why && (
        <p id={`${id}-why`} className="settings-name-why" role="alert">
          {why}
        </p>
      )}
    </form>
  );
}

/** A name in Settings: it stands as it is until Edit is pressed, and then a small field, Save and Cancel take its place. */
export function NameSetting({ kind, label, says, value }: { kind: "space" | "you"; label: string; says: string; value: string }) {
  const space = useSpace();
  const [isEditing, setEditing] = useState(false);
  const [typed, setTyped] = useState(value);
  const [why, setWhy] = useState("");
  const [isSaving, setSaving] = useState(false);
  const begin = () => {
    setTyped(value);
    setWhy("");
    setEditing(true);
  };
  const stop = () => {
    setWhy("");
    setEditing(false);
  };
  const save = async () => {
    if (isSaving || !typed.trim()) return;
    setSaving(true);
    setWhy("");
    try {
      await saveName(space, kind, typed);
      setEditing(false);
    } catch (error) {
      setWhy(whyOf(error));
    } finally {
      setSaving(false);
    }
  };
  return (
    <Setting name={label} says={says}>
      {isEditing ? (
        <NameEditor
          label={label}
          typed={typed}
          why={why}
          isSaving={isSaving}
          onChange={(now) => {
            setTyped(now);
            setWhy("");
          }}
          onSave={() => void save()}
          onCancel={stop}
        />
      ) : (
        <span className="settings-name">
          <span>{value}</span>
          <Button onClick={begin}>Edit</Button>
        </span>
      )}
    </Setting>
  );
}
