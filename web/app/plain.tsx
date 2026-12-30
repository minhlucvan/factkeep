import "./plain.css";

export type PlainPart = { shape: "heading" | "words" | "list"; lines: string[] };
/** A text in Markdown that is no page here, such as a handbook before its yes. Its title stands on the page already. */
export function partsOf(text: string): PlainPart[] {
  const parts: PlainPart[] = [];
  let isOpen = false;
  for (const line of text.split("\n").map((one) => one.trim())) {
    if (!line) {
      isOpen = false;
      continue;
    }
    if (/^# /.test(line)) continue;
    const shape = /^#{2,} /.test(line) ? "heading" : /^(- |\d+\. )/.test(line) ? "list" : "words";
    const words = line.replace(shape === "heading" ? /^#+ / : shape === "list" ? /^(- (\[.\] )?|\d+\. )/ : "", "").replaceAll(/\*\*|`/g, "");
    const last = parts.at(-1);
    if (last && isOpen && last.shape === shape && shape !== "heading") last.lines.push(words);
    else parts.push({ shape, lines: [words] });
    isOpen = true;
  }
  return parts;
}

/** Such a text to read. Whatever somebody wrote only ever becomes words. */
export function Plain({ text }: { text: string }) {
  return (
    <div className="words plain">
      {partsOf(text).map(({ shape, lines }, at) =>
        shape === "heading" ? (
          <h2 key={at}>{lines[0]}</h2>
        ) : shape === "list" ? (
          <ul key={at}>
            {lines.map((line, at) => (
              <li key={at}>{line}</li>
            ))}
          </ul>
        ) : (
          <p key={at}>{lines.join(" ")}</p>
        ),
      )}
    </div>
  );
}
