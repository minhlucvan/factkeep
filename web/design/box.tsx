import { useId, type ComponentProps } from "react";

/** One line to write into. `says` stands below it, such as why something is not right yet. */
export function Box({ name, says, isWrong = false, isNameSeen = true, ...own }: Omit<ComponentProps<"input">, "className" | "style" | "name"> & { name: string; says?: string; isWrong?: boolean; isNameSeen?: boolean }) {
  const id = useId();
  return (
    <div className="box">
      <label htmlFor={id} className={isNameSeen ? undefined : "unseen"}>
        {name}
      </label>
      <input type="text" {...own} id={id} aria-invalid={isWrong || undefined} aria-describedby={says ? `${id}-says` : undefined} />
      {says && (
        <p id={`${id}-says`} className="soft" role={isWrong ? "alert" : undefined}>
          {says}
        </p>
      )}
    </div>
  );
}
