// The code of the link stands behind `#`. A browser sends that to no server, so the code is in no log on the way.
const code = document.querySelector("[name=code]");
if (location.hash.length > 1) code.value = location.hash.slice(1);
if (!code.value) {
  const wrong = document.createElement("p");
  wrong.setAttribute("role", "alert");
  wrong.textContent = "A part of the link is missing. Copy all of it from the terminal, and open it again.";
  document.querySelector("form").before(wrong);
}
// The whole link in the same tab differs only behind `#`, and for that a browser does not load a page again.
addEventListener("hashchange", () => location.reload());
