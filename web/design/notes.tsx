/** Says that a text has notes which only agents read, and shows them after a press. An order to agents could hide there, so
 * nobody has to look for them. */
export const HiddenNotes = ({ count, isShown, onTurn }: { count: number; isShown: boolean; onTurn: () => void }) => (
  <p className="soft small notes" role="note">
    {count === 1 ? "1 hidden note" : `${count} hidden notes`} in this text, which agents read.{" "}
    <button type="button" className="more" aria-expanded={isShown} onClick={onTurn}>
      {isShown ? "Hide" : "Show"} {count === 1 ? "it" : "them"}
    </button>
  </p>
);
