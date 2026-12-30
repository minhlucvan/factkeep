/** Without this, a browser opens a file that is dropped beside a page in the place of the app. The text of a page takes it
 * before. */
export function catchesFiles(say: (words: string) => void, on: EventTarget = document): () => void {
  const over = (event: Event) => {
    if (hasFiles(event)) event.preventDefault();
  };
  const drop = (event: Event) => {
    if (event.defaultPrevented || !hasFiles(event)) return;
    event.preventDefault();
    say("Nothing was put in. Drop a file on the text of a page that you can write in.");
  };
  on.addEventListener("dragover", over);
  on.addEventListener("drop", drop);
  return () => {
    on.removeEventListener("dragover", over);
    on.removeEventListener("drop", drop);
  };
}

const hasFiles = (event: Event): boolean => (event as DragEvent).dataTransfer?.types.includes("Files") === true;
