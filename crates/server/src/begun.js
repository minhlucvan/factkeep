// A "Copy" for the key. Without a script it can still be selected.
for (const [id, name, main] of [["key", "your key", false]]) {
  const words = document.getElementById(id);
  const button = document.createElement("button");
  const said = document.createElement("span");
  button.type = "button";
  button.className = main ? "copy main" : "copy";
  button.textContent = `Copy ${name}`;
  said.className = "copied";
  said.setAttribute("role", "status");
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(words.textContent);
      said.textContent = "Copied.";
    } catch {
      getSelection().selectAllChildren(words);
      said.textContent = "The browser did not allow it. The text is selected: copy it yourself.";
    }
  });
  words.after(button, said);
}
