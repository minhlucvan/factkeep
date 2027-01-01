// The code of the link stands behind `#`. A browser sends that to no server, so the code is in no log on the way.
// The page of the first link and the page for signing in both read it here and send it on in a hidden form.
const signingIn = location.pathname === "/sign-in";
const given = decodeURIComponent(location.hash.slice(1).split("&")[0] || "");
addEventListener("hashchange", () => location.reload());
if (signingIn) {
  // A sign-in link: nothing for a person to type. The hidden form carries the key to the server.
  const form = document.querySelector("form[action='/sign-in']");
  const field = form && form.querySelector("input[name=key]");
  if (form && field && given) {
    field.value = given;
    form.submit();
  }
} else if (given) {
  // The first space is called “My space” and its person is “You”; both are renamed later in Settings.
  const form = document.createElement("form");
  form.method = "post";
  form.action = "/begin";
  form.hidden = true;
  for (const [name, value] of [["code", given], ["auto", "1"]]) {
    const field = document.createElement("input");
    field.type = "hidden";
    field.name = name;
    field.value = value;
    form.append(field);
  }
  document.body.append(form);
  form.submit();
} else {
  const missing = document.getElementById("missing");
  if (missing) missing.hidden = false;
}