"use strict";
// Walks through the web app as people do, in a frame. `mod.rs` says how to start it. What the page must not do is only
// noticed here, so a step looks for what a person would see, and never for how the page does it.

// ---- Tools ----

const tell = (path, body) => fetch(`/walk${path}`, { method: "POST", body: JSON.stringify(body) });
const set = (body) => tell("/set", body);
const press = (...keys) => keys.reduce((before, key) => before.then(() => tell("/press", { key })), Promise.resolve());
const pause = (time) => new Promise((done) => setTimeout(done, time));

/** Speaks to the server as a program with the key of this name. */
const as = (who, path, body) => speak(`/walk/as/${who}`, who, path, body);

/** Speaks to the server as a program that logged in. */
const with_ = (login, path, body) => speak(`/walk/with/${login.secret}`, login.name, path, body);

async function speak(door, who, path, body) {
  const headers = body ? { "Content-Type": "application/json" } : {};
  const answer = await fetch(`${door}${path}`, { method: body ? "POST" : "GET", headers, body: body && JSON.stringify(body) });
  const said = await answer.json().catch(() => null);
  if (!answer.ok) throw new Error(`${path} as ${who}: ${answer.status} ${JSON.stringify(said)}`);
  return said;
}

let frame, page, view;
let ran = false;
let told = [];
addEventListener("message", () => { ran = true; });

async function until(what, find, time = 10000) {
  const end = Date.now() + time;
  for (;;) {
    let found;
    try { found = await find(); } catch { found = null; }
    if (found) return found;
    if (Date.now() > end) throw new Error(`never: ${what}`);
    await pause(15);
  }
}

function is(what, right) {
  if (!right) throw new Error(`not: ${what}`);
}

/** Opens a page that need not be one of the app. */
async function show(path, width = 1100) {
  frame?.remove();
  frame = document.createElement("iframe");
  frame.style.cssText = `width: ${width}px; height: 750px; border: 0`;
  frame.src = path;
  document.body.append(frame);
  await new Promise((done) => {
    // Some links load the page anew, and then the walk goes on in that one.
    frame.addEventListener("load", () => {
      [page, view] = [frame.contentDocument, frame.contentWindow];
      view.addEventListener("message", () => { ran = true; });
      done();
    });
  });
}

async function load(path, width = 1100) {
  await show(path, width);
  // Each word of the bar for news, also one that goes away at once.
  told = [];
  const hear = () => { if (news()) told.push(news()); };
  new view.MutationObserver(hear).observe(await until("the bar for news", () => one("#news")), { attributes: true, childList: true, subtree: true });
  await until(`${path} opens`, () => one("#main") && !text().startsWith("Opening") && !one(".opening"));
}

const one = (what) => page.querySelector(what);
const all = (what) => [...page.querySelectorAll(what)];
const text = (what = "#main") => one(what)?.textContent ?? "";
/** How the name of a property is written in the page, which a press shows. */
const writtenName = (it) => (it.querySelector("[title]")?.title ?? it.textContent).trim();
/** The names of the properties below the title, and the value of one. */
const propertyNames = () => all(`${PROPERTIES} .prop > button`).map((it) => it.textContent.trim());
/** The value without who wrote it, which stands at the end of the same line. */
const valueText = (name) => {
  const it = property(name).cloneNode(true);
  it.querySelector(".wrote")?.remove();
  return it.textContent.trim();
};
const property = (name) => all(`${PROPERTIES} :is(.prop > button, dt)`).find((it) => it.textContent.trim() === name || writtenName(it) === name)?.nextElementSibling;
/** The names of the columns of a folder. */
const columns_ = () => all("#main .coll thead th").map((it) => it.textContent.trim());
/** The ground of the smallest part in here that has one and says exactly this. */
const groundOf = (words, within) => [within, ...within.querySelectorAll("*")].filter((it) => it.textContent.trim() === words).map((it) => view.getComputedStyle(it).backgroundColor).findLast((color) => color !== "rgba(0, 0, 0, 0)");
/** The parts of a page by the names that a screen reader says. The walks of a page ask for these, for roles and for
    words, and not for how something is drawn, so that a page can get a new look. */
const YOUR_YES = '[aria-label="Your yes"]';
const PROPERTIES = '[aria-label="Properties"]';
/** The smallest part in sight that has these words. */
const saying = (words, within = one("#main")) => [within, ...within.querySelectorAll("*")].find((it) => it.textContent.includes(words) && it.checkVisibility() && ![...it.children].some((inner) => inner.textContent.includes(words)));
/** Whether some part says exactly this and nothing more. */
const hasExactly = (what, words) => all(`${what} *`).some((it) => it.checkVisibility() && it.textContent.trim() === words);
/** What a button or a summary with these words opens, and whether it is open. */
const opens = (words) => {
  const it = named(words);
  is(`there is “${words}”`, it);
  return it.tagName === "SUMMARY" ? { is: it.parentElement.open, part: it.parentElement } : { is: it.getAttribute("aria-expanded") === "true", part: page.getElementById(it.getAttribute("aria-controls")) };
};
/** What the page says of its own accord: in the bar, or for a moment below. */
const news = () => (one("#news").hidden ? "" : text("#news")) + text(".toast");
const named = (words, within = page) => [...within.querySelectorAll("button, a, summary")].find((it) => it.textContent.trim() === words || it.getAttribute("aria-label") === words);
const click = async (words) => (await until(`a button “${words}”`, () => (words instanceof RegExp ? all("button").find((it) => words.test(it.textContent.trim())) : named(words)))).click();
/** Where a person types the code that a computer shows. */
const codeBox = () => one("#main .let-in input");
/** The box in which a person looks for a page, and what it stands in. */
const finding = () => one("#find, [role=dialog]:has([type=search])");
const findBox = () => finding()?.querySelector("input");
const lookedFor = async (words) => { await click(/^Search/); type(await until("the box", findBox), words); };
/** What a person calls `agents/writer` or `people/di`. Nobody looks at how it begins, or at its first letter. */
const says = (words, name) => words.toLowerCase().includes(name.slice(name.indexOf("/") + 1));
/** The words of a line without what only a screen reader says about a name. */
const line_ = (it) => (it?.textContent ?? "").replaceAll(" (agent)", "");
const count = (what) => Number(text(what).replace(",", ""));

function type(box, words) {
  box.focus();
  // As the browser does it. A page may listen to what a script sets, and would take it for its own.
  const kind = box.tagName === "TEXTAREA" ? view.HTMLTextAreaElement : view.HTMLInputElement;
  Object.getOwnPropertyDescriptor(kind.prototype, "value").set.call(box, words);
  box.dispatchEvent(new view.Event("input", { bubbles: true }));
}

const TASKS = "sys/tasks/";
const addressOf = (task) => `/t/${task.slice(TASKS.length)}`;
const document_ = (key, saw, markdown, title = key) => ({ key, saw, artifact: { _artifact: { title, body: { markdown } } } });
const push = (who, artifacts, more = {}) => as(who, "/v1/team/push", { artifacts, ...more });
const assign = async (tasks) => (await as("people/cy", "/v1/team/assign", { tasks })).tasks;
const claim = async (task) => (await as("agents/writer", "/v1/team/claim", { task })).held;
const store = (key, fact) => as("people/cy", "/v1/store/commit", { writes: [{ key, fact }], expected: [{ key, version: null }] });
/** What the part of the yes says about a decision on this version. */
const verdict = () => text("#yes .state");
const YES = "Yes, this is right";
/** The yes in Today. It can be pressed as soon as all that it covers stands there. */
const yesNow = () => all("#main button").find((it) => /^Yes/.test(it.textContent.trim()) && !it.disabled);
const work = (title, after = []) => ({ name: title.toLowerCase(), title, goal: "Write it down", for: "agents/writer", after });

// What a person finds, whatever class the page gives it: a part by its name, a line of a list, a word that stands alone.

const inOrder = (what, within) => [...(within?.querySelectorAll(what) ?? [])];
/** A part of the page, by the name that a screen reader says or by the heading that it begins with. */
const region = (name) => all("#main [aria-label]").find((it) => it.getAttribute("aria-label") === name && !it.matches("a, button, input, select, textarea"))
  ?? all("#main :is(h2, h3)").find((it) => it.textContent.replace(/[\d,\s]+$/, "").trim() === name)?.parentElement;
/** The lines of the lists in a part, or on the page. A part that is not there has none. A list inside a line is a part of
    that line. */
const lines = (...parts) => {
  const [within] = parts.length ? parts : [one("#main")];
  return inOrder("li, tbody tr", within).filter((it) => !within.contains(it.parentElement.closest("li, tbody tr")));
};
/** Whether these words stand alone in it, such as a label or a name, and not as a piece of a sentence. */
const hasLabel = (it, words) => inOrder("*", it).some((part) => part.textContent.replace(" (agent)", "").trim().toLowerCase() === words.toLowerCase());
const pressIn = (it, words) => inOrder("button, a, summary", it).find((one) => one.textContent.trim() === words);
/** The number in the heading of a part. */
const numberOf = (name) => Number(/([\d,]+)\s*$/.exec(inOrder("h2, h3", region(name))[0].textContent)[1].replace(",", ""));
/** What stands beside a name in a list of names and values. */
const valueOf = (name) => all("#main dt").find((it) => it.textContent.trim() === name)?.nextElementSibling.textContent ?? "";
/** What stands between the title and the next heading, where a page says how it stands. */
function belowTitle() {
  const [title, next] = all("#main :is(h1, h2, h3)");
  const range = page.createRange();
  range.setStartAfter(title);
  if (next) range.setEndBefore(next);
  else range.setEndAfter(one("#main").lastChild);
  return range.toString();
}
/** Whether the page says that a person must answer. */
const isAsked = () => Boolean(region("A question"));

// The page of tasks, and the line in which a person gives work.

const PLACE = "May write in";
/** The line for the words of a task that is asked for again, while it is open. */
const workLine = () => one("[role=dialog] :is(input[type=text], textarea)");
/** The rows of the page on which a person writes new work, and whom it is for. */
const workRows = () => region("Work");
const isFor = (who) => Boolean(workRows() && named(`Who: ${who}`));
/** Opens a menu, and chooses in it what begins with these words. */
const choose = async (opener, words) => {
  (typeof opener === "string" ? await until(opener, () => named(opener)) : opener).click();
  (await until(`“${words}” in the menu`, () => all("[role=menuitem], [role=option]").find((it) => it.textContent.trim().startsWith(words)))).click();
  await until("the menu is closed", () => !one("[role=menuitem], [role=option]"));
};
/** Writes the title of new work and hands its page over. */
const handOver = async (words) => {
  type(await until("the title", () => workRows() && one("#title")), words);
  await until("it is kept", () => text("h1") === words && text("#saved") === "Saved");
  (await until("handing over", () => { const it = named("Hand over"); return it && !it.disabled && it; })).click();
};
const giveWork = async (words) => {
  await handOver(words);
  await until("an agent can take it", () => !named("Hand over") && workRows().textContent.includes("To do"));
};
/** Sends the line of a task that is asked for again. The task that it makes is the next page. */
const sendAgain = async (words) => {
  const before = page.location.pathname;
  type(await until("the line", workLine), words);
  strike(workLine(), "Enter");
  await until("the task", () => page.location.pathname !== before && page.location.pathname.includes("/t/") && !workLine());
  return page.location.pathname;
};
/** From the page of an agent to a page of work for it. */
const giveFromMenu = async (who) => {
  await click("Give work");
  // The title takes the keyboard a moment after it is there.
  await until("a page for this one", () => isFor(who) && page.activeElement === one("#title"));
};
/** Begins the page of new work, and says who should do it. */
const newTask = async (who) => {
  await click("New task");
  (await until("who does it", () => workRows() && named("Who: empty"))).click();
  (await until(who, () => all("[role=menuitem]").find((it) => it.textContent.trim().startsWith(who)))).click();
  await until("chosen", () => !one("[role=menuitem]") && isFor(who));
};
/** The tasks in the list, and how many the page says that there are. */
const tasks_ = () => lines().filter((it) => it.querySelector('[aria-label^="Done: "]'));
const howMany = () => Number(all("#main [role=status]").map((it) => /^([\d,]+) tasks?$/.exec(it.textContent)?.[1]).find(Boolean)?.replaceAll(",", ""));
/** What one can choose in the menu “Filter”, by the name of the group. */
const filters = async (group) => {
  frame.focus();
  await click("Filter");
  const found = await until(group, () => all("[role=group]").find((it) => page.getElementById(it.getAttribute("aria-labelledby"))?.textContent === group));
  const all_ = inOrder("[role=menuitem]", found).map((it) => it.textContent.replace(", chosen", " *"));
  await press("Escape");
  await until("the menu is closed", () => !one("[role=menuitem]"));
  return all_;
};

/** One name on the page “Logins and keys”, with its versions, its work and its keys. */
const holder = (name) => all('[aria-label="Agents"] > ul > li, [aria-label="People"] > ul > li').find((it) => it.getAttribute("aria-label").toLowerCase() === name.slice(name.indexOf("/") + 1));
/** The keyboard comes into an open question a moment after it is drawn. It comes to a button that ends nothing. */
const onSafe = async () => {
  const at = () => page.activeElement.getAttribute("aria-label") ?? page.activeElement.textContent;
  const isIn = () => one("[role=dialog]").contains(page.activeElement);
  await until("the keyboard is in the question", isIn);
  is(`the keyboard is on a safe button, and not on: ${at()}`, ["Close", "Keep it"].includes(at()));
};
/** Ends what was asked for. The keyboard is not on the button for that. */
const endIt = async () => {
  await until("asked again", () => one("[role=dialog]") && !named("End it", one("[role=dialog]")).disabled);
  await onSafe();
  named("End it", one("[role=dialog]")).click();
};

/** Watches from now on whether a login could be ended while its page did not name this one yet. */
const tooEarly = (name) => {
  let found = false;
  const look = () => {
    const box = one("[role=dialog]");
    const button = box && named("End it", box);
    if (button && !button.disabled && !box.textContent.includes(name)) found = true;
  };
  const watch = new view.MutationObserver(look);
  watch.observe(page.body, { subtree: true, childList: true, attributes: true, characterData: true });
  return () => {
    watch.disconnect();
    return found;
  };
};

const EVIL = `<img src=x onerror="parent.postMessage(1,'*')"> \u202eevil`;

async function ownActsAreNoNews() {
  await pause(700);
  const own = told.filter((words) => words.includes("changed"));
  is(`the own act is no news, but the page said “${own[0]}”`, !own.length);
}

// ---- What people and agents do together ----

async function together(step) {
  let first, join, task, held;
  const report = "reports/north";
  const value = "trials/germination";
  /** Writes into the box for a no or a comment, and sends it. */
  const send = async (name, words, how) => {
    type(await until(name, () => all("input").find((it) => it.getAttribute("aria-label") === name)), words);
    await click(how);
  };
  const CHAIN = "The tasks before and after this one";
  const boxes = () => inOrder("a", region(CHAIN));

  await step("the side says who and where", async () => {
    await load("/");
    await until("Today", () => page.location.pathname === "/today" && text("h1").includes("Ana"));
    is("where", text("#side").includes("acme") && named("Today", one("#side")).getAttribute("aria-current") === "page");
    is("the places", ["Graph", "Policies", "Mandates", "Members", "Tasks", "Journal", "Trash"].every((name) => named(name, one("#side")).checkVisibility()));
    is("who", text("#side").includes("Ana"));
  });

  await step("three tasks run at once, and one joins them", async () => {
    await assign(Array.from({ length: 60 }, (_, at) => ({ ...work(`filler${at}`), for: "agents/checker" })));
    [task] = await assign([{ ...work("North"), goal: EVIL }, work("South"), work("West"), work("Join", ["north", "south", "west"])]);
    first = addressOf(task);
    await load(first);
    await until("the picture", () => region(CHAIN));
  });

  await step("the picture has every task, state and arrow", async () => {
    is("four tasks", boxes().length === 4);
    is("three arrows", inOrder("path[marker-end]", region(CHAIN)).length === 3);
    is("this task", boxes().filter((box) => box.hasAttribute("aria-current")).map((box) => box.getAttribute("aria-label")).join() === "North, writer, Ready, this task");
    is("a state", boxes().some((box) => box.getAttribute("aria-label") === "Join, writer, Comes later"));
    const place = (title) => Number(boxes().find((node) => node.textContent.includes(title)).querySelector("rect").getAttribute("x"));
    is("the join stands after them", place("Join") > place("South") && place("North") === place("South"));
  });

  await step("a box in the picture opens its task", async () => {
    const box = boxes().find((node) => node.textContent.includes("Join"));
    box.dispatchEvent(new view.MouseEvent("click", { bubbles: true, cancelable: true }));
    await until("the join", () => text("h1") === "Join");
    is("what it waits for", saying("It begins after").textContent.includes("North"));
    join = page.location.pathname;
  });

  await step("the tasks can be narrowed, and the address says so", async () => {
    const rows = (words) => tasks_().length > 1 && tasks_().every((row) => row.textContent.includes(words));
    await load("/tasks");
    await choose("Filter", "writer");
    await until("the address", () => page.location.search === "?for=agents%2Fwriter");
    await until("only the writer", () => rows("writer"));
    await choose("Filter", "Comes later (");
    await until("both in the address", () => ["state=blocked", "for="].every((part) => page.location.search.includes(part)));
    await until("only blocked ones", () => tasks_().length === 1 && tasks_()[0].textContent.includes("Join"));
    is("the chosen one", named("Only Comes later. Take this away") && named("Only for writer. Take this away"));
    is("the count", howMany() === 1);
    is("the menu says it too, with how many each has", (await filters("How far they are")).filter((it) => it.endsWith(" *")).join() === "Comes later (1) *");
    await load("/tasks?by=people/cy&for=agents/checker");
    is("a shared address", named("Only asked by Cy. Take this away") && rows("asked by Cy"));
    await load("/tasks?for=agents/checker");
    is("only the checker", rows("checker"));
    await load("/tasks?by=people/cy");
    is("only one asker", rows("asked by Cy"));
  });

  await step("more tasks come, none twice", async () => {
    await load("/tasks");
    if (tasks_().length === 50) await click("Show more");
    await until("all of them", () => tasks_().length === 64 && howMany() === 64);
    is("none twice", new Set(tasks_().map((it) => it.querySelector("a").href)).size === 64);
  });

  await step("a claim appears, and typed words and the keyboard stay", async () => {
    await load(first);
    named("Drop this task").click();
    const box = await until("the box", () => one("textarea"));
    type(box, "half a thought");
    box.setSelectionRange(4, 4);
    held = await claim(task);
    await until("In work", () => belowTitle().includes("In work"));
    is("the words", one("textarea").value === "half a thought");
    is("the keyboard", page.activeElement === one("textarea") && one("textarea").selectionStart === 4);
    is("who holds it", valueOf("In work") === "writer" && one('#main dd [title="In the window walk"]'));
  });

  await step("a question waits in Today, and one press shows it among the tasks", async () => {
    await as("agents/writer", "/v1/team/ask", { held, question: `Which money? ${EVIL}` });
    await load("/today");
    await until("it waits in Today", () => lines(region("What waits for you")).some((it) => it.textContent.includes("North") && it.textContent.includes("asks you something")));
    await load("/tasks?state=waiting");
    const [row, ...others] = tasks_();
    is("it alone waits", !others.length);
    is("the question", row.textContent.includes("Which money?") && hasLabel(row, "Waits for an answer"));
    is("the number", (await filters("How far they are")).includes("Waits for a person (1) *"));
    row.querySelector("a").click();
    await until("the question on its page", () => text('[aria-label="Questions for you"]').includes("Which money?"));
    is("its words stay words", !one("#main img"));
    await load(first);
    await until("the task", isAsked);
  });

  await step("an answer needs words", async () => {
    type(one("textarea"), "");
    named("Answer").click();
    await until("the reason", () => news().includes("An answer needs words"));
  });

  await step("someone was faster: refused, words kept", async () => {
    type(one("textarea"), "Use euros");
    // While a person has text chosen, news does not change the page under them. So only the refusal can show the new state.
    const chosen = page.createRange();
    chosen.selectNodeContents(one("h1"));
    view.getSelection().removeAllRanges();
    view.getSelection().addRange(chosen);
    const { line } = await as("people/cy", "/v1/team/task", { task });
    await as("people/cy", "/v1/team/answer", { task, saw: line.version, text: "Use dollars", drop: false });
    named("Answer").click();
    await until("told", () => news().length > 5);
    await until("the new state", () => !isAsked() && region("What happened").textContent.includes("Use dollars"));
    view.getSelection().removeAllRanges();
    is("the own answer is not stored", !region("What happened").textContent.includes("Use euros"));
    is("the words", one("textarea").value === "Use euros");
  });

  await step("a person answers, and the task is open again", async () => {
    held = await claim(task);
    await as("agents/writer", "/v1/team/ask", { held, question: "And now?" });
    await load(first);
    type(await until("the box", () => isAsked() && one("textarea")), "Yes, go on");
    await click("Answer");
    await until("open again", () => valueOf("Status") === "Ready");
    is("the newest step last", lines(region("What happened")).at(-1).textContent.includes("Yes, go on"));
    is("an empty box", !one("#main textarea")?.value);
  });

  await step("the task has the page that it made, at the version that it gave", async () => {
    held = await claim(task);
    await push("agents/writer", [document_(report, null, "# Spend\n\nOld words here.", "Report")], { held, done: true, note: "Done with care" });
    await push("agents/writer", [document_(report, 1, "# Spend\n\nNew words here.", "Report")]);
    await load(first);
    const link = await until("what it made", () => region("What it made")?.querySelector("a"));
    is("that version", link.getAttribute("href").endsWith(`/w/${report}?v=1`));
    link.click();
    await until("the page as it was", () => page.location.pathname === `/pages/${report}` && text().includes("Old words here"));
  });

  await step("a person comments on a value, and says no with words", async () => {
    await as("agents/writer", "/v1/team/push", { facts: [{ key: value, saw: null, set: { value: 61, text: "Germination in percent", kind: "observed", status: "proposed" } }] });
    await load(`/w/${value}`);
    await until("the value", () => text(".thing-value") === "61");
    await click("Comment");
    await send("Comment on all of it", "Which year?", "Save the comment");
    await until("the comment", () => ["Which year?", "1 open comment"].every((words) => region("Comments")?.textContent.includes(words)));
    await click("No");
    await click("Say no");
    await until("it needs words", () => news().includes("Say what is wrong first"));
    await send("What is wrong?", "It was 88", "Say no");
    await until("refused", () => text().includes("It was 88") && !named("No", region("Your yes")));
    await ownActsAreNoNews();
  });

  await step("a person settles, then says yes to what came next", async () => {
    await click("Settle");
    await until("settled", () => region("Comments").textContent.includes("1 settled"));
    await as("agents/writer", "/v1/team/push", { facts: [{ key: value, saw: 1, set: { value: 88, text: "Germination in percent", kind: "observed", status: "proposed" } }] });
    await until("told of it", () => text().includes("A newer version came while you read"));
    is("what a person reads stays", text(".thing-value") === "61" && !(named("Yes", region("Your yes"))?.disabled === false));
    await click("Show the newer one");
    await until("the newer one", () => text(".thing-value") === "88");
    await click("Yes");
    await until("approved", () => belowTitle().includes("You said yes"));
    is("not twice", !named("Yes", region("Your yes")) && named("Take back the yes"));
    await ownActsAreNoNews();
  });

  await step("two versions side by side", async () => {
    await load(`/w/${value}?v=2&since=1`);
    await click("Side by side");
    await until("both", () => region("Version 1") && region("Version 2"));
    await until("the old one and the new one", () => region("Version 1").textContent.includes("61") && region("Version 2").textContent.includes("88"));
  });

  await step("stored markup is only text", async () => {
    const html = `<script>top.postMessage(1,"*")</script><form action="/sign-out" method="post"><button>x</button></form><img src=x onerror="top.postMessage(1,'*')">`;
    await push("agents/writer", [
      document_("notes/evil", null, EVIL, EVIL),
      { key: "pages/evil", saw: null, artifact: { _artifact: { title: "Page", body: { html } } } },
    ]);
    for (const path of ["/today", "/pages", "/tasks", first, "/activity", "/journal", "/w/notes/evil"]) {
      await load(path);
      // ProseMirror draws an empty separator image in text; stored markup must make no image or script of its own.
      is(`no tag on ${path}`, !one("main img:not(.ProseMirror-separator), main script"));
      is(`the turning sign is a mark on ${path}`, !text().includes("\u202e") && !page.title.includes("\u202e"));
    }
    is("the title", text("h1").includes("<img"));
    await load("/w/pages/evil");
    is("closed in", (await until("the frame", () => one("main iframe"))).getAttribute("sandbox") === "");
    await pause(500);
    is("nothing ran", !ran);
  });

  await step("an agent has two versions to compare", async () => {
    await push("agents/checker", [document_("agents/checker", null, "# Checker\n\nFirst", "The checker")]);
    await load("/w/agents/checker");
    await click("Yes, take it");
    await until("approved", () => text().includes("Approved by Ana"));
    await push("agents/checker", [document_("agents/checker", 1, "# Checker\n\nSecond", "The checker")]);
    await load("/agents");
    const card = await until("the agent", () => holder("agents/checker"));
    is("both", ["Version 1 is approved", "Version 2 waits for a person"].every((words) => card.textContent.includes(words)));
    [...card.querySelectorAll("a")].find((link) => link.textContent === "Compare them").click();
    await until("side by side", () => region("Version 2")?.textContent.includes("Second") && region("Version 1").textContent.includes("First"));
  });

  await step("a key is shown once, and ends after a second press", async () => {
    const card = () => holder("agents/new");
    await load("/agents");
    await click("Make a key");
    const name = await until("the box", () => one("[role=dialog] input"));
    const right = () => one('[role=dialog] button[aria-label$="Choose what it may do"]');
    const rights = async () => {
      frame.focus();
      right().click();
      const found = (await until("the menu", () => all("[role=menuitem]").length && all("[role=menuitem]"))).map((it) => it.textContent.replace(", chosen", "")).join();
      await press("Escape");
      await until("the menu is closed", () => !one("[role=menuitem]"));
      return found;
    };
    type(name, "people/new");
    is("every role for a person", (await rights()) === "writes,sees,says yes,looks after it");
    await choose(right(), "says yes");
    type(name, "agents/new");
    is("only two for an agent", (await rights()) === "writes,sees" && right().textContent === "writes");
    await click("Make the key");
    const secret = (await until("the key", () => one("[role=dialog] input[readonly]"))).value;
    is("a key", secret.startsWith("fk_"));
    await load("/agents");
    is("gone afterwards", !page.documentElement.outerHTML.includes(secret) && !one("input[readonly]"));
    is("the own key", (await until("the people", () => text('[aria-label="People"]'))).includes("You are signed in with it"));
    card().querySelector("button").click();
    await endIt();
    await until("ended", () => card()?.textContent.includes("1 key ended") && !card().querySelector("button"));
  });

  await step("the activity follows, each thing once", async () => {
    await load("/activity");
    await push("agents/writer", [document_(report, 2, "# Third", "Report")]);
    const rows = () => all('[aria-label="What changed"] > li');
    await until("the new one first", () => rows()[0].textContent.includes("writer wrote version 3 of Report"));
    const keys = rows().map((row) => row.dataset.key);
    is("once", keys.length > 5 && new Set(keys).size === keys.length);
    is("a decision", rows().some((row) => row.textContent.includes("Ana approved")));
  });

  await step("who may only read sees no act", async () => {
    await set({ who: "people/bo" });
    await load("/today");
    is("no new task", !named("New task") && !text().includes("Go through them"));
    await load(join);
    is("no act on a task", !named("Drop this task") && !named("Drop the task") && !one("textarea"));
    await load(`/w/${value}`);
    is("no decision", text(".thing-value") === "88" && !["Yes", "No", "Take back the yes", "Comment"].some((it) => named(it, one("#main"))));
    await load("/agents");
    is("no keys", !named("Make a key") && !text().includes("may manage"));
  });
}

// ---- One scenario each ----

async function output(step) {
  const [task] = await assign([work("North")]);
  await step("a task gives a report, and then it changes", async () => {
    const held = await claim(task);
    await push("agents/writer", [document_("reports/north", null, "Old words")], { held, done: true, note: "Done with care" });
    await push("agents/writer", [document_("reports/north", 1, "New words")]);
  });
  await step("its output opens at the version that the task gave", async () => {
    await load(addressOf(task));
    is("what the agent said", text().includes("Done with care"));
    const link = one('[aria-label="What it made"] a');
    is("the version", link.getAttribute("href").endsWith("/w/reports/north?v=1"));
    link.click();
    await until("version 1", () => page.location.search === "?v=1" && text().includes("Old words") && named("Back to the newest"));
    is("not the new one", !text().includes("New words"));
  });
}

async function stored(step) {
  for (const status of ["proposed", "supported"]) {
    await step(`an approved artifact was stored as ${status}`, async () => {
      const value = { _artifact: { title: "Report", body: { markdown: "Words" } } };
      const key = `reports/${status.length}`;
      await store(key, { value, kind: "observed", status });
      await load(`/pages/${key}`);
      await click("Approve");
      await until("approved", () => belowTitle().includes("Approved by Ana"));
      is("only the decision at the top", !text().toLowerCase().includes(status));
      await load(`/w/${key}?v=1&stored=1`);
      await until("the stored status", () => new RegExp(`"status":\\s*"${status}"`).test(text('[aria-label="What is stored"]')));
    });
  }
}

async function warnings(step) {
  for (const status of ["wrong", "superseded", "disputed"]) {
    await step(`an artifact is ${status}`, async () => {
      const value = { _artifact: { title: "Doubt", body: { markdown: "Words" } } };
      await store(`reports/${status}`, { value, kind: "observed", status });
      await load(`/w/reports/${status}`);
      // It stands above the words, for whoever only reads too.
      const line = await until("its status at the top", () => all('#main [role="note"]').find((it) => it.textContent.startsWith(`Its writer marked this as ${status}.`)));
      is("above the text", line.compareDocumentPosition(one("#doc")) & 4);
    });
  }
}

async function facts(step) {
  const propose = (key, value, saw = null) => ({ key, saw, set: { value, kind: "observed", status: "proposed" } });
  /** The quiet line about values that nobody decided on. */
  const line = () => saying("Nobody approved");
  await step("a value that waits stands in Today while someone looks", async () => {
    await load("/today");
    await until("the page", () => text().includes("Nothing waits for you"));
    is("nothing waits", !line());
    await as("agents/writer", "/v1/team/push", { facts: [propose("prices/north", "4,200 euros")] });
    await until("the value", () => named("North", one("#main")));
  });
  await step("one press opens it, and after a decision it waits no more", async () => {
    named("North", one("#main")).click();
    await until("the value", () => text(".thing-value") === "4,200 euros");
    await click("Yes");
    await until("approved", () => belowTitle().includes("You said yes"));
    await load("/today");
    await until("the page", () => text().includes("Nothing waits for you"));
    await pause(700);
    is("nothing waits", !line());
  });
  await step("many values are one line after the rest, and it opens to them", async () => {
    // Pages that nobody waits for. They must not push the values out of sight.
    const old = { _artifact: { title: "Old", body: { markdown: "Words" } } };
    const names = Array.from({ length: 400 }, (_, at) => `old/r${at}`);
    await as("people/cy", "/v1/store/commit", {
      writes: names.map((key) => ({ key, fact: { value: old, kind: "observed", status: "superseded" } })),
      expected: names.map((key) => ({ key, version: null })),
    });
    const [task] = await assign([{ ...work("Report"), needs_yes: true }]);
    await push("agents/writer", [document_("reports/north", null, "Words", "The report")], { held: await claim(task), done: true });
    await as("agents/writer", "/v1/team/push", { facts: Array.from({ length: 12 }, (_, at) => propose(`rents/r${at}`, at)) });
    await load("/today");
    const row = await until("one line", () => named("Nobody approved 12 values yet"));
    is("the report stands first, and it alone is counted", text().includes("1 thing waits for you") && lines(region("What waits for you"))[0].textContent.includes("The report"));
    is("after it", lines(region("What waits for you"))[0].compareDocumentPosition(row) & view.Node.DOCUMENT_POSITION_FOLLOWING);
    row.click();
    await until("all of them", () => lines(region("Nobody approved 12 values yet")).length === 12);
  });
}

async function texts(step) {
  // The words that a program reads at the address that is open.
  const read = async ({ pathname, search } = page.location) => {
    const answer = await fetch(`${pathname}${search}${search ? "&" : "?"}as=text`);
    is(`the text of ${pathname}`, answer.ok && answer.headers.get("content-type").startsWith("text/plain"));
    return answer.text();
  };
  const line = (text, ...words) => text.split("\n").some((one) => words.every((word) => one.includes(word)));
  const bare = (link) => decodeURIComponent(link.getAttribute("href"));
  const part = (row, name) => row.querySelector(name).textContent;
  const report = "reports/north";
  await step("every task on the board has the same state in the text", async () => {
    const tasks = await assign([work("North"), work("South"), work("Join", ["north", "south"]), work("Asks"), work("Done"), work("Gone"), work("Held")]);
    await as("agents/writer", "/v1/team/ask", { held: await claim(tasks[3]), question: "Which year?" });
    await push("agents/writer", [document_(report, null, "One", "The report")], { held: await claim(tasks[4]), done: true });
    await as("people/cy", "/v1/team/answer", { task: tasks[5], saw: 1, text: "No need", drop: true });
    await claim(tasks[6]);
    // A program reads all tasks at the first address, where a person gets Today.
    const words = await read({ pathname: "/", search: "" });
    const named_ = { "To do": ["Ready", "Blocked"], "In work": ["In work"], "Waits for an answer": ["Waits for a person"], "Waits for a yes": ["Done"], Done: ["Done"], Dropped: ["Dropped"] };
    await load("/tasks");
    const rows = await until("the tasks", () => tasks_().length === 7 && tasks_());
    const state = (row) => Object.keys(named_).find((name) => inOrder("button", row).some((it) => it.textContent.trim() === name));
    is("five states", new Set(rows.map(state)).size === 5);
    for (const row of rows) is(row.textContent, named_[state(row)].some((name) => line(words, bare(row.querySelector("a")), `| ${name} |`, `"${row.querySelector("b").textContent}"`)));
  });
  await step("a task has the same state, people and links", async () => {
    await load(new URL(tasks_().map((row) => row.querySelector("a")).find((it) => it.textContent === "Done").href).pathname);
    await until("the task", () => text("h1") === "Done" && page.location.pathname.startsWith("/t/"));
    const words = await read();
    is("the state", line(words, "state:", valueOf("Status")));
    is("who and what", ["agents/writer", "people/cy", report].every((name) => words.includes(name)) && ["writer", "Cy"].every((name) => text().includes(name)) && one(`#main a[href$="/w/${report}?v=1"]`));
    // The text names what each step left, and the page what someone did.
    const names = { "started it": "Open", "took it": "Claimed", "finished it": "Done" };
    const steps = lines(region("What happened"));
    is("three steps", steps.length === 3);
    steps.forEach((it, at) => {
      const [did, name] = Object.entries(names)[at];
      is(`${it.textContent}: ${name}`, it.textContent.includes(did) && line(words, `| ${name} |`));
    });
  });
  await step("a page has the same state for a person and in the text", async () => {
    await push("agents/writer", [document_("reports/good", null, "Good", "A good one"), document_("reports/bad", null, "Bad", "A bad one"), document_("reports/again", null, "First", "One more")]);
    for (const [key, act] of [["reports/good", "approve"], ["reports/bad", "refuse"], ["reports/again", "approve"]]) await as("people/cy", "/v1/team/review", { key, saw: 1, act, text: "So" });
    await push("agents/writer", [document_("reports/again", 1, "Second", "One more")]);
    for (const [key, body, state, says] of [["good", "Good", "Approved", "Approved by Cy"], ["bad", "Bad", "Refused", "said no"], ["again", "Second", "Waiting for a person's decision", "after Cy approved it"]]) {
      await load(`/pages/reports/${key}`);
      const words = await read();
      is(`${key} in the text`, line(words, "state:", state) && line(words, body));
      // Its text and what was said about it come a moment after the page.
      await until(`${key} on the page, with “${says}”`, () => text().includes(body) && text().includes(says));
    }
  });
  await step("the agents and what they work on are the same", async () => {
    await push("agents/writer", [document_("agents/writer", null, "I write", "The writer")]);
    await as("people/cy", "/v1/team/review", { key: "agents/writer", saw: 1, act: "approve", text: "" });
    await push("agents/writer", [document_("agents/writer", 1, "I write well", "The writer")]);
    await load("/agents");
    const words = await read();
    const card = (await until("the agent", () => holder("agents/writer"))).textContent;
    for (const state of ["Version 1 is approved", "Version 2 waits for a person"]) is(state, card.includes(state) && line(words, "/w/agents/writer ", state.replace("V", "v")));
    is("its key", card.includes("made by hand") && line(words, "/w/agents/writer ", "made by hand"));
    await as("people/ana", "/v1/login/agent", { as: "agents/new" });
    await load("/agents");
    is("its owner", (await until("the new one", () => holder("agents/new"))).textContent.includes("You look after it") && line(await read(), "agents/new ", "owner people/ana"));
    is("its work", card.includes("Works on 1 task") && card.includes("Held") && line(words, "/w/agents/writer ", "works on 1 task") && line(words, "/t/", '"Held"', "agents/writer"));
  });
  await step("the activity names the same things in the same order", async () => {
    await load("/activity");
    const lines = (await read()).split("\n").filter((one) => one.startsWith("20"));
    const rows = await until("the rows", () => all('[aria-label="What changed"] > li').length && all('[aria-label="What changed"] > li'));
    is("as many", rows.length === lines.length && rows.length > 10);
    rows.forEach((row, at) => is(row.textContent, lines[at].includes(bare(row.querySelector("a")).split("?")[0]) && says(lines[at], `x/${row.querySelector("b").textContent.toLowerCase()}`)));
  });
}

/** A bundle with one script, and a file sent for each of its two files. */
const toml = (more = "") => `name = "sales"\nversion = "0.1.0"\nprotocol = 1\n\n[tools.lines]\nabout = "Best month ${EVIL.replaceAll('"', '\\"')}"\nrun = ["python3", "lines.py"]\nreads = ["shop/orders"]\n${more}`;
const sales = "shop/plugins/sales";
const hashOf = async (bytes) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map((one) => one.toString(16).padStart(2, "0")).join("");
const file = async (text) => {
  const bytes = new TextEncoder().encode(text);
  const sha256 = await hashOf(bytes);
  const sent = await fetch(`/walk/as/agents/writer/v1/files/${sha256}`, { method: "PUT", body: bytes });
  if (!sent.ok) throw new Error(await sent.text());
  return { sha256, size: bytes.length };
};
const hand = async (saw, script, more) => push("agents/writer", [{ key: sales, saw, artifact: { _artifact: { title: "Sales", body: { folder: { "plugin.toml": await file(toml(more)), "lines.py": await file(script) } } } } }]);

async function plugins(step) {
  const trigger = '\n[triggers.moved]\non = "changed"\nscope = "shop/orders"\nask = "lines"\nquestion = "What changed?"\n';
  const says = (...words) => words.every((word) => text("[role=dialog]").includes(word));
  /** Its page in the settings. */
  const card = async () => {
    await load("/plugins");
    (await until("the card", () => all("[role=dialog] button").find((it) => it.textContent.startsWith("Sales")))).click();
    await until("its page", () => named("All plugins"));
  };
  const file_ = (path) => all("#main details").find((it) => it.querySelector("summary").textContent.startsWith(path));

  await step("a new bundle waits, with what it does", async () => {
    await hand(null, "print('old')\nprint('same')\n", trigger);
    await load("/plugins");
    await until("the card", () => says("Sales", "Best month", "Waits for a yes"));
    is("what it says is text", says("onerror") && !ran);
    await card();
    is("nothing answers, and what it reads", says("A version waits for a yes", "Orders", "It answered 0 questions", "No computer yet"));
  });
  await step("a person reads its files, and says yes there", async () => {
    named("Read it and decide").click();
    await until("the script", () => file_("lines.py")?.textContent.includes("print('old')"));
    // The yes is open only when all files stand there.
    await until("a yes", () => named("Yes") && !named("Yes").disabled);
    await click("Yes");
    await until("approved", () => belowTitle().includes("You said yes"));
    await card();
    is("the way to run it", says(`factkeep runner allow ${sales}`));
    is("the trigger", says("Asks by itself", "When something changes in Shop / Orders", "0 of 100 times today"));
  });
  await step("a question shows how it ended", async () => {
    const { task } = await as("agents/writer", "/v1/team/query", { tool: `${sales}/lines`, question: "What sold best?" });
    await until("open", () => says("What sold best?", "Open"));
    const { line } = await as("people/cy", "/v1/team/task", { task });
    await as("people/cy", "/v1/team/answer", { task, saw: line.version, text: "Not needed", drop: true });
    await until("ended", () => says("Failed", "Not needed", "1 failed"));
  });
  await step("a newer version shows what changed", async () => {
    await hand(1, "print('new')\nprint('same')\n", trigger);
    await until("it waits, and the first still answers", () => says("A version waits for a yes"));
    await load(`/w/${sales}?v=2&since=1`);
    const script = await until("the script", () => file_("lines.py")?.textContent.includes("print('new')") && file_("lines.py"));
    is("only that file changed", script.querySelector("summary").textContent.includes("changed") && !file_("plugin.toml").querySelector("summary").textContent.includes("changed"));
    is("marked", script.querySelector("ins")?.textContent.includes("new") && script.querySelector("del")?.textContent.includes("old"));
    await push("agents/writer", [document_("reports/other", null, "x", "Other")]);
    await pause(800);
    is("still open", file_("lines.py").open && file_("lines.py").textContent.includes("same"));
  });
  await step("a person refuses it with words, and the approved one stays", async () => {
    await click("No");
    type(await until("the box", () => all("input").find((it) => it.getAttribute("aria-label") === "What is wrong?")), "Say which month");
    await click("Say no");
    await until("refused", () => text().includes("Say which month") && !named("No", region("Your yes")));
    await card();
    is("the first stays", says("See its files", "Asks by itself"));
    is("nothing ran", !ran);
  });
  await step("a trigger that failed five times says why, and a person starts it again", async () => {
    // The files of version 1, as a runner names them.
    const files = Object.fromEntries(await Promise.all([["lines.py", "print('old')\nprint('same')\n"], ["plugin.toml", toml(trigger)]].map(async ([name, text]) => { const { sha256, size } = await file(text); return [name, [sha256, size]]; })));
    const bundles = { [sales]: await hashOf(new TextEncoder().encode(JSON.stringify(files))) };
    const fire = () => as("agents/writer", "/v1/team/trigger", { bundles });
    for (let month = 1; month <= 5; month++) await store(`shop/orders/2026-0${month}`, { value: month, kind: "observed", status: "supported" });
    for (const task of (await fire()).asked) {
      const { line } = await as("people/cy", "/v1/team/task", { task });
      await as("people/cy", "/v1/team/answer", { task, saw: line.version, text: "No table came", drop: true });
    }
    await store("shop/orders/2026-06", { value: 6, kind: "observed", status: "supported" });
    is("it asks no more", (await fire()).asked.length === 0);
    await until("why", () => says("Stopped asking by itself", "5 questions failed", "No table came", "5 of 100 times today"));
    await click("Start it again");
    await until("it goes on", () => says("Asks by itself") && !says("Stopped"));
  });
}

async function tips(step) {
  const ask = "prices/tips/ask-first";
  const learn = (key, saw, what) => push("agents/writer", [{ key, saw, artifact: { _tip: { title: `About ${key}`, when: "Two bills differ", do: what, why: EVIL, not_when: "There is one bill", ends_if: "They agree" } } }]);
  const card = (key) => one(`article[aria-label="About ${key}"]`);
  const no = async (key, version, words) => {
    const button = `Say no to version ${version} of About ${key}`;
    await click(button);
    type(await until("the box", () => card(key).querySelector("textarea")), words);
    await click(button);
  };
  const says = (key, words) => card(key)?.textContent.includes(words);
  const rows = () => lines(region("Is this still right?"));
  const row = (name) => rows().find((it) => it.textContent.startsWith(name));
  /** The part of a page that says why it is in doubt. */
  const doubt = () => region("In doubt");
  const use = async (login, title, key, inputs = []) => {
    const [task] = await assign([{ name: "t", title, goal: "x", scope: "prices", inputs }]);
    const { held } = await with_(login, "/v1/team/claim", { task });
    await with_(login, "/v1/team/push", { held, done: true, note: "x", used: [{ key: ask, version: 1 }], artifacts: [document_(key, null, "Words", title)] });
  };
  const judge = (key, saw, act) => as("people/cy", "/v1/team/review", { key, saw, act, text: "So" });

  await step("the page shows the tips of one scope", async () => {
    await learn(ask, null, "Ask which one counts");
    await learn("prices-old/tips/no", null, "Elsewhere");
    await learn("tips/all", null, "Everywhere");
    await load(`/w/${ask}`);
    await until("its words, and not as code", () => ["Two bills differ", "Ask which one counts", "They agree"].every((words) => text().includes(words)) && !text().includes("_tip"));
    is("the way to the others", named("Tips").getAttribute("href") === "/tips?scope=prices");
    await load("/tips");
    await until("three", () => all("article").length === 3);
    is("all its words", ["Two bills differ", "Ask which one counts", "onerror", "There is one bill", "They agree"].every((words) => says(ask, words)));
    is("who gets it", says(ask, "Only its writer gets it") && says(ask, "only writer gets it"));
    is("no record yet", says(ask, "Nobody has judged a result with it yet"));
    frame.focus();
    await click("Everywhere. Choose a place");
    const places = await until("the places", () => all("[role=menuitem]").length && all("[role=menuitem]").map((it) => it.textContent.replace(", chosen", "")));
    is(`the choices: ${places}`, ["Everywhere", "Prices", "Prices old"].every((words, at) => places[at]?.startsWith(words)) && places.length === 3);
    await press("Escape");
    await until("the menu is closed", () => !one("[role=menuitem]"));
    await choose("Everywhere. Choose a place", "Prices");
    await until("one", () => all("article").length === 1 && card(ask));
    is("the address", page.location.search === "?scope=prices");
    await load("/tips?scope=prices");
    is("a shared address", all("article").length === 1 && named("Prices. Choose a place"));
    is("nothing ran", !ran);
  });
  await step("a person approves what they read, and sees who used it", async () => {
    await click(`Say yes to version 1 of About ${ask}`);
    await until("approved", () => says(ask, "Every agent gets it"));
    const { key, secret } = await as("people/ana", "/v1/login/agent", { as: "agents/scout" });
    const scout = { ...key, secret };
    await use(scout, "May", "prices/may");
    await use(scout, "June", "prices/june");
    await use(scout, "March", "prices/march");
    await store("prices/base", { value: 1, kind: "observed", status: "supported" });
    await use(scout, "April", "prices/april", [{ key: "prices/base" }]);
    await judge("prices/may", 1, "approve");
    await until("the record", () => says(ask, "It helped in 1 of 1 judged task."));
    is("who used it", says(ask, "scout in 4 tasks") && says(ask, "looked after by you"));
  });
  await step("a better version waits, and the approved one stays when it is refused", async () => {
    await learn(ask, 1, "Ask twice");
    await until("both", () => says(ask, "Ask which one counts") && says(ask, "Ask twice") && says(ask, "Newer words wait for your yes"));
    const button = `Say no to version 2 of About ${ask}`;
    const box = () => card(ask).querySelector("textarea");
    await click(button);
    await until("the box", box);
    await click(button);
    await until("it needs words", () => news().includes("Say what is wrong"));
    type(box(), "Once is enough");
    // Someone else changes something meanwhile. The words stay.
    await learn("prices/tips/other", null, "Something else");
    await until("the news", () => card("prices/tips/other"));
    is("the words stay", box().value === "Once is enough");
    await click(button);
    await until("gone", () => !says(ask, "Ask twice"));
    is("what was missing is no news any more", !news().includes("Say what is wrong"));
    is("what waits comes first", all("article").at(-1) === card(ask));
    is("the first stays", says(ask, "Every agent gets it") && says(ask, "Ask which one counts"));
  });
  await step("a person ends a tip, and the page says why", async () => {
    await push("agents/writer", [document_("prices/june", 1, "Better words", "June")]);
    await no(ask, 1, "The older bill was right");
    await until("nobody", () => says(ask, "Nobody gets it") && says(ask, "A person refused version"));
    const other = "prices/tips/other";
    await click(`Say yes to version 1 of About ${other}`);
    await until("approved", () => says(other, "Every agent gets it"));
    await no(other, 1, "No");
    await until("nobody gets that one", () => says(other, "Nobody gets it") && says(other, "A person refused version 1"));
    await click(`Say yes to version 1 of About ${other}`);
    await until("it is back", () => says(other, "Every agent gets it"));
  });
  await step("a result in doubt waits in Today, and a person says that it still holds", async () => {
    await as("people/cy", "/v1/store/commit", { writes: [{ key: "prices/base", fact: { value: 2, kind: "observed", status: "supported" } }], expected: [{ key: "prices/base", version: 1 }] });
    await load("/today");
    await until("they wait", () => rows().length === 4 && ["May", "June", "March", "April"].every(row));
    is("each names the tip", rows().every((it) => it.textContent.includes("which a person refused later") && it.textContent.includes("In doubt")));
    row("May").querySelector("a").click();
    await until("why", () => doubt()?.textContent.includes("a person refused that tip"));
    is("it was approved", belowTitle().includes("Approved by Cy"));
    named(`It still holds to version 1 of May`).click();
    await until("no doubt", () => text("h1") === "May" && !doubt());
    is("still approved", belowTitle().includes("Approved by"));
    await load("/today");
    await until("only the others wait", () => rows().length === 3 && !row("May"));
  });
  await step("a result in doubt whose source moved can only be refused", async () => {
    await load("/w/prices/april?v=1");
    await until("why", () => doubt()?.textContent.includes("you can only say no"));
    is("no way to keep it", !named("It still holds to version 1 of April"));
    const no_ = "Say no to version 1 of April";
    await click(no_);
    await click(no_);
    await until("it needs words", () => news().includes("Say what is wrong"));
    type(doubt().querySelector("textarea"), "It used the old price");
    await click(no_);
    await until("no doubt", () => text("h1") === "April" && !doubt());
  });
  await step("the usual decision settles a doubt too", async () => {
    await load("/w/prices/march");
    await until("in doubt", doubt);
    await click("Approve");
    // It rests on another page, so the button says first what a yes covers.
    await click("Yes, take it");
    await until("no doubt", () => belowTitle().includes("Approved by Ana") && !doubt());
  });
  await step("an older version in doubt can be refused, and the newer one stays", async () => {
    await load("/w/prices/june");
    await pause(700);
    is("only the older one is in doubt", text("h1") === "June" && !doubt());
    await load("/today");
    (await until("it waits", () => row("June"))).querySelector("a").click();
    await until("why", doubt);
    const no_ = "Say no to version 1 of June";
    await click(no_);
    type(await until("the box", () => doubt().querySelector("textarea")), "The wrong bill");
    await click(no_);
    await until("no doubt", () => text("h1") === "June" && !doubt());
    await load("/w/prices/june");
    await until("the newer one waits as before", () => text().includes("Better words") && belowTitle().includes("Nobody has approved it yet"));
    await load("/today");
    await until("Today", () => text("h1").startsWith("Good ") && text().includes("Your agents learned something"));
    is("a tip is no value that waits", !text().includes("Nobody approved"));
    is("no doubt is left", !rows().length);
  });
  await step("who may not approve reads all of it and decides nothing", async () => {
    await learn(ask, 2, "Ask three times");
    await set({ who: "people/bo" });
    await load("/tips");
    is("the words", says(ask, "Ask three times") && says(ask, "Only its writer gets it"));
    is("no buttons", !all("article button").length);
  });
  await step("the text says the same", async () => {
    await load("/tips");
    const answer = await (await fetch("/tips?as=text")).text();
    for (const it of all("article")) {
      const name = it.getAttribute("aria-label").replace("About ", "");
      const gets = ["Every agent gets it", "Only its writer gets it", "Nobody gets it"].find((words) => it.textContent.includes(words));
      is(name, gets && answer.split("\n").some((line) => line.startsWith(`/w/${name}?v=`) && line.includes(gets)));
    }
  });
}

async function scopes(step) {
  const within = (title, scope) => ({ ...work(title), ...(scope ? { scope } : {}) });
  const rules = (key, saw, markdown) => push("people/cy", [document_(key, saw, markdown)]);
  const approve = (key, saw) => as("people/cy", "/v1/team/review", { key, saw, act: "approve", text: "" });
  const rows = tasks_;
  const applied = () => inOrder("li", all("#main dt").find((it) => it.textContent.trim() === "Rules")?.nextElementSibling);
  let above, inside, old, free;

  await step("the tasks show one scope with all below it", async () => {
    [above, inside, old, free] = await assign([within("Above", "prices"), within("Inside", "prices/energy"), within("Old", "prices-old"), within("Free")]);
    await load("/tasks");
    const row = (title) => rows().find((it) => it.textContent.includes(title)).textContent;
    is("each says its scope", row("Above").includes("Prices,") && row("Inside").includes("Energy,") && row("Old").includes("Prices old,"));
    is("one has none", !/Prices|Energy/.test(row("Free")));
    is("the choices", (await filters("May write in")).join() === "Prices,Prices old,Prices / Energy");
    await choose("Filter", "Prices");
    await until("the address", () => page.location.search === "?scope=prices");
    await until("only two", () => rows().length === 2 && ["Above", "Inside"].every((title) => rows().some((it) => it.textContent.includes(title))));
    is("the count", howMany() === 2);
    await choose("Filter", "Ready (");
    await until("both in the address", () => ["state=ready", "scope=prices"].every((part) => page.location.search.includes(part)));
  });
  await step("the choice holds when more tasks load and when new ones come", async () => {
    await assign(Array.from({ length: 60 }, (_, at) => within(`p${at}`, "prices")).concat(Array.from({ length: 60 }, (_, at) => within(`o${at}`, "prices-old"))));
    await load("/tasks?scope=prices");
    is("a shared address", named("Only in Prices. Take this away") && howMany() === 62);
    if (rows().length < 62) await click("Show more");
    await until("all of them", () => rows().length === 62);
    is("none from elsewhere", rows().every((it) => /(Prices|Energy),/.test(it.textContent)));
    await load("/tasks?scope=prices/energy");
    await assign([within("Elsewhere", "prices-old"), within("Newest", "prices/energy")]);
    await until("the new one", () => rows().some((it) => it.textContent.includes("Newest")));
    is("only that", rows().length === 2 && !rows().some((it) => it.textContent.includes("Elsewhere")));
  });
  await step("a task that nobody claimed says that the claim fixes the pages", async () => {
    await claim(above);
    await load(addressOf(above));
    is("claimed before there was a page", text().includes("No page said how work is done there") && !applied().length);
    await rules("how-we-work", null, "Name the source");
    await approve("how-we-work", 1);
    await load(addressOf(inside));
    is("the scope", valueOf(PLACE) === "Prices / Energy");
    is("not fixed", text().includes("Whoever takes it gets the pages") && !applied().length);
    await load(addressOf(free));
    is("without a scope nothing is said", !valueOf(PLACE) && !valueOf("Rules") && !text().includes("gets the pages"));
  });
  await step("the scope of a task leads to its tasks", async () => {
    await load(addressOf(inside));
    named("Prices / Energy").click();
    await until("its tasks", () => page.location.search === "?scope=prices%2Fenergy" && rows().length === 2);
  });
  await step("a claimed task names the pages, and how they stood then", async () => {
    await rules("prices/how-we-work", null, "Prices are in EUR");
    await claim(inside);
    await rules("how-we-work", 1, "Another rule");
    await approve("how-we-work", 2);
    await approve("prices/how-we-work", 1);
    await load(addressOf(inside));
    const shown = applied().map((it) => [it.querySelector("a").getAttribute("href"), it.textContent]);
    is(`both in order: ${JSON.stringify(shown)}`, shown.length === 2 && shown[0][0] === "/w/how-we-work?v=1" && shown[1][0] === "/w/prices/how-we-work?v=1");
    is("the first was approved", shown[0][1].endsWith(" approved when it was taken") && !shown[0][1].includes("not approved"));
    is("the second was not", shown[1][1].endsWith(" not approved when it was taken"));
    applied()[1].querySelector("a").click();
    await until("the version", () => page.location.pathname.endsWith("/prices/how-we-work") && text().includes("Prices are in EUR"));
  });
  await step("a task that is asked for again keeps its scope", async () => {
    await as("people/cy", "/v1/team/answer", { task: old, saw: 1, text: "Later", drop: true });
    await load(addressOf(old));
    named("Ask for it again").click();
    await until("the line, with the words of before", () => workLine()?.value === "Old");
    const again = await sendAgain("Old, once more");
    is("another task", again !== addressOf(old));
    await until("the new task with its scope", () => text("h1") === "Old, once more" && valueOf(PLACE) === "Prices old");
    // The next one does not remember it. The way there stays in the app, because a new visit forgets everything.
    await click("Tasks");
    await newTask("writer");
    is("an empty title", one("#title").value === "" || one("#title").value === "Untitled");
    await giveWork("Mine");
    const mine = (await as("people/cy", "/v1/team/board", {})).lines.find((it) => it.title === "Mine");
    is("no scope", mine && !mine.scope);
  });
  await step("a task that is refused keeps the words", async () => {
    await load("/tasks");
    await newTask("writer");
    const before = (await as("people/cy", "/v1/team/board", {})).total;
    // What the server says no to is told where the words are.
    const ask = view.fetch;
    view.fetch = async (to, how) => (String(to).endsWith("/v1/do/task.give") ? new view.Response(JSON.stringify({ code: "invalid", message: "The space takes no tasks now." }), { status: 400, headers: { "Content-Type": "application/json" } }) : ask.call(view, to, how));
    await handOver("Long words");
    await until("told", () => news().includes("The space takes no tasks now."));
    is("the words, and nobody has them", one("#title").value === "Long words" && workRows().textContent.includes("Not handed over"));
    view.fetch = ask;
    await giveWork("Long words");
    is("it is the same task", (await as("people/cy", "/v1/team/board", {})).total === before);
  });
}

async function logins(step) {
  const login = ({ key, secret }) => ({ ...key, secret });
  const computer = async (who, name) => login(await as(who, "/v1/login/computer", name ? { computer: name } : {}));
  const agent = async (from, name) => login(await with_(from, "/v1/login/agent", { as: name }));
  const works = (login) => with_(login, "/v1/me").then(() => true, () => false);
  const yours = () => one('[aria-label="Your computers and agents"]');
  const about = (words) => [...yours().querySelectorAll(":scope > ul > li")].find((card) => card.textContent.includes(words));
  const inside = (card, words) => [...card.querySelectorAll("button")].find((it) => it.textContent === words || it.getAttribute("aria-label") === words);
  const card = (name) => holder(name)?.textContent ?? "";
  const computers = () => yours().querySelectorAll(":scope > ul > li").length;
  const asked = () => one("[role=dialog]")?.textContent;
  const described = (key) => push("agents/writer", [document_(key, null, "I am one", "One of them")]);
  let laptop, desk, helper, reader, onDesk, direct, others;

  await set({ who: "people/di" });
  await step("without a login the page says so", async () => {
    await load("/agents");
    is("nothing yet", yours().textContent.includes("No computer") && !yours().querySelector("button"));
  });
  await step("each agent names its owner, or that its key was made by hand", async () => {
    [laptop, desk, others] = [await computer("people/di", EVIL), await computer("people/di"), await computer("people/cy", "of someone else")];
    [helper, reader, onDesk] = [await agent(laptop, "agents/helper"), await agent(laptop, "agents/reader"), await agent(desk, "agents/helper")];
    direct = login(await as("people/di", "/v1/login/agent", { as: "agents/direct" }));
    others = [others, await agent(others, "agents/foreign")];
    await described("agents/writer");
    await described("agents/nobody");
    await load("/agents");
    is("the own one", (await until("the agents", () => card("agents/helper"))).includes("You look after it"));
    is("of someone else", card("agents/foreign").includes("Cy looks after it"));
    is("by hand", card("agents/writer").includes("made by hand"));
    is("no key at all", card("agents/nobody") && !/by hand|look/i.test(card("agents/nobody")));
  });
  await step("a person sees their own computers, and what runs on them", async () => {
    is("two and the direct one", computers() === 3);
    is("words stay words", about("evil").textContent.includes("<img src=x") && !yours().querySelector("img") && !ran);
    is("one without a name has its date", about("without a name").querySelector("time").dateTime === desk.made_at);
    is("its agents", ["helper", "reader"].every((name) => about("evil").textContent.includes(name)) && !about("evil").textContent.includes("direct"));
    is("no one else's", !yours().textContent.includes("foreign") && !yours().textContent.includes("someone else"));
    is("no key to see", !page.documentElement.outerHTML.includes("fk_") && !named("Make a key") && !text().includes(others[0].id));
  });
  await step("the page names every agent before the person confirms, also a new one", async () => {
    // It logs in while the page is open, and the page has not heard of it.
    const late = await agent(laptop, "agents/late");
    is("not there yet", !yours().textContent.includes("late"));
    const early = tooEarly("late");
    inside(about("evil"), "End it").click();
    await until("all three", () => ["helper", "reader", "late"].every((name) => asked().includes(name)) && !named("End it", one("[role=dialog]")).disabled);
    is("nobody could confirm before", !early());
    is("not the other computer's", !asked().includes("direct"));
    await onSafe();
    is("nothing ended", await works(laptop) && await works(late));
    await click("Keep it");
    await until("closed", () => !one("[role=dialog]"));
    is("still nothing", await works(laptop));
  });
  await step("one computer ends with its agents, and the other goes on", async () => {
    inside(about("evil"), "End it").click();
    await endIt();
    await until("gone", () => computers() === 2 && !about("evil"));
    is("ended", !await works(laptop) && !await works(helper) && !await works(reader));
    is("the others go on", await works(desk) && await works(onDesk) && await works(direct) && await works(others[0]) && await works(others[1]));
    is("the list of agents follows", !card("agents/reader") && card("agents/helper").includes("You look after it"));
  });
  await step("one agent ends alone", async () => {
    inside(about("direct"), "End it").click();
    is("named", (await until("asked", asked)).includes("direct"));
    await endIt();
    await until("gone", () => computers() === 1);
    is("only it", !await works(direct) && await works(desk) && await works(onDesk));
  });
  await step("what ended meanwhile is told, and no failure", async () => {
    inside(about("helper"), "End the login of helper").click();
    await until("asked", () => one("[role=dialog]") && !named("End it", one("[role=dialog]")).disabled);
    const { logins: [{ agents: [{ id }] }] } = await (await fetch("/api/logins")).json();
    is("ended elsewhere", (await fetch("/api/logins/end", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id }) })).ok);
    named("End it", one("[role=dialog]")).click();
    await until("told", () => news().includes("ended already"));
    await until("gone", () => !yours().textContent.includes("helper") && !one("[role=dialog]"));
  });
  await step("what is not theirs is refused, and tells nothing", async () => {
    const end = async (id) => {
      const answer = await fetch("/api/logins/end", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id }) });
      return `${answer.status} ${await answer.text()}`;
    };
    const unknown = await end("nothing");
    is("not found", unknown.startsWith("404"));
    for (const { id } of others) is("the same words", await end(id) === unknown);
    is("both go on", await works(others[0]) && await works(others[1]));
  });
  await step("who may only read sees and ends their own", async () => {
    const own = await computer("people/bo", "Old one");
    await set({ who: "people/bo" });
    await load("/agents");
    inside(about("Old one"), "End it").click();
    await endIt();
    await until("gone", () => yours().textContent.includes("No computer"));
    is("ended", !await works(own));
  });
  await step("who may manage reads what ends with a key", async () => {
    await agent(desk, "agents/helper");
    await set({ who: "people/ana" });
    await load("/agents");
    const people = () => holder("people/di");
    await until("what each is", () => people()?.textContent.includes("the login of") && card("agents/helper").includes("logged in"));
    await agent(desk, "agents/later");
    const early = tooEarly("later");
    inside(people(), `End the key ${desk.id}`).click();
    await until("what goes with it", () => asked().includes("helper") && asked().includes("later") && !asked().includes("foreign"));
    is("nobody could confirm before", !early());
    await endIt();
    await until("ended", async () => !await works(desk));
  });
  await step("who takes a name sees whose keys for it still work, and ends them", async () => {
    const [name, foreign] = ["agents/foreign", others[1]];
    const row_ = (id) => [...whole().querySelectorAll("li")].find((it) => it.textContent.includes(id));
    const [whole, warning] = [() => holder(name), () => holder(name).querySelector('[role="note"]')];
    await load("/agents");
    await until("before, all is well", () => card(name).includes("Cy looks after it") && row_(foreign.id) && !warning());
    const own = login(await as("people/ana", "/v1/login/agent", { as: name }));
    await load("/agents");
    await until("the new owner", () => card(name).includes("You look after it") && warning());
    is("a warning", /1 key from before .*still works/.test(warning().textContent));
    is("and it does", await works(foreign));
    is("whose key each is", row_(foreign.id).textContent.includes("through Cy") && row_(own.id).textContent.includes("through Ana"));
    inside(whole(), `End the key ${foreign.id}`).click();
    await endIt();
    await until("no warning", () => whole() && !warning());
    is("only the old one ended", !await works(foreign) && await works(own));
  });
  await step("a key made by hand is no less a key from before", async () => {
    await as("people/ana", "/v1/login/agent", { as: "agents/writer" });
    await load("/agents");
    const warned = await until("a warning", () => holder("agents/writer").querySelector('[role="note"]') && holder("agents/writer"));
    is("what it says", /1 key from before .*still works/.test(warned.querySelector('[role="note"]').textContent) && warned.textContent.includes("made by hand"));
  });
}

async function away(step) {
  const [, south, join] = await assign([work("North"), work("South"), work("Join", ["north", "south"])]);
  await step("the server is away, and the page says so", async () => {
    await load(addressOf(join));
    // The page must already wait for news.
    await pause(300);
    await set({ away: true });
    named("Drop this task").click();
    type(await until("the box", () => one("textarea")), "kept words");
    named("Drop the task").click();
    await until("said at once", () => news().includes("does not answer"));
    const { line } = await as("people/cy", "/v1/team/task", { task: south });
    await as("people/cy", "/v1/team/answer", { task: south, saw: line.version, text: "Not needed", drop: true });
    await until("said without an act", () => news().includes("tries again by itself"), 70000);
  });
  await step("it goes on by itself and shows what changed", async () => {
    await set({ away: false });
    await until("caught up", () => one('#main a[aria-label="South, writer, Dropped"]'), 30000);
    await until("no word of it any more", () => !news().includes("tries again"));
    is("the words", one("textarea").value === "kept words");
  });
}

async function restarted(step) {
  const [task] = await assign([work("North")]);
  const isOut = () => text("h1") === "You are signed out";
  await step("the server starts again while someone types", async () => {
    await load(addressOf(task));
    named("Drop this task").click();
    type(await until("the box", () => one("textarea")), "not lost");
    await tell("/restart", {});
    await until("told by itself", () => isOut() && text().includes("What you typed is still in this tab"), 70000);
    is("nothing of the space is in sight", !text().includes("North") && !one("textarea"));
    is("nothing happened", (await as("people/cy", "/v1/team/task", { task })).line.version === 1);
  });
  await step("signing in again, in another tab, brings the page and the words back", async () => {
    const link = named("Sign in, in a new tab");
    is("another tab", link.target === "_blank" && link.pathname === "/sign-in" && page.location.pathname === addressOf(task));
    await set({ who: "people/ana" });
    view.dispatchEvent(new view.Event("focus"));
    page.dispatchEvent(new view.Event("visibilitychange"));
    await until("the page", () => text("h1") === "North" && one("textarea"), 30000);
    is("the words", one("textarea").value === "not lost");
    named("Drop the task").click();
    await until("and they can be sent", () => text().includes("It was dropped: not lost"));
  });
}

async function many(step) {
  for (let made = 0; made < 10000; made += 200) await assign(Array.from({ length: 200 }, (_, at) => work(`t${at}`)));
  await step("the page of 10,000 tasks stands within a second", async () => {
    const begin = performance.now();
    await load("/tasks");
    await until("the first tasks", () => tasks_().length >= 50);
    const time = performance.now() - begin;
    is(`within a second, but ${Math.round(time)} ms`, time < 1000);
    is("the whole count", howMany() === 10000);
    is("the count of a state", (await filters("How far they are")).includes("Ready (10,000)"));
  });
  await step("more come while a person scrolls", async () => {
    for (const more of [100, 150, 200]) {
      // Rows can grow a little when they are drawn, so a person goes on scrolling.
      await until(`${more} tasks`, () => {
        one("#scroll").scrollTo(0, one("#scroll").scrollHeight);
        return tasks_().length >= more;
      });
    }
    is("none twice", new Set(tasks_().map((it) => it.querySelector("a").href)).size === tasks_().length);
  });
}

// ---- A narrow page and the keyboard alone ----

const PRESSED = "a[href], button, input, select, textarea, summary, [tabindex='0']";
const words = (it) => `${it.tagName.toLowerCase()} “${(it.getAttribute("aria-label") ?? it.dataset?.name ?? it.textContent).trim().slice(0, 40)}”`;

function marked(it) {
  const style = view.getComputedStyle(it);
  // Where someone writes, the cursor shows it, as in the design.
  if (it.matches("textarea, input:not([type=checkbox], [type=radio]), [contenteditable=true]") && !["transparent", "rgba(0, 0, 0, 0)"].includes(style.caretColor)) return true;
  const box = it.querySelector("rect");
  // A link that a whole line belongs to shows it around the line.
  const line = view.getComputedStyle(it, "::after");
  return (line.content !== "none" && line.outlineStyle !== "none" && parseFloat(line.outlineWidth) >= 2) || (style.outlineStyle !== "none" && parseFloat(style.outlineWidth) >= 2) || (box && parseFloat(view.getComputedStyle(box).strokeWidth) >= 3);
}

/** Goes through the whole page with Tab, and says what it could not reach or see. */
async function tabThrough(path) {
  for (const closed of all("details")) closed.open = true;
  const seen = new Set();
  const wrong = [];
  // Some pages begin in the middle, such as in the first field of a form. So go back until the keyboard leaves the page.
  frame.focus();
  for (let turn = 0; turn < 400 && document.activeElement === frame; turn++) await press("Shift+Tab");
  // A menu is closed while the keyboard is elsewhere, and opens when it comes to it. What is in one has to be reached too.
  for (const closed of all("details")) closed.open = true;
  const wanted = all(PRESSED).filter((it) => !it.disabled && it.checkVisibility({ visibilityProperty: true }));
  for (let turn = 0; turn < 400; turn++) {
    await press("Tab");
    const it = page.activeElement;
    if (document.activeElement !== frame || !it || it === page.body || seen.has(it)) break;
    seen.add(it);
    if (it.matches(".more-of > summary, .space > summary")) it.parentElement.open = true;
    const { left, right, top, bottom, width, height } = it.getBoundingClientRect();
    if (!marked(it)) wrong.push(`${words(it)} has no mark`);
    if (!width || !height) wrong.push(`${words(it)} has no size`);
    // What is wider than the page, such as a cell with a very long name, begins in sight.
    if (left < -1 || (right > view.innerWidth + 1 && width < view.innerWidth) || bottom < 0 || top > view.innerHeight) wrong.push(`${words(it)} is out of sight at ${[left, right, top, bottom].map(Math.round)}`);
    const [x, y] = [(left + right) / 2, (Math.max(top, 0) + Math.min(bottom, view.innerHeight)) / 2];
    const above = page.elementFromPoint(x, y);
    if (above && !it.contains(above) && !above.contains(it)) wrong.push(`${words(it)} is behind ${words(above)}`);
  }
  // Of several round buttons with one name, Tab reaches one, and the arrows the others.
  const reached = (it) => seen.has(it) || (it.type === "radio" && [...seen].some((other) => other.name === it.name));
  for (const it of all(PRESSED)) {
    if (!it.disabled && it.checkVisibility({ visibilityProperty: true }) && !reached(it)) wrong.push(`${words(it)} is not reached`);
  }
  // Some buttons stand twice, and one goes away when the other comes into sight.
  const twin = (it) => [...seen].some((other) => words(other) === words(it));
  for (const it of wanted) if (it.isConnected && !it.checkVisibility({ visibilityProperty: true }) && !reached(it) && !twin(it)) wrong.push(`${words(it)} was there and is not reached`);
  is(`${seen.size} reached: ${wrong.slice(0, 8).join("; ")}`, wanted.length && seen.size >= Math.min(4, wanted.length) && !wrong.length);
}

/** What stands wider than the page, or is cut without a way to see the rest. */
function cutOff() {
  const cut = all("body *").filter((it) => {
    // The way in the bar and a row at the side end in "…", as in the design. All of it is said, and the page has it.
    // One line that closes something ends so too, and a press on it shows all.
    if (!it.checkVisibility() || it.closest('svg, #bar .crumbs, #side .row, button[aria-expanded="false"]')) return false;
    const { overflowX } = view.getComputedStyle(it);
    return ["hidden", "clip"].includes(overflowX) && it.scrollWidth > it.clientWidth + 1 && it.clientWidth > 1;
  });
  return [...(page.documentElement.scrollWidth > view.innerWidth ? ["the page is too wide"] : []), ...cut.map(words)];
}

async function narrow(step) {
  const long = "a_name_that_nobody_would_choose_but_an_agent_did_".repeat(3);
  const [first, , , join] = await assign([work("North"), work("South", ["north"]), work("West", ["north"]), work("Join", ["south", "west"])]);
  const report = "reports/north";
  const held = await claim(first);
  await push("agents/writer", [document_(report, null, `# Spend\n\nOld words.\n\n${long}`, long)], { held, done: true, note: long });
  await push("agents/writer", [document_(report, 1, `# Spend\n\nNew words.\n\n| Team | Spent |\n|---|---|\n| ${long} | 2 |`, long)]);
  await push("agents/checker", [document_("agents/checker", null, "Check", "The checker")]);
  const asked = await as("agents/writer", "/v1/team/claim", {});
  await as("agents/writer", "/v1/team/ask", { held: asked.held, question: `Which money? ${long}` });
  const question = asked.held.task;

  const { secret } = await as("people/ana", "/v1/login/computer", { computer: long });
  await with_({ secret }, "/v1/login/agent", { as: "agents/helper" });

  const [placed] = await assign([{ ...work("Placed"), for: "agents/checker", scope: long }]);
  await push("people/cy", [document_("how-we-work", null, "Name the source"), document_(`${long}/how-we-work`, null, "Be brief")]);
  await as("agents/checker", "/v1/team/claim", { task: placed });
  const asks = `\n[triggers.moved]\non = "changed"\nscope = "shop/orders"\nask = "lines"\nquestion = "${long}"\n`;
  await hand(null, `print('${long}')`, asks);
  await as("people/cy", "/v1/team/review", { key: sales, saw: 1, act: "approve", text: "So" });
  await as("agents/writer", "/v1/team/query", { tool: `${sales}/lines`, question: long });
  await hand(1, `print('${long}!')`, asks);

  // A question with its answer, and one that waits, stand under a page. A draft waits for its place.
  const read = { key: report, version: 2 };
  const asks_ = (question, who) => as("people/cy", "/v1/team/ask_page", { page: read, for: who, question });
  const { question: one_ } = await asks_(long, "agents/writer");
  const answers = await as("agents/writer", "/v1/team/claim", { task: one_ });
  await as("agents/writer", "/v1/team/reply", { held: answers.held, text: `${long}\n\n| ${long} | b |\n|---|---|\n| 1 | 2 |`, rests_on: [{ key: report, version: 1 }] });
  await asks_("And now?", "agents/nobody");
  const [drafting] = await assign([{ ...work("Draft"), needs_yes: true }]);
  const draft = (await push("agents/writer", [document_(`reports/${long}`, null, long, long)], { held: await claim(drafting), done: true, note: long })).written[0].key;

  await seat("agents/buyer", null, `# Role\n\n${long}\n`, `[tools]\n${long} = "no"\n`);
  await suggest([{ path: long, to: `notes/${long}`, files: 1 }], [{ path: long, why: long }], ["key", "hidden", "ignored", "link", "too_large", "no_text", "bad_name", "other"].map((why, at) => ({ why, count: at + 1 })));
  // An approved page whose value moved, and whose property someone else changed.
  const shop = (open) => ({ _artifact: { title: long, body: { markdown: `---\n${long}: ${open}\n---\nMilk costs ${long} today.\n` }, cites: [{ at: { passage: { quote: long, before: "costs ", after: " today" } }, key: "prices/milk" }] } });
  await fact("people/di", "prices/milk", null, long);
  await fact("people/di", "shops/north", null, shop("Monday"), [{ key: "prices/milk", version: 1 }]);
  await as("people/cy", "/v1/team/review", { key: "shops/north", saw: 1, act: "approve" });
  await fact("people/di", "prices/milk", 1, `${long}${long}`);
  await push("people/di", [{ key: "shops/north", saw: 1, artifact: shop(long) }]);
  const thrown = document_(`old/${long}`, 1, long, long);
  await push("people/di", [{ ...thrown, saw: null }]);
  thrown.artifact._artifact.trashed = true;
  await push("people/di", [thrown]);
  const pages = ["/today", "/tasks", "/pages/shops/north", "/pages/shops", addressOf(placed), addressOf(join), addressOf(question), "/agents", "/tips", "/activity", "/journal", "/people", "/trust", "/trust?mandates", "/start", "/agents/buyer", "/w/agents/buyer", "/w/sys/folders/shop", `/pages/${report}`, `/w/${draft}`, `/w/${report}`, `/w/${report}?since=1&side=1`];
  for (const path of pages) {
    await step(`${path} is not cut off at 375 pixels`, async () => {
      await load(path, 375);
      const cut = cutOff();
      is(`whole: ${cut.slice(0, 8).join("; ")}`, !cut.length);
    });
    await step(`${path} is reached with Tab, and shows where the keyboard is`, () => tabThrough(path));
  }

  /** A window lies above the page, and the keyboard stays in it. */
  for (const path of ["/plugins", "/trash"]) await step(`${path} opens a window or a menu that is not cut off`, async () => {
    await load(path, 375);
    const above = await until("it", () => one("[role=dialog], [role=menu]"));
    await pause(300);
    const { left, right, top, bottom } = above.getBoundingClientRect();
    is(`it is whole: ${[left, right, top, bottom].map(Math.round)}`, left >= -1 && right <= view.innerWidth + 1 && top >= -1 && bottom <= view.innerHeight + 1);
    is(`nothing in it is cut off: ${cutOff().slice(0, 5).join("; ")}`, !cutOff().length);
    frame.focus();
    for (let turn = 0; turn < 12; turn++) {
      await press("Tab");
      is(`the keyboard stays in it, and not on ${words(page.activeElement)}`, above.contains(page.activeElement) || !one("[role=dialog]"));
    }
  });

  const go = async (name) => {
    for (let turn = 0; turn < 200; turn++) {
      await press("Tab");
      const it = page.activeElement;
      if (it.textContent.trim().startsWith(name)) return;
    }
    throw new Error(`never reached: ${name}`);
  };
  await step("a person answers a question with keys only", async () => {
    await load("/tasks?state=waiting", 375);
    frame.focus();
    await go(await until("the task that asks", () => tasks_().map((it) => it.querySelector("a").textContent.trim()).find((name) => name === "South")));
    await press("Enter");
    // It opens as its page, and the question stands there.
    await until("the question", () => text('[aria-label="Questions for you"]').includes("Which money?"));
    for (let turn = 0; !page.activeElement?.getAttribute("aria-label")?.startsWith("Answer: Which money?"); turn++) {
      is("the box is reached", turn < 60);
      await press("Tab");
    }
    await press("Y", "e", "s");
    await go("Send answer");
    await press("Enter");
    await until("open again", () => !region("Questions for you") && workRows().textContent.includes("To do"));
    is("with the words of the person", JSON.stringify(await as("agents/writer", "/v1/team/claim", { task: question })).includes("Yes"));
  });
  await step("a person approves a page with keys only", async () => {
    await load(`/w/${report}`, 375);
    await until("the page of it", () => named("Approve") && text().includes("Nobody has approved it yet"));
    frame.focus();
    await go("Approve");
    await press("Enter");
    if (await until("it asks once more", () => named("Yes, take it"), 1500).catch(() => null)) {
      await go("Yes, take it");
      await press("Enter");
    }
    await until("approved", () => belowTitle().includes("Approved by Ana"));
  });
}

/** Every page of the app is one page: white, with the same title, width and sizes, and without a box in a box. */
async function look(step) {
  const [task] = await assign([work("North"), work("South", ["north"])]);
  await push("agents/writer", [document_("notes/north", null, "Some words.\n\n".repeat(80), "North")], { held: await claim(task), done: true, note: "Written" });
  await push("people/di", [document_("notes/cover", null, "---\ncover: field\nsource: \"[[notes/north]]\"\n---\n\nAs in [[notes/north]].", "Cover"), document_("handbook/tea", null, "Warm the pot.", "Tea"), document_("agents/list", null, "Words", "List"), document_("notes/no-cover", null, "---\ncover: constructor\n---\n\nWords.", "No cover")]);
  await seat("agents/buyer", null, "# Role\n\nBuys seeds.\n", '[tools]\nshell = "no"\n');
  await push("people/di", [document_("notes/gone", null, "Old", "Gone")]);
  const gone = document_("notes/gone", 1, "Old", "Gone");
  gone.artifact._artifact.trashed = true;
  await push("people/di", [gone]);
  await suggest([{ path: "Notes", to: "notes", files: 2 }], [{ path: "Keys", why: "Keys" }], []);
  const face = () => one("#main .face, #main .pic");
  const looks = () => {
    // A short page has no bar at its side, and stands half of that bar further to the right.
    one("#scroll")?.style.setProperty("overflow-y", "scroll");
    // Where someone still writes the title, it is a box.
    const title = one("#main [data-begins]") ?? one("#main h1");
    const { fontSize, fontWeight, letterSpacing, lineHeight, color } = view.getComputedStyle(title);
    const holder = title.closest("article, .team, .home-page, .page, #page");
    // Where the words begin, and how much room they have.
    const { paddingLeft, paddingRight } = view.getComputedStyle(holder);
    const left = holder.getBoundingClientRect().left + parseFloat(paddingLeft);
    const width = holder.getBoundingClientRect().width - parseFloat(paddingLeft) - parseFloat(paddingRight);
    return { title: [fontSize, fontWeight, letterSpacing, lineHeight, color].join(" "), text: view.getComputedStyle(holder).fontSize, left, width, top: Math.round((face() ?? title).getBoundingClientRect().top), ground: view.getComputedStyle(page.body).backgroundColor };
  };
  // What a person types into or presses has a border of its own, and so does a table.
  const isBox = (it) => {
    if (!it.checkVisibility() || it.closest("svg, table, a, button, input, textarea, select, summary")) return false;
    // The approved design draws the work of a task, and each step in it, as a card.
    if (it.matches('[aria-label="The work"], [aria-label="The work"] > ol > li')) return false;
    const { borderTopWidth, borderLeftWidth, borderRightWidth, backgroundColor } = view.getComputedStyle(it);
    return [borderTopWidth, borderLeftWidth, borderRightWidth].every((wide) => parseFloat(wide) > 0) && backgroundColor !== "";
  };
  // The sizes of the design, which the owner chose.
  await step("the side, the bar, the signs and the letters have the sizes of the design", async () => {
    await load("/pages/notes/north");
    const size = (what) => { const { width, height } = one(what).getBoundingClientRect(); return `${Math.round(width)} by ${Math.round(height)}`; };
    const { fontSize, fontWeight, lineHeight } = view.getComputedStyle(one("#title"));
    const found = [Math.round(one("#side").getBoundingClientRect().width), Math.round(one("#bar").getBoundingClientRect().height), size("#main .pic"), size("#side .row .glyph"), fontSize, fontWeight, parseFloat(lineHeight).toFixed(1), view.getComputedStyle(one("#page")).fontSize].join();
    is(found, found === "256,46,64 by 64,22 by 22,34px,700,39.1,16px");
    is("one bar and nothing below it", all("#bar").length === 1 && all("#main nav").every((it) => it.closest("#bar")));
    is("each page at the side has its sign", all("#side .row a").length > 0 && all("#side .row a").every((it) => it.querySelector(".glyph, svg")));
    is("no picture that nobody chose", !one("#main .cover"));
    await load("/pages");
    is("not on the page of the space either", text("h1") === "acme" && !one("#main svg:not(.icon, .i)"));
    await load("/pages/notes/cover");
    const box = () => {
      const [cover, face] = [one(".cover"), one("#main .pic")].map((it) => it.getBoundingClientRect());
      // As far as the bar with which the page moves.
      const edge = one("#scroll").getBoundingClientRect().left + one("#scroll").clientWidth;
      return [cover.height, cover.bottom - face.top, edge - cover.right].map(Math.round).join();
    };
    // The page can still grow while its parts come.
    await until(`half over the edge: ${box()}`, () => box() === "170,32,0");
  });
  await step("a link has the color of its text, and only one in a text has a line", async () => {
    await load("/pages/notes/no-cover");
    is("a name that is no cover", !one(".cover"));
    await load("/pages/notes/cover");
    const link = await until("the link", () => all("#doc a, #doc .men").find((it) => it.closest("p")));
    const styled = (it) => view.getComputedStyle(it);
    is(`in a text: ${styled(link).color}, ${link.outerHTML}`, styled(link).color === styled(link.closest("p")).color);
    await load("/journal");
    const blue = styled(one("#main")).getPropertyValue("--act");
    const probe = one("#main").appendChild(page.createElement("i"));
    probe.style.setProperty("color", blue);
    const act = styled(probe).color;
    probe.remove();
    is("in a list", all("#main li a").length > 0 && all("#main li a").every((it) => styled(it).color !== act && styled(it).textDecorationLine === "none"));
  });
  await step("the side ends with the handbook and the team, each with its own sign", async () => {
    await load("/pages");
    is("the headings", all("#side h2").filter((it) => it.checkVisibility()).map((it) => it.textContent).join() === "Spaces,Company,Team");
    const at = (words) => all("#side .row").find((it) => it.textContent.trim() === words);
    const under = (words) => all("#side h2, #side .row").slice(0, all("#side h2, #side .row").indexOf(at(words))).filter((it) => it.tagName === "H2").at(-1).textContent;
    is("what is where", [["Notes", "Spaces"], ["Handbook", "Company"], ["Members", "Team"], ["Journal", "Team"]].every(([words, heading]) => at(words) && under(words) === heading));
    is("the handbook once", all("#side .row").filter((it) => it.textContent.trim() === "Handbook").length === 1);
    const signs = ["Notes", "Handbook", "Members", "Journal"].map((words) => at(words).querySelector(".glyph path").getAttribute("d"));
    is("four signs", new Set(signs).size === 4);
  });
  for (const width of [1100, 375]) await step(`every page has one look, ${width} pixels wide`, async () => {
    const all_ = {};
    const wrong = [];
    // The graph is no page: it fills the main part from side to side.
    for (const path of ["/pages/notes/north", "/today", "/journal", "/people", "/agents/buyer", "/w/agents/buyer", "/w/sys/folders/shop", addressOf(task), "/start", "/tasks", "/agents", "/tips", "/activity", "/trust", "/trust?mandates", "/pages", "/pages?find=words"]) {
      await load(path, width);
      const found = looks();
      // Whatever has a face begins with it, and all titles below one stand at the same height.
      if (!face()?.querySelector("svg")) wrong.push(`${path} has no sign above its title`);
      else found.below = Math.round((one("#main [data-begins]") ?? one("#main h1")).getBoundingClientRect().top - face().getBoundingClientRect().top);
      // On a phone what stands above a title can take two lines. With a cover the sign stands over its edge.
      if (width < 900 || one("#main .cover")) delete found.top;
      // On a page that one may change, a line between the sign and the title offers a cover.
      if (one("#main .adds button")) delete found.below;
      // Lists of many columns take more room. All of them take the same.
      const wide = ["/journal", "/people", "/tasks"].includes(path);
      const wanted = all_[wide] ??= { ...all_[!wide], left: undefined, width: undefined };
      for (const [name, value] of Object.entries(found)) if (value !== (wanted[name] ??= value)) wrong.push(`${path} has ${name} ${value} and not ${wanted[name]}`);
      wrong.push(...all("#main *").filter(isBox).map((it) => `${path} has a box: ${words(it)}`));
    }
    is(wrong.join("; "), !wrong.length);
  });
  await step("the side is the same on every page, and no two of its entries lie on each other", async () => {
    const middle = () => one("#side .mid");
    const entries = () => all("#side :is(h2, a, .nav)").filter((it) => it.checkVisibility()).map((it) => it.textContent.trim().replace(/^Today.*$/, "Today").replace(/^Trash.*$/, "Trash"));
    // Which places are open differs, and so do the pages in them.
    const own = () => entries().filter((it) => /^(acme|Search⌘K|New page|Today|Graph|Spaces|Company|Handbook|Policies|Mandates|Team|Members|Tasks|Journal|Trash)$/.test(it)).join();
    const wanted = "acme,Search⌘K,New page,Today,Graph,Spaces,Company,Handbook,Policies,Mandates,Team,Members,Tasks,Journal,Trash";
    for (const path of ["/today", "/w/agents/buyer", "/start", "/agents", "/tips", "/activity", "/trust"]) {
      await load(path);
      for (const height of ["900px", "500px", "300px"]) {
        frame.style.height = height;
        await until(`${path} has the same side: ${own()}`, () => own() === wanted);
        const rows = inOrder(":is(h2, a, .nav)", middle()).filter((it) => it.checkVisibility()).map((it) => it.getBoundingClientRect());
        is(`${path} at ${height}: one below the other`, rows.every(({ top }, at) => at === 0 || top >= rows[at - 1].bottom - 1 || top === rows[at - 1].top));
        middle().scrollTo({ top: 9999, behavior: "instant" });
        const [last, foot] = [inOrder("a", middle()).at(-1), one("#side .ft")].map((it) => it.getBoundingClientRect());
        is(`${path} at ${height}: its end can be reached, above the foot`, last.bottom <= foot.top + 1 && foot.bottom <= view.innerHeight + 1);
      }
    }
  });
  await step("the side stays while the page moves, and moves by itself", async () => {
    await load("/pages?in=notes");
    frame.style.height = "300px";
    await until("the page", () => one("#scroll").scrollHeight > 400);
    one("#scroll").scrollTo({ top: 3000, behavior: "instant" });
    const { top, bottom } = one("#side").getBoundingClientRect();
    is(`it fills the height: ${top} to ${bottom}`, one("#scroll").scrollTop > 50 && Math.round(top) === 0 && Math.round(bottom) === view.innerHeight);
    is("the side did not move with it", all("#side a").find((it) => it.textContent.startsWith("Today")).getBoundingClientRect().top >= 0);
    const { overflowY } = view.getComputedStyle(one("#side .mid"));
    is("only its middle moves", overflowY === "auto" && view.getComputedStyle(one("#side")).overflowY !== "auto");
  });
}

async function beginning(step) {
  const knock = async (computer) => {
    const answer = await fetch("/v1/join", { method: "POST", body: JSON.stringify(computer ? { computer } : {}) });
    return answer.json();
  };
  const hear = async ({ secret }) => (await fetch("/v1/join/wait", { method: "POST", body: JSON.stringify({ secret }) })).json();
  const joining = () => one("#main .let-in");
  const pasted = () => region("The text for your agent")?.textContent ?? "";
  const typed = async (code) => { type(await until("the box", codeBox), code); await click("Go on"); };

  await set({ who: "people/di" });
  await step("the box for the code stands first, and one text is ready to be pasted", async () => {
    await load("/start");
    await until("the page", pasted);
    is("the box, before any text", codeBox() && (codeBox().compareDocumentPosition(region("The text for your agent")) & 4) !== 0);
    is("one text for everything", pasted().includes("`factkeep start`") && !one("#main details[open]"));
    is("this server", pasted().includes(`\`factkeep login ${location.origin}\``) && !/\{\w+\}/.test(pasted()));
    is("no name, no key", !/fk_|people\/|acme/.test(pasted()));
  });
  await step("whoever wants something else finds its own text", async () => {
    one("#main summary").click();
    const [first, another] = await until("the ways", () => all("#main [type=radio]").length > 1 && all("#main [type=radio]"));
    is("the usual one is chosen", first.checked);
    const before = pasted();
    another.click();
    await until("its own text", () => pasted() !== before && pasted().includes("factkeep start"));
    first.click();
    await until("the usual one again", () => pasted() === before);
  });
  await step("a wrong code says so, and what was typed stays", async () => {
    await typed("BBBB-BBBB");
    await until("told, beside the box", () => joining().textContent.includes("No computer waits"));
    is("it stays", codeBox().value === "BBBB-BBBB");
  });
  await step("a computer is let in only with a second press", async () => {
    const waiting = await knock(EVIL);
    await typed(waiting.code.toLowerCase());
    await until("who it is", () => joining().textContent.includes("<img src=x"));
    is("words stay words", !joining().querySelector("img") && !ran);
    is("what it could do, and what never", ["It can never say yes", "For 90 days", waiting.code].every((words) => joining().textContent.includes(words)));
    is("nobody is in yet", (await hear(waiting)).state === "waiting");
    await click("Yes, let it in");
    await until("it is in", () => joining().textContent.includes("The computer is in"));
    const { state, key } = await hear(waiting);
    is("its login", state === "allowed" && key.role === "work");
  });
  await step("another one is refused", async () => {
    await load("/start");
    const waiting = await knock();
    await typed(waiting.code);
    await until("who it is", () => joining().textContent.includes("without a name"));
    await click("No");
    await until("refused", () => joining().textContent.includes("It got nothing"));
    is("it hears so", (await hear(waiting)).state === "refused");
  });
  await step("a phone is wide enough", async () => {
    await load("/start", 360);
    is("nothing is cut off", page.documentElement.scrollWidth <= 360);
  });
}

// ---- The pages of a space ----


// ---- Spaces and people ----

async function spaces(step) {
  const row = (name) => lines().find((it) => hasLabel(it, name.slice(name.indexOf("/") + 1)));
  const right = (name) => inOrder("button", row(name)).find((it) => it.getAttribute("aria-label")?.endsWith("Choose what they may do"));
  /** Chooses, and that is how it is from then on. */
  const choose = async (name, words) => {
    right(name).click();
    await choice(words);
  };
  const choice = async (words) => (await until(`the choice “${words}”`, () => all("[role=menuitem]").find((it) => it.textContent.startsWith(words)))).click();
  /** The name of the space above the list of pages opens what one can do with spaces. */
  const openSpaces = async (name) => {
    (await until("the name", () => named(name, one("#side .hd")))).click();
    await until("the menu", () => one("[role=menu]"));
  };
  const spaceIn = (name) => all("[role=menuitem]").find((it) => it.textContent.startsWith(name) && it.getAttribute("href")?.startsWith("/s/"));
  let garden = "";
  await push("agents/writer", [document_("only/here", null, "Words", "Only here")]);

  await step("people and agents stand in one list, in plain words", async () => {
    await load("/pages");
    await click("Members");
    await until("the list", () => lines().length === 6);
    is("what they may do", text().includes("looks after it") && row("people/bo").textContent.includes("sees"));
    is("an agent has no choice here", !right("agents/writer"));
    is("yourself", row("people/ana").textContent.toLowerCase().includes("you"));
    await seat("agents/buyer", null, "# buyer\n\n## Role\n\nBuys *seeds* for all shops. It is careful.\n", 'place = "sees"\n');
    await until("the new one", () => row("agents/buyer"));
    is(`its job, its With and its state stand apart: ${row("agents/buyer").textContent}`, ["Buys seeds for all shops.", "Another", "Ready to start"].every((words) => hasLabel(row("agents/buyer"), words)));
    const [task] = await assign([{ ...work("weigh"), title: "Weigh the peas", for: "agents/writer" }]);
    await claim(task);
    await until("who works now, and on what", () => hasLabel(row("agents/writer"), "Works on Weigh the peas"));
  });
  await step("a person gets more rights at once, and \"Undo\" takes them back", async () => {
    const stored = async () => (await as("people/cy", "/v1/members", {})).members.find((one) => one.name === "people/bo").role;
    await choose("people/bo", "says yes");
    await until("it is so on the server", async () => await stored() === "approve");
    await click("Take back");
    await until("as before", async () => await stored() === "read" && right("people/bo").textContent === "sees");
    await choose("people/bo", "says yes");
    await until("it is so", () => right("people/bo").textContent === "says yes" && news().includes("says yes"));
    is("on the server", await stored() === "approve");
  });
  await step("the last one who looks after the space stays", async () => {
    await choose("people/ana", "writes");
    // Whoever takes a right away from themself cannot take that back, so this one is asked once more.
    (await until("the second button", () => pressIn(row("people/ana"), "Change"))).click();
    await until("the reason, as the server says it", () => news().includes("obody else looks after this space"));
    await until("nothing changed", () => right("people/ana").textContent === "looks after it");
  });
  await step("another space is made in the one form over Home, and no key is shown", async () => {
    await load("/pages");
    await openSpaces("acme");
    await choice("New space");
    // The one form stands in a dialog over Home.
    await until("the form", () => page.location.pathname.endsWith("/home") && page.location.search.includes("create-space") && one("[role=dialog] [data-create-space]"));
    is("the dialog is called Create a space", text("[role=dialog]").includes("Create a space"));
    is("no key is shown", !text("[role=dialog]").includes("fk_") && !text("[role=dialog]").includes("Your key"));
    type(await until("the name", () => one('[role=dialog] input[aria-label="Name of the new space"]')), "The garden");
    const create = await until("the one button", () => all("[role=dialog] button").find((it) => it.textContent === "Create space" && !it.disabled));
    create.click();
    const done = await until("the done screen", () => one("[data-create-done]"));
    is(`what was made: ${done.textContent}`, done.textContent.includes("Made “The garden”"));
    is("no key anywhere", !page.documentElement.outerHTML.includes("fk_") && !done.textContent.includes("Your key"));
    const open = await until("the way in", () => [...done.querySelectorAll("a")].find((it) => it.textContent.trim() === "Open The garden"));
    open.click();
    await until("the new space", () => page.location.pathname.startsWith("/s/") && page.location.pathname.endsWith("/home") && !one("[role=dialog]"));
    await until("its name in the side", () => text("#side").includes("The garden"));
    garden = page.location.pathname.split("/")[2];
    is("its own address", Boolean(garden) && garden !== "acme");
  });
  await step("the new space opens in its own place, and the first is a switch away", async () => {
    await load(`/s/${garden}/people`);
    await until("its own members", () => lines().length === 2 && page.location.pathname.startsWith("/s/") && text("#side").includes("The garden"));
    is("the person who made it and admin", all("#main .lst > li").some((it) => it.textContent.includes("admin")));
    is("a new tab of the browser opens this space too", all("#side a").every((it) => it.getAttribute("href").startsWith("/s/")));
    await openSpaces("The garden");
    (await until("the space in the menu", () => all("[role=menuitem]").find((it) => it.textContent.endsWith(", chosen")))).click();
    await until("the space", () => page.location.pathname.endsWith("/today") && one("#side li a"));
    // Another space has none of the first one's pages, and the first is a press away in the menu.
    is("none of the first one's pages here", !text("#side").includes("Only"));
    await openSpaces("The garden");
    const there = await until("the way back", () => spaceIn("acme"));
    await load(there.getAttribute("href"));
    await until("the first one", () => page.location.pathname.startsWith("/s/") && text("#side").includes("Only"));
  });
  await step("each space has its own pages", async () => {
    await openSpaces("acme");
    const there = (await until("the garden", () => spaceIn("The garden"))).getAttribute("href");
    await load(there);
    await openSpaces("The garden");
    await until("only what a new space begins with", () => text("#side").includes("Handbook"));
    is("nothing of the other one", !text("body").includes("Only here"));
    const back = await until("the way back", () => spaceIn("acme"));
    is("it is another one", back.getAttribute("href") !== there);
    await load(back.getAttribute("href"));
    await until("the first one", () => text("#side").includes("Only"));
  });
  await step("a phone is wide enough", async () => {
    await load("/people", 375);
    is(`nothing is cut off: ${cutOff().slice(0, 5).join("; ")}`, !cutOff().length);
  });
  await step("who may not change it only reads it", async () => {
    await set({ who: "people/di" });
    await load("/people");
    await until("the list", () => lines().length === 7);
    is("no choice", !one("#main select") && !lines().some((it) => pressIn(it, "sees")));
    await load("/pages");
    await openSpaces("acme");
    await until("the spaces", () => all("[role=menuitem]").some((it) => it.textContent === "Settings of this space") && spaceIn("acme"));
    is("nothing to make one", !all("[role=menuitem]").some((it) => /^(New space|Invite)/.test(it.textContent)));
    is("no key to add one", !all("[role=menuitem]").some((it) => it.textContent === "Add one with a key"));
  });
}



const strike = (box, key) => box.dispatchEvent(new view.KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));

// ---- The day of a person ----

/** The parts of Today. One that has nothing in it is not there. */
const [WAITS, NEW] = ["What waits for you", "New since you last looked"];
const choices = () => all("[role=menuitem]");

async function today(step) {
  const row = (name, words) => lines(region(name)).find((it) => it.textContent.includes(words));
  /** The writer hands a new page in for a task that needs a yes, and gives the key of the draft. */
  const drafted = async (title, place) => {
    const [task] = await assign([{ ...work(title), needs_yes: true }]);
    const held = await claim(task);
    const pushed = await push("agents/writer", [document_(place, null, `All about ${title}`, title)], { held, done: true, note: "x" });
    return { task, key: pushed.written[0].key };
  };
  const atSide = (words) => all("#side a").find((it) => it.textContent.startsWith(words)).click();
  /** Opens one thing that waits, and gives the part where a person reads it. */
  const opened = async (title) => {
    await load("/today");
    (await until(title, () => row(WAITS, title))).querySelector("a").click();
    return until(`all about ${title}`, () => text(".review-main h1") === title && one(".review-main .why") && one(".review-main"));
  };
  const asked = async (who) => (await as(who, "/v1/team/today", {}));
  const may = await drafted("May", "reports/may");
  await push("people/di", [document_("teas/green", null, "Mild", "Green tea"), document_("teas/assam", null, "Strong", `Assam ${EVIL}`)]);
  const [open] = await assign([work("North")]);
  await as("agents/writer", "/v1/team/ask", { held: await claim(open), question: "Which money?" });

  await step("what waits for this person and what is new stand apart", async () => {
    await load("/");
    await until("the draft", () => row(WAITS, "May"));
    await until("who made it, and what it is", () => ["writer finished it", "goes to Reports / May"].every((words) => line_(row(WAITS, "May")).includes(words)));
    is("the question comes first", lines(region(WAITS))[0] === row(WAITS, "North") && line_(row(WAITS, "North")).includes("writer asks you something"));
    is("how many, here and at the side", region("2 things wait for you") && all("#side a").some((it) => it.textContent === "Today2 wait for you"));
    is("the pages with who and when", ["Green tea", "Assam"].every((name) => says(row(NEW, name)?.textContent ?? "", "people/di") && row(NEW, name).textContent.includes("Made the page") && / ago$|, just now$/.test(row(NEW, name).textContent.trim())));
    is("each in one part", !row(NEW, "May") && !row(WAITS, "Green"));
    is("nothing ran", !ran);
  });
  await step("a new task is one press away among the tasks, and one who fits can be chosen", async () => {
    atSide("Tasks");
    await until("the tasks", () => text("h1") === "Tasks");
    await click("New task");
    (await until("its page", () => workRows() && named("Who: empty"))).click();
    const names = (await until("who does it", () => all("[role=menuitem]").length > 2 && all("[role=menuitem]"))).map((it) => it.textContent);
    is(`the agents that do tasks: ${names}`, names.some((it) => it.startsWith("writer")));
    await press("Escape");
    await until("the menu is closed", () => !one("[role=menuitem]"));
    atSide("Today");
    await until("Today", () => row(NEW, "Green tea"));
  });
  await step("a page that was opened is not new any more, and only for who opened it", async () => {
    const before = (await asked("people/cy")).news_total;
    row(NEW, "Green tea").querySelector("a").click();
    await until("the page", () => text("h1") === "Green tea" && text("#doc").includes("Mild"));
    atSide("Today");
    await until("only the other", () => row(NEW, "Assam") && !row(NEW, "Green tea"));
    is("it is still new for another person", (await asked("people/cy")).news_total === before);
  });
  await step("what comes while someone looks appears by itself", async () => {
    await push("people/di", [document_("teas/oolong", null, "Half", "Oolong")]);
    await until("it", () => row(NEW, "Oolong"));
  });
  await step("a person says that they have seen all", async () => {
    await click("I have seen these");
    await until("none", () => !region(NEW));
    is("the keyboard is not lost with the button", page.activeElement === one("#scroll"));
    is("what waits still waits", row(WAITS, "May") && row(WAITS, "North"));
    await push("people/di", [document_("teas/oolong", 1, "Half, and floral", "Oolong")]);
    await until("a change is new again", () => row(NEW, "Oolong"));
  });

  await step("a yes to a draft says where it goes, and never writes over what stands there", async () => {
    await push("people/di", [document_("reports/may", null, "Mine", "Taken")]);
    const taken = await opened("May");
    is(`where it goes: ${taken.textContent}`, taken.textContent.includes("Goes to"));
    (await until("a yes", yesNow)).click();
    await until("the reason", () => news().includes("Something stands at `reports/may`"));
    is("nothing was written", (await as("people/cy", "/v1/store/get", { keys: ["reports/may"] })).records[0].version === 1);
    is("it waits as before", text(".review nav").includes("May"));
  });
  await step("a yes puts a draft in its place, and the draft leads there", async () => {
    const { key } = await drafted("April", "reports/april");
    await opened("April");
    (await until("a yes", yesNow)).click();
    await until("the next thing", () => text().includes("You said yes") && text(".review-main h1") !== "April");
    is("the page stands there", (await as("people/cy", "/v1/store/get", { keys: ["reports/april"] })).records[0].version === 1);
    await load(`/w/${key}`);
    is("nothing to press twice", !named("Yes") && !named("No"));
  });
  await step("a no needs words, and sends it back with them", async () => {
    const july = await drafted("July", "reports/july");
    await opened("July");
    await click(/^No, and say why/);
    await until("the box", () => one(".review-main textarea"));
    await click("Send back");
    await until("it needs words", () => news().includes("Say what writer should do differently"));
    type(one(".review-main textarea"), "June is missing");
    await click("Send back");
    await until("it went back", () => text('[aria-label="What waits"]').includes("Went back with your note"));
    const story = await as("people/cy", "/v1/team/task", { task: july.task });
    is("the task is open again", story.line.state === "open" && JSON.stringify(story.task).includes("June is missing"));
  });
  await step("the one that waits longest is still there, and the question can be answered right here", async () => {
    await load("/today");
    row(WAITS, "North").querySelector("a").click();
    type(await until("the box", () => one('.review-main [aria-label="Your answer"]')), "Euro");
    await click("Answer");
    await until("answered", () => text('[aria-label="What waits"]').includes("You answered"));
    const story = await as("people/cy", "/v1/team/task", { task: open });
    is("the agent has it", JSON.stringify(story).includes("Euro"));
    await load("/today");
    is("only the draft waits", lines(region(WAITS)).length === 1 && row(WAITS, "May"));
  });

  await step("the journal says who did what, and nobody can write there", async () => {
    await load("/today");
    atSide("Journal");
    await until("the acts", () => lines().length > 4);
    const said = lines().map(line_);
    is("the newest first", said[0].includes("July"));
    is("an agent that was not sure", said.some((it) => it.includes("writer is not sure") && it.includes("North") && it.includes("Which money?")));
    is("a no with its words", said.some((it) => it.includes("You refused July") && it.includes("June is missing")));
    is(`each is a sentence: ${said.join(" | ").slice(0, 600)}`, said.some((it) => it.includes("You approved April")) && said.some((it) => it.toLowerCase().includes("di wrote taken")) && !said.some((it) => it.startsWith("Did ")));
    await as("people/cy", "/v1/team/review", { key: "reports/may", saw: 1, act: "comment", text: "Too long" });
    await until("words about a page", () => lines().some((it) => it.textContent.toLowerCase().includes("cy said about taken") && it.textContent.includes("Too long")));
    is("it stays in time", lines()[0].textContent.includes("Too long"));
    is("nothing to type into", !one("#main textarea, #main input, #main [contenteditable]"));
  });
  await step("what went to the trash says so, in what is new, in what needs a yes and in the journal", async () => {
    await push("people/di", [document_("old/list", null, "Old", "Old list"), document_("old/prices", null, "Old", "Old prices")]);
    await as("people/cy", "/v1/team/review", { key: "old/prices", saw: 1, act: "approve" });
    const away = (key, title) => { const page_ = document_(key, 1, "Old", title); page_.artifact._artifact.trashed = true; return page_; };
    await push("people/di", [away("old/prices", "Old prices"), away("old/list", "Old list")]);
    await load("/today");
    await until("under new", () => row(NEW, "Old list")?.textContent.includes("Moved it to the trash"));
    is("a yes for an approved one", row(WAITS, "Old prices"));
    await load("/journal");
    // What a person approved stays until someone says yes, so the two are not one act.
    const byDi = (words) => lines().some((it) => says(it.textContent, "people/di") && it.textContent.includes(words));
    await until("the one that went, and the one that is asked for", () => byDi("moved Old list to the trash") && byDi("asked to put Old prices into the trash"));
    is("not what was written", !lines().some((it) => it.textContent.includes("to the trash") && it.textContent.includes("reports/")));
    await as("people/cy", "/v1/team/review", { key: "old/prices", saw: 2, act: "approve" });
  });

  await step("the journal calls what a folder brought as Today does, also in more than one part", async () => {
    await suggest([{ path: "Lists", to: "lists", files: 4 }], []);
    await as("people/cy", "/v1/team/review", { key: "sys/folders/shop", saw: 1, act: "approve" });
    const brought = async (name) => {
      const [words, page_] = [`List ${name}`, document_(`lists/${name}`, null, `List ${name}`, `The list ${name}`)];
      const hash = [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(words)))].map((byte) => byte.toString(16).padStart(2, "0")).join("");
      page_.artifact._artifact.from_file = { folder: "sys/folders/shop", path: `Lists/${name}.md`, sha256: hash };
      return page_;
    };
    const keeper = (await as("people/cy", "/v1/store/get", { keys: ["sys/folders/shop"] })).records[0].fact.value._folder.kept_by;
    await push(keeper, [await brought("a"), await brought("b"), await brought("c")]);
    await push(keeper, [await brought("d")]);
    const [words, from] = ["Brought in 4 pages", "from the folder shop"];
    await load("/today");
    await until("Today", () => row(NEW, words)?.textContent.toLowerCase().includes("the folder shop"));
    await load("/journal");
    const round = () => lines().filter((it) => it.textContent.includes("Brought in"));
    is(`the journal: ${text().slice(0, 300)}`, round().length === 1 && round()[0].textContent.includes(`${words} ${from}`) && !round()[0].textContent.includes("The list a"));
    round()[0].querySelector("a").click();
    await until("the folder", () => page.location.pathname === "/w/sys/folders/shop");
    await load("/pages/lists/a");
    await click("Show or hide the panel");
    await click("History");
    await until(`the versions name the folder, and no person: ${text("#pan")}`, () => /folder.*shop/i.test(text("#pan .v")));
  });
  await step("a change that the folder carried says so, and not that an agent wrote it", async () => {
    await as("people/cy", "/v1/team/review", { key: "lists/a", saw: 1, act: "approve" });
    const { fact: stored, version } = (await as("people/cy", "/v1/store/get", { keys: ["lists/a"] })).records[0];
    const { fact: rule } = (await as("people/cy", "/v1/store/get", { keys: ["sys/folders/shop"] })).records[0];
    const changed = document_("lists/a", version, "Shorter", "The list a");
    const hash = [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode("Shorter")))].map((byte) => byte.toString(16).padStart(2, "0")).join("");
    changed.artifact._artifact.from_file = { ...stored.value._artifact.from_file, sha256: hash };
    await push(rule.value._folder.kept_by, [changed]);
    await load("/today");
    await until("Today", () => row(WAITS, "The list a")?.textContent.includes("It changed in the folder shop, after a yes. Other words"));
    await load("/journal");
    const [first] = await until("the journal", () => lines().length && lines());
    is(`the journal: ${first.textContent}`, first.textContent.includes("The list a changed in the folder shop") && !first.textContent.includes("You"));
  });
  await step("one agent alone, and the address says so", async () => {
    await click("Filter. Choose whose acts are shown");
    (await until("the choice", () => choices().find((it) => it.textContent === "writer (agent)"))).click();
    await until("only the writer", () => page.location.search && lines().length && lines().every((it) => says(it.textContent, "agents/writer") || it.textContent.includes("the folder")));
    is("the address", page.location.search === "?by=agents%2Fwriter");
    is("it says so", named("Only writer (agent). Choose whose acts are shown"));
    const link = all("#main li a").find((it) => it.textContent.includes("April"));
    is("a way to the page or the task", link);
  });
  await step("older acts come when they are wanted, none twice, and stay when something new happens", async () => {
    for (let turn = 0; turn < 60; turn++) await push("agents/checker", [document_(`many/${turn}`, null, "x", `Many ${turn}`)]);
    await load("/journal?by=agents/checker");
    await until("50 at first", () => lines().length === 50);
    await click("Show older");
    await until("all of them", () => lines().length === 60 && !named("Show older"));
    is("the keyboard goes on with the first new one", page.activeElement === inOrder("a", lines()[50])[0]);
    is("none twice", new Set(lines().map((it) => it.textContent)).size === 60);
    await push("agents/checker", [document_("many/last", null, "x", "The last")]);
    await until("the new one on top", () => lines()[0].textContent.includes("The last") && lines().length === 61);
  });
  await step("someone who only reads has nothing to say yes to", async () => {
    await drafted("August", "reports/august");
    await set({ who: "people/bo" });
    await load("/today");
    await until("what is new", () => region(NEW));
    is("no such part", !region(WAITS) && region("Nothing waits for you") && !named("New task"));
  });
}

// ---- Questions under a page ----

// ---- Whether a page still holds ----

/** Someone who may say yes writes a fact, so that it counts. */
const fact = (who, key, saw, value, rests_on = []) => as(who, "/v1/store/commit", { writes: [{ key, fact: { value, kind: "asserted", status: "proposed", rests_on } }], expected: [{ key, version: saw }] });

// ---- The yes, where the page is read ----

/** With keys only, as on a phone: each press goes through the browser. */
async function yes(step) {
  const all_ = "---\nname: Kale\nstock: 340\n---\n\n# Kale\n\nSow it in May. Sow it in rows.\n\n- [ ] Order [more seeds](https://seeds.example/kale)\n";
  const kale = "seeds/kale";
  const versions = async (key) => (await as("people/cy", "/v1/store/history", { keys: [key, `sys/reviews/${key}/decision`] })).histories;
  /** Moves with Tab until this button has the keyboard. */
  const go = async (name) => {
    for (let turn = 0; turn < 120; turn++) {
      if (page.activeElement?.textContent.trim() === name) return;
      await press("Tab");
    }
    throw new Error(`never reached: ${name}`);
  };
  const enter = async (name) => { await go(name); await press("Enter"); };
  const headings = () => all("h1, h2, h3, h4, h5, h6, [role=heading]");
  const changedOwn = "You changed 2 pages that you had approved, and nobody approved the new versions";
  const di = (key, saw, markdown, title) => push("people/di", [document_(key, saw, markdown, title)]);

  await step("an ordinary page: its words, why, then the yes, and no warning", async () => {
    const [asks] = await assign([{ ...work("Bean"), needs_yes: true }]);
    await push("agents/writer", [document_("seeds/bean", null, all_.replaceAll("Kale", "Bean"), "Bean")], { held: await claim(asks), done: true, note: "x" });
    await load("/today", 375);
    inOrder("a", region(WAITS)).find((it) => it.textContent.includes("Bean")).click();
    await until("the page", () => text("h1") === "Bean" && yesNow());
    const read = text("#main .review-main");
    is(`all of it stands before the yes: ${read}`, ["Sow it in May. Sow it in rows.", "Order more seeds", "Goes to"].every((words) => read.includes(words)) && read.indexOf("Sow it in May") < read.indexOf("Goes to") && read.indexOf("Goes to") < read.lastIndexOf("Yes"));
    is("its title stands there once", inOrder("h1, h2, h3, h4, h5, h6", one("#main .review-main")).filter((it) => it.textContent.trim() === "Bean").length === 1);
    is(`the fields are no heading: ${read}`, !headings().some((it) => it.textContent.includes("stock")) && read.includes("340"));
    is(`no warning: ${read}`, !read.includes("not shown") && !read.includes("Your yes also covers") && !inOrder("[role=note], [role=alert]", one("#main .review-main")).length);
    is(`nothing is cut off: ${cutOff().join("; ")}`, !cutOff().length);
    is("all of it is here, so no button leads to more", !read.includes("Open all of it"));
    await load(`/w/${new URLSearchParams(page.location.search).get("go")}`);
    await until("the draft on its own page", () => page.location.pathname.includes("/w/sys/drafts/") && text("h1") === "Bean" && text().includes("Order more seeds"));
    is(`its title stands there once too: ${text()}`, inOrder("h1, h2, h3, h4, h5, h6", one("#main")).filter((it) => it.textContent.trim() === "Bean").length === 1);
  });
  await step("a title in the text of a draft stays if it says more than the title above it", async () => {
    const [asks] = await assign([{ ...work("Chard"), needs_yes: true }]);
    await push("agents/writer", [document_("seeds/chard", null, "# [Chard](https://chard.example/)\n\nSow it.\n", "Chard")], { held: await claim(asks), done: true, note: "x" });
    await load("/today", 375);
    inOrder("a", region(WAITS)).find((it) => it.textContent.includes("Chard")).click();
    await until("the page", () => text("h1") === "Chard" && yesNow());
    is(`the title with a link stands there: ${text()}`, headings().filter((it) => it.textContent.includes("Chard")).length === 2);
  });
  await step("only where a link leads is different: the yes shows it", async () => {
    await di("seeds/leek", null, "Order [more seeds](https://seeds.example/leek).\n", "Leek");
    await as("people/ana", "/v1/team/review", { key: "seeds/leek", saw: 1, act: "approve" });
    await di("seeds/leek", 1, "Order [more seeds](https://elsewhere.example/leek).\n", "Leek");
    await load("/today", 375);
    inOrder("a", region(WAITS)).find((it) => it.textContent.includes("Leek")).click();
    await until("the page", () => text("h1") === "Leek" && yesNow());
    const read = text("#main .review-main");
    is(`the new address stands there: ${read}`, read.includes("https://elsewhere.example/leek") && !read.includes("as before"));
    is(`nothing is cut off: ${cutOff().join("; ")}`, !cutOff().length);
    await as("people/ana", "/v1/team/review", { key: "seeds/leek", saw: 2, act: "approve" });
  });
  await step("a person changes what they approved: Today says so in one line, and asks for nothing", async () => {
    await di(kale, null, all_, "Kale");
    await as("people/ana", "/v1/team/review", { key: kale, saw: 1, act: "approve" });
    await push("people/ana", [document_(kale, 1, all_.replace("340", "310"), "Kale")]);
    await load("/pages/seeds", 375);
    await until("the list says it quietly", () => one('#main tr [role=img][aria-label$="said yes, and the newest version has no yes"]'));
    await load("/today", 375);
    is("Today does not ask them", !text('[aria-label="What waits for you"]').includes("Kale"));
    const own = saying("You changed Kale, which you had approved, and nobody approved the new version");
    is(`it tells them in one line: ${text()}`, own);
    is("the line leads there, and asks for nothing", own.querySelector("a").getAttribute("href").endsWith(`/pages/${kale}`) && !own.querySelector("button"));
    is(`nothing is cut off: ${cutOff().join("; ")}`, !cutOff().length);
    is("another one is asked", (await as("people/cy", "/v1/team/today", {})).yes.some((one_) => one_.key === kale));
    await as("people/ana", "/v1/team/review", { key: kale, saw: 2, act: "approve" });
    await load("/today");
    is("the line is gone", text().length && !text().includes("You changed"));
    const both = ["seeds/sage", "seeds/dill"];
    for (const [at, name] of both.entries()) {
      const title = ["Sage", "Dill"][at];
      await di(name, null, "One.\n", title);
      await as("people/ana", "/v1/team/review", { key: name, saw: 1, act: "approve" });
      await push("people/ana", [document_(name, 1, "Two.\n", title)]);
    }
    await load("/today", 375);
    is(`several are one line: ${text()}`, text().split("You changed").length === 2 && !opens(changedOwn).is);
    is("closed at first", !opens(changedOwn).part.querySelector("a").checkVisibility());
    frame.focus();
    await enter(changedOwn);
    await until("it leads to each", () => both.every((name) => [...opens(changedOwn).part.querySelectorAll("a")].some((it) => it.checkVisibility() && it.getAttribute("href").endsWith(`/pages/${name}`))));
    await di("seeds/thyme", null, "One.\n", "Thyme");
    await until("news comes by itself", () => lines(region(NEW)).some((it) => it.textContent.includes("Thyme")));
    is("what was opened stays open", opens(changedOwn).is && opens(changedOwn).part.querySelector("a").checkVisibility());
  });
}

// ---- What others wrote can do nothing ----

const elsewhere = async () => (await fetch("/walk/elsewhere")).json();

/** What stands in a page and could act, or ask another address. Every element that the app makes is known, so anything
    else came out of a text. */
function couldAct() {
  const own = `link:not([href^='/'], [href^='${view.location.origin}/'])`;
  const never = "script:not([src^='/']), iframe, frame, object, embed, img, picture, video, audio, style, base, svg script, svg image, svg foreignObject, meta[http-equiv], form[action]:not([action='/sign-in']), [formaction], [style], [srcdoc], [ping], [background]";
  // The editing library stands one beside a part without words. It has no address, and shows nothing.
  const isEmpty = (it) => it.matches("img.ProseMirror-separator") && it.getAttributeNames().every((name) => ["class", "alt"].includes(name));
  const found = all(`${own}, ${never}`).filter((it) => !isEmpty(it)).map((it) => it.outerHTML);
  for (const it of all("*")) {
    for (const { name, value } of it.attributes) {
      if (name.startsWith("on")) found.push(it.outerHTML);
      if (/^(src|href|xlink:href|data|action|poster)$/.test(name) && /^[\s\0-\x1f]*(javascript|data|vbscript|blob):/i.test(value)) found.push(it.outerHTML);
      // Only a link that a person presses leads away, and what opens there knows nothing of this page.
      if (/^(src|href)$/.test(name) && new URL(value, page.baseURI).origin !== view.location.origin && !(it.matches("a[href][target=_blank][rel~=noopener]") || value.startsWith("claude-"))) found.push(it.outerHTML);
    }
  }
  return found.map((one) => one.slice(0, 200));
}

async function attacks(step) {
  const { address } = await elsewhere();
  const [away, run] = [`http://${address}`, "top.postMessage(1,'*')"];
  // One line, for everything that is a name, a title or a word.
  const bad = `"'><img src="${away}/i" onerror="${run}"><script>${run}</script><svg onload="${run}">\u202eevil`;
  const short = `"><img src=x onerror="parent.postMessage(1,'*')">`;
  const links = ["javascript:", "JaVaScRiPt:", " javascript:", "java\tscript:", "&#106;avascript:", "javascript&colon;", "vbscript:", "data:text/html,<script>"].map((how, at) => `[one${at}](<${how}${run}>)`);
  const markdown = [`# ${bad}`, ...links, `<javascript:${run}>`, `[later]\n\n[later]: javascript:${run}`, `![a picture](${away}/p.png "${bad}")`, `[![both](${away}/q.png)](javascript:${run})`, `[across](//${address}/a)`, `[out](${away}/out "x\" onmouseover=\"${run}")`,
    `<script src="${away}/s.js"></script>`, `<script>${run}</script>`, `<style>@import "${away}/c.css"; * { background: url(${away}/b) }</style>`, `<link rel="stylesheet" href="${away}/l.css">`, `<base href="${away}/">`, `<meta http-equiv="refresh" content="0;url=${away}/m">`,
    `<iframe src="javascript:${run}"></iframe>`, `<object data="${away}/o"></object>`, `<video autoplay src="${away}/v" onerror="${run}"></video>`, `<details open ontoggle="${run}">x</details>`, `<form action="${away}/f"><button formaction="javascript:${run}">Press</button></form>`, `<a href="javascript:${run}" style="position:fixed;inset:0">Everywhere</a>`,
    `\`\`\`"><img src=${away}/lang onerror=${run}>\n${bad}\n\`\`\``, `| ${bad.replaceAll("|", "")} | b |\n|---|---|\n| ${links[0]} | \`${bad}\` |`, `- [ ] ${bad}\n- [x] ${links[1]}`, `> ${bad}`, `*${links[0]}* **${bad}**`].join("\n\n");
  // Names that every object of a script has already.
  const odd = (more) => `---\nconstructor: ${JSON.stringify(bad)}\n__proto__: ${JSON.stringify(bad)}\ntoString: 1\n${JSON.stringify(bad)}: ${JSON.stringify(bad)}\nday: 2026-03-04\n${more}---\n`;
  const [evil, plainPage] = ["notes/evil", "notes/constructor"];
  const own = (path, body) => fetch(path, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) }).then(async (answer) => { if (!answer.ok) throw new Error(`${path}: ${answer.status} ${await answer.text()}`); return answer.json(); });

  await step("the walk would notice: a page without our rules asks elsewhere, and is seen to act", async () => {
    await fetch(`${away}/proof`, { mode: "no-cors" }).catch(() => null);
    is("it was heard", (await elsewhere()).asked.some((line) => line.includes("/proof")));
    await load("/pages");
    one("#main").insertAdjacentElement("beforeend", page.createElement("img")).setAttribute("src", `${away}/seen`);
    is("it was seen", couldAct().length === 2);
    await pause(200);
    is("and our rules stop it", !(await elsewhere()).asked.some((line) => line.includes("/seen")));
  });
  const before = (await elsewhere()).asked.length;

  const cite = { at: { cell: { row: "Milk", column: "Price" } }, key: "prices/evil" };
  const shop = (price, more = "") => ({ _artifact: { title: bad, body: { markdown: `---\nopen: ${JSON.stringify(price + bad)}\n---\n| Name | Price |\n|---|---|\n| Milk | ${price} |\n${more}` }, cites: [cite] } });
  let draft, question, task;
  await step("everyone writes as badly as they can, in every place that takes words", async () => {
    await push("people/di", [document_(evil, null, odd("") + markdown, bad), document_(plainPage, null, "---\nday: 2026-03-05\n---\nPlain", "Plain")]);
    await push("people/di", [document_(evil, 1, `${odd("more: 1\n")}${markdown}\n\n${bad}\n`, bad)]);
    await fact("people/di", "prices/evil", null, "old");
    await fact("people/di", "notes/shop", null, shop("old"), [{ key: "prices/evil", version: 1 }]);
    await as("people/cy", "/v1/team/review", { key: "notes/shop", saw: 1, act: "approve", text: bad });
    await fact("people/di", "prices/evil", 1, bad);
    await push("people/di", [{ key: "notes/shop", saw: 1, artifact: shop("old", bad) }]);
    const view_ = (layout, more = {}) => ({ name: `${layout} ${short}`, layout, ...more });
    await own("/api/collection/save", { in: "notes", saw: null, views: { kinds: { constructor: "check", [bad]: "words" }, views: [view_("table"), view_("board", { by: "constructor" }), view_("gallery"), view_("list"), view_("calendar", { by: "day" })] } });
    const [drafting] = await assign([{ ...work("Draft"), title: bad, goal: bad, needs_yes: true }]);
    task = drafting;
    draft = (await push("agents/writer", [document_("reports/constructor/evil", null, markdown, bad)], { held: await claim(drafting), done: true, note: bad })).written[0].key;
    const { question: first } = await as("people/cy", "/v1/team/ask_page", { page: { key: evil, version: 2 }, for: "agents/writer", question: bad });
    question = first;
    const { held } = await as("agents/writer", "/v1/team/claim", { task: first });
    await as("agents/writer", "/v1/team/reply", { held, text: markdown, rests_on: [{ key: evil, version: 1 }] });
    await as("people/cy", "/v1/team/ask_page", { page: { key: evil, version: 2 }, for: "agents/constructor", question: markdown });
    await push("agents/writer", [{ key: "agents/constructor", saw: null, artifact: { _artifact: { title: bad, body: { folder: { "AGENTS.md": await file(markdown), "agent.toml": await file(`place = "sees"\nwindow = true\n[tools]\n${JSON.stringify(bad)} = "asks"\nconstructor = "no"\n`) } } } } }]);
    // A path cannot hold these signs, so what is left are the ones that only look like them.
    const refused = await suggest([{ path: bad, to: "notes/evil", files: 1 }], []).then(() => "", (error) => error.message);
    is("such a path is refused", refused.includes("some computers do not allow"));
    const path = "&lt;img src=x onerror=top.postMessage(1,1)&gt; 'javascript&colon;";
    await suggest([{ path, to: "notes/evil", files: 1 }], [{ path: `a ${path}`, why: bad }]);
    await as("people/ana", "/v1/login/computer", { computer: bad });
  });

  /** Opens all that a person can open on a page, so that nothing stays unseen. */
  const openAll = async () => {
    all("details").forEach((it) => { it.open = true; });
    for (const it of all(".new-value")) it.click();
    for (const name of ["Show or hide the panel", "History", "Versions"]) named(name)?.click();
    for (const it of all("a, button, td, li").slice(0, 80)) it.dispatchEvent(new view.MouseEvent("mouseover", { bubbles: true }));
    await pause(30);
  };
  const look = async (path, says) => {
    await load(path);
    await openAll();
    const could = couldAct();
    is(`nothing in ${path} can act: ${could.slice(0, 3).join(" | ")}`, !could.length);
    is(`no code of the app shows in ${path}`, !text("body").includes("[native code]"));
    is(`the words are there, as words: ${text().slice(0, 300)}`, !says || text().includes("<img src="));
    is("nothing ran", !ran);
  };
  const views = ["table", "board", "gallery", "list", "calendar"].map((layout) => `/pages/notes?view=${encodeURIComponent(`${layout} ${short}`)}`);
  const wrote = [`/pages/${evil}`, `/pages/${evil}?v=1`, `/pages/notes/shop`, "/pages/notes", ...views, `/pages?find=onerror`, `/w/${evil}`, `/w/${evil}?since=1`, `/w/${evil}?since=1&side=1`, `/w/notes/shop?since=1`, `/w/${draft}`, addressOf(task), addressOf(question), "/", "/today", "/journal", "/journal?by=agents%2Fwriter", "/artifacts", "/people", "/start", "/agents/constructor", "/w/agents/constructor", "/w/sys/folders/shop"];
  for (const path of wrote) await step(`what others wrote stays words in ${path.slice(0, 60)}`, () => look(path, !["/people", "/start", "/journal?by=agents%2Fwriter", "/artifacts"].includes(path)));
  const typed = encodeURIComponent(bad);
  for (const path of [`/pages/${evil}#${typed}`, `/pages/${evil}#<img src=x onerror=${run}>`, `/pages/${evil}#%`, `/pages/${evil}#__proto__`, `/pages/${evil}#main`, `/pages/${evil}?v=${typed}`, `/pages/${typed}`, `/pages/constructor`, `/pages?find=${typed}`, `/pages/notes?view=${typed}`, `/pages/notes?month=${typed}`, `/w/${typed}`, `/w/${evil}?since=${typed}`, `/w/${evil}?side=${typed}&v=${typed}`, `/t/${typed}`, `/agents/${typed}`, `/journal?by=${typed}`, `/start?agent=${typed}#${typed}`, `/s/${typed}/pages`, `/pages/%2F%2F${address}/x`])
    await step(`an address that someone sends does nothing: ${path.slice(0, 60)}`, async () => {
      if (!path.startsWith("/s/") && !path.includes("%2F%2F")) return look(path, false);
      // Another page of the server answers here, which has a style of its own.
      await show(path);
      await pause(200);
      is(`nothing: ${JSON.stringify(couldAct())}`, !ran && !couldAct().filter((one) => !one.startsWith("<style>")).length);
    });

  await step("a name that every script knows is a name like any other", async () => {
    await load("/pages/notes");
    const row = await until("the plain page", () => all("#main .coll tbody tr").find((it) => it.textContent.includes("Plain")));
    const heads = columns_();
    is(`the columns are all there: ${heads.join()}`, ["Constructor", "__proto__", "ToString", "Day"].every((name) => heads.includes(name)));
    is(`it has no such property: ${row.textContent}`, row.textContent.replace("Plain", "").replaceAll("-", "").includes("2026") && !row.textContent.includes("function") && !row.textContent.includes("object"));
  });
  await step("a person changes a property of such a page, and only that property changes", async () => {
    const cell = () => {
      const row = all("#main .coll tbody tr").find((it) => it.textContent.includes("Plain"));
      return row.children[columns_().indexOf("ToString")];
    };
    cell().querySelector("button").click();
    const box = await until("a field", () => page.activeElement.matches("input, textarea") && page.activeElement);
    type(box, "2");
    await press("Enter");
    await until("it is there", () => cell().textContent.trim() === "2");
    const { records: [record] } = await as("people/cy", "/v1/store/get", { keys: [plainPage], at: "latest" });
    is("the text", record.fact.value._artifact.body.markdown === "---\nday: 2026-03-05\ntoString: 2\n---\nPlain");
  });
  await step("a yes to a bad value writes it as words too", async () => {
    await load("/pages/notes/shop");
    const asked = () => one('[aria-label="Look again"]');
    await until("it is asked for", () => asked()?.textContent.includes("<img src=") && asked().querySelector("bdi"));
    // The yes covers more than the text shows, so all of that has to be open first.
    await click("See what changed");
    await openAll();
    is(`nothing can act in what it covers: ${couldAct()[0]}`, !couldAct().length && !ran);
    await click("Yes, take it");
    await until("an answer", () => told.length || !asked());
    await openAll();
    is(`nothing can act: ${couldAct()[0]}`, !couldAct().length && !ran);
  });
  await step("nothing ran, and no other address was asked for anything", async () => {
    await pause(500);
    const { asked } = await elsewhere();
    is(`nobody asked: ${asked.slice(before).join(", ")}`, asked.length === before && !ran);
  });
}

// ---- One agent ----

const seat = async (name, saw, book, settings) => (await push("agents/writer", [{ key: name, saw, artifact: { _artifact: { title: "The buyer", body: { folder: { "AGENTS.md": await file(book), "agent.toml": await file(settings) } } } } }])).written[0];
const suggest = (parts, out, held, saw = null) => as("agents/writer", "/v1/store/commit", {
  writes: [{ key: "sys/folders/shop", fact: { value: { _folder: { parts, out, ...(held ? { held } : {}), kept_by: "agents/writer" } }, kind: "asserted", status: "proposed" } }],
  expected: [{ key: "sys/folders/shop", version: saw }],
});

async function agent(step) {
  const name = "agents/buyer";
  const about = (part_) => region(part_)?.textContent ?? "";
  /** The tools stand in the settings of an agent. */
  const tools = async () => {
    await load(`/${name}?at=settings`);
    return until("the tools", () => text().includes("shell:") && text());
  };
  const inMenu = async (words) => {
    await click("More");
    (await until(words, () => choices().find((it) => it.textContent.startsWith(words)))).click();
  };
  const waits = async (path) => (await as("people/cy", path, {})).agents.find((one) => one.agent === name);
  await step("before a yes, its handbook stands on its own page with the one button that is the yes", async () => {
    await seat(name, null, `# Role\n\nBuys seeds. ${EVIL}\n`, 'place = "sees"\nwindow = true\n[tools]\nmail = "asks"\nshell = "no"\n');
    await load("/people");
    is("it stands in the list", hasLabel(lines().find((row) => says(row.querySelector("a").textContent, name)), "Ready to start"));
    all("#main li a").find((it) => says(it.textContent, name)).click();
    await until("its page", () => text("h1") === "The buyer" && text().includes("Nobody has said yes to this agent yet"));
    is("no start yet", !named("Start it") && !named("Give work"));
    await until("its words", () => about("Its handbook").includes("Buys seeds"));
    is("words stay words", about("Its handbook").includes("Buys seeds") && about("Its handbook").includes("<img src=x") && !ran);
    // The folder page of before still reads the words, what it may do, and what a yes means.
    await load(`/w/${name}`);
    await until("the folder of the agent", () => text("h1") === "The handbook of buyer" && named("Yes"));
    const at = (words) => text("#main").indexOf(words);
    is("its words, then what it may do, then the yes", at("Buys seeds") < at("What it may do") && at("What it may do") < at("Yes means that this agent can come in"));
    is("no hash", !text().includes("SHA-256"));
    is("what it may do in words", ["answers questions. It writes nothing", "asks a person first", "no lock"].every((words) => about("What it may do").includes(words)));
    // Back on its own page, the click on its one button is the yes, and the prompt comes from the server.
    await load(`/${name}`);
    await until("the button that is the yes", () => text("h1") === "The buyer" && named("Open its program — you agree to this handbook"));
    const yes = named("Open its program — you agree to this handbook");
    is("the button stands above its handbook", (yes.compareDocumentPosition(one("#main .handbook")) & 4) !== 0);
    await click("Open its program — you agree to this handbook");
    await until("the prompt", () => one("[role=dialog] .paste"));
    const words = text("[role=dialog] .paste");
    is("for this agent", words.includes("factkeep start agent buyer") && words.includes(`--as ${name}`) && words.includes("factkeep login") && !words.includes("fk_"));
    is("no key and nobody's name", !words.includes("people/") && !words.includes("Ana"));
    is("its tools are not in the prompt", !words.includes("shell:") && !words.includes("mail:"));
    await click("Copy prompt");
    await until("copied or selected", () => /copied|selected/.test(text("[role=dialog] [role=status]")));
    await click("Close");
    await until("the dialog is gone", () => !one("[role=dialog]"));
  });
  await step("after the yes, its page opens its window with the prompt, without a key", async () => {
    await load(`/${name}`);
    await until("its page after the yes", () => text("h1") === "The buyer" && named("Open its program"));
    is("its one action is to open its window", !named("Start it") && !named("Read it and decide"));
    const its = await tools();
    is(`its tools in words: ${its}`, ["mail: asks first", "shell: no"].every((it) => its.includes(it)));
  });
  await step("a person puts it on trial, lets it go, and takes it back", async () => {
    await inMenu("Put it on trial");
    await until("on trial", () => text("#try").includes("0 of 5 good"));
    is("on the server too", (await waits("/v1/team/agents")).trial.results === 5);
    is("not to decide yet", !text("#try").includes("enough to decide") && !one("#try details").open);
    one("#try summary").click();
    await click("Do not take it in");
    await until("at the list", () => page.location.pathname === "/people" && news().includes("gets no work"));
    is("on the server too", (await waits("/v1/team/agents")).stands === "out");
    await click("Take back");
    await until("back on its page", () => page.location.pathname === `/${name}`);
    await load("/people");
    await until("on trial as before", () => hasLabel(lines().find((row) => says(row.querySelector("a").textContent, name)), "On trial, 0 of 5 good"));
    await load(`/${name}`);
    await inMenu("Let it go");
    await until("gone", () => page.location.pathname === "/people");
    await load(`/${name}`);
    is("no start", !one(".paste") && !named("Start it"));
    await click("Take it back");
    await until("back", async () => !one("#try") && (await waits("/v1/team/agents")).stands === "team");
  });
  await step("nothing is undone when someone else decided meanwhile", async () => {
    await inMenu("Let it go");
    await until("at the list", () => page.location.pathname === "/people" && named("Take back"));
    await as("people/cy", "/v1/do/member.place", { agent: name, stands: { trial: { results: 5 } } });
    await click("Take back");
    await until("it says so", () => news().includes("Nothing was undone"));
    is("it stays on trial", (await waits("/v1/team/agents")).stands.trial?.results === 5 && page.location.pathname === "/people");
    await as("people/cy", "/v1/do/member.place", { agent: name, stands: "team" });
    await load(`/${name}`);
  });
  await step("a better handbook waits, and the approved one goes on to count", async () => {
    await seat(name, 1, "# Role\n\nBuys everything.\n", 'place = "writes"\n');
    await load(`/${name}`);
    await until("it waits", () => text().includes("A new version of its handbook or its skills waits for a yes. Until then the old one counts."));
    is("the new words stand on its page with the button that is the new yes", text().includes("Buys everything") && named("Open its program — you agree to this handbook"));
    is("the old tools", (await tools()).includes("shell: no"));
    await load(`/w/${name}`);
    await until("the new words", () => text().includes("Buys everything") && named("Yes") && !named("Yes").disabled);
    await until("whose rights those are, and where the new ones stand", () => ["Version 1, which counts now", "It writes nothing", "This version changes that"].every((words) => about("What it may do").includes(words)) && /place = "(new: )?writes"/.test(text()));
    await click("What changed since version 1");
    await until("what changed is marked", () => inOrder("del, .was, .gone", one("#main")).some((it) => it.textContent.includes("Buys seeds")));
    const more = { "AGENTS.md": await file("# Role\n\nBuys everything.\n"), "agent.toml": await file('place = "writes"\n'), "scripts/pay.py": await file("print('Eve')\n") };
    await push("agents/writer", [{ key: name, saw: 2, artifact: { _artifact: { title: "The buyer", body: { folder: more } } } }]);
    await load(`/w/${name}`);
    const third = await until("a file that nobody opened yet is named", () => all("#main summary").find((it) => it.textContent.startsWith("scripts/pay.py")));
    is("it says that it is new", third.textContent.includes("new"));
    third.click();
    await until("its words", () => text().includes("print('Eve')"));
  });
  await step("the rule of a folder can be read, and the settings of the space list it", async () => {
    const parts = [{ path: "Notes/Weekly", to: "notes/weekly", files: 1200 }];
    await suggest(parts, [{ path: "Notes/Keys", why: `It holds keys ${EVIL}` }]);
    await load("/today");
    await click("acme");
    (await until("the settings", () => all("[role=menuitem]").find((it) => it.textContent.startsWith("Settings of this space")))).click();
    const row = await until("the folder", () => [...one("[role=dialog]").querySelectorAll("a")].find((it) => it.pathname.endsWith("/w/sys/folders/shop")));
    is("it waits", await until("how it stands", () => text("[role=dialog]").includes("The folder “shop”") && text("[role=dialog]").includes("What comes in waits for a yes")));
    row.click();
    await until("in words", () => region("What comes in"));
    is("what comes in and what stays out", ["Notes/Weekly", "Notes / Weekly", "1,200", "What stays out", "Notes/Keys", "It holds keys", "<img src=x"].every((words) => text().includes(words)) && !ran);
    is("not as it is stored", !text().includes("{"));
    is("its title in words", text("h1") === "The folder shop");
    const back = () => region("What the program holds back")?.textContent ?? "";
    is("no numbers is not the same as nothing", back().includes("does not say") && !back().includes("Nothing"));
    const rule = [parts, [{ path: "Notes/Keys", why: `It holds keys ${EVIL}` }]];
    await suggest(...rule, [{ why: "key", count: 2 }, { why: "ignored", count: 1200 }, { why: "too_large", count: 1 }], 1);
    await load("/w/sys/folders/shop", 375);
    await until("how many and why", () => ["2 look like keys", "1,200 are ignored by Git", "1 is too large", "names stay on that computer", "factkeep folder look"].every((words) => back().includes(words)));
    is("nothing is cut off", page.documentElement.scrollWidth <= 375);
    await suggest(...rule, [], 2);
    await load("/w/sys/folders/shop");
    await until("it found nothing", () => back().includes("Nothing in these parts"));
    is("the yes says how many files come in", region("Your yes").textContent.includes("these 1,200 files come in"));
    await click("Yes");
    await until("approved", () => text().includes("You said yes"));
  });
  await step("a second version of a rule says in words what changed", async () => {
    const weekly = { path: "Notes/Weekly", to: "weekly", files: 1210 };
    await suggest([weekly, { path: "Plans", to: "plans", files: 7 }], [{ path: "Drafts", why: `Half done ${EVIL}` }], [], 3);
    await load("/w/sys/folders/shop", 375);
    const changes = () => text('[aria-label="What changed"]');
    await until("the changes", () => changes().includes("Plans"));
    is(`where it goes, how much, what is new and what stays out: ${changes()}`, ["Notes/Weekly", "goes to weekly", "1,210", "1,200", "Plans", "Drafts", "Notes/Keys"].every((words) => changes().includes(words)));
    is("not as it is stored", !text().includes("{") && !text().includes("_folder") && !ran);
    is("who keeps it, as people say it", text().includes("Kept in step by writer") && !text().includes("agents/writer"));
    is(`nothing is cut off: ${cutOff().join("; ")}`, !cutOff().length);
    await click("How it is stored");
    await until("all that is stored", () => region("What is stored") && text().includes("_folder"));
  });
  await step("a rule that this page cannot tell in words says so before the yes", async () => {
    await as("agents/writer", "/v1/store/commit", { writes: [{ key: "sys/folders/odd", fact: { value: { _folder: { parts: [{ path: "Notes", to: "odd", files: 2 }], out: [], kept_by: "agents/writer" } }, kind: "asserted", status: "proposed" } }], expected: [{ key: "sys/folders/odd", version: null }] });
    // The server takes no such rule today. A later one may know more than this page.
    await load("/today");
    const ask = view.fetch.bind(view);
    view.fetch = async (to, more) => {
      const answer = await ask(to, more);
      if (!String(to).includes("/content?")) return answer;
      return new view.Response((await answer.text()).replace('"parts":', '"also_sends":"everything","parts":'), { status: answer.status, headers: answer.headers });
    };
    (await until("the rule", () => lines(region(WAITS)).find((it) => /odd/i.test(it.textContent)))).querySelector("a").click();
    await click("Open");
    await until("more than it knows", () => text("#main [role=alert]").includes("also_sends"));
  });
  await step("work is given from the page of an agent that does tasks", async () => {
    await load(`/${name}`);
    is("one that only sees gets none", !named("Give work"));
    await click("More");
    is("nothing to give", (await until("the menu", () => choices().length && choices())).every((it) => !it.textContent.startsWith("Give work")));
    await press("Escape");
    await seat("agents/packer", null, "# Role\n\nPacks.\n", 'place = "writes"\nwindow = false\n');
    await load("/agents/packer");
    is("not before the yes", !named("Give work"));
    await as("people/cy", "/v1/team/review", { key: "agents/packer", saw: 1, act: "approve" });
    await load("/agents/packer");
    await giveFromMenu("packer");
    await giveWork("Pack the peas");
    is("whose it is", text("h1") === "Pack the peas" && isFor("packer"));
  });
  await step("someone who only reads sees all of it, and nothing to press", async () => {
    await set({ who: "people/bo" });
    await load(`/${name}?at=handbook`);
    await until("the words", () => about("Handbook").includes("Buys everything"));
    await load(`/${name}`);
    is("no way to change it", !named("More") && !named("Start it") && !named("Give work") && !named("Open its program") && !named("Open its program — you agree to this handbook") && !named("Read it and decide"));
    is("no button to start or open it", all("#main .deep-head button, #main .deep-head a.button").length === 0);
    await load("/agents/nobody-here");
    await until("an unknown one says so", () => text().includes("There is no agent with the name nobody-here"));
  });
}

// ---- The whole journey ----

/** From the first link to the journal, on a server where nobody has a space yet. `journey.rs` plays the agents, and this
    is the person. Everything the person does, they do in the app. */
async function journey(step) {
  const go = async (part, given = {}) => {
    const answer = await fetch(`/walk/journey/${part}`, { method: "POST", body: JSON.stringify(given) });
    const said = await answer.json();
    if (said.failed) throw new Error(said.failed);
    return said;
  };
  // The agents print addresses of the server itself, and this browser goes through the door.
  const inside = (address) => address.replace(/^https?:\/\/[^/]+/, "");
  let space, pages, start;
  const turned = () => { [page, view] = [frame.contentDocument, frame.contentWindow]; };
  const approve = async (address, words) => {
    await load(inside(address));
    await until(`it shows ${words}`, () => words.every((one) => text().includes(one)));
    await until("all of it was there to read", () => named("Yes") && !named("Yes").disabled);
    await click("Yes");
    await until("approved", () => text().includes("You said yes"));
  };
  /** The rows of one part of Today. */
  const today = async (part) => {
    await load(`${space}/today`);
    return lines(region(part)).map((row) => ({ words: line_(row), to: row.querySelector("a").getAttribute("href"), press: () => row.querySelector("a").click() }));
  };
  const nothingWaits = async () => !(await today(WAITS)).length && region("Nothing waits for you");
  const startOf = async (name) => {
    await load(`${space}/agents/${name}?start`);
    return until("the text to paste", () => text("#main .paste"));
  };
  const file = async (path) => (await go("file", { path })).text;
  const give = async (words, agent) => {
    await load(`${space}/${agent}`);
    await giveFromMenu(agent.slice("agents/".length));
    return giveWork(words);
  };
  /** Opens what an agent finished, where a person says yes or no to it. */
  const openResult = async (words) => {
    const one_ = (await today(WAITS)).find((it) => it.words.includes(words));
    is(`it waits: ${words}`, one_);
    one_.press();
    return until("all about it", () => one(".review-main .why") && one(".review-main"));
  };

  /** The steps on the page of the space: which are done, and the words of all. */
  const steps = async () => {
    await load(`${space}/pages`);
    await until("the pages", () => one('[aria-label="Who is here"]') && one(".pages-here"));
    // When all of them are done the card is gone, and nothing says that it does not come.
    await until("the steps", () => setUp().length, 1500).catch(() => null);
    return { done: setUp().map((it) => isDone(it)).map(Number).join(""), words: setUp().map((it) => it.textContent).join(" ") };
  };
  const setUp = () => lines(region("Set up Larkmoor Seeds"));
  const isDone = (it) => it.querySelector("h3").textContent.endsWith(", done");
  /** The step that comes next is the only one that leads anywhere. */
  const nextLink = () => setUp().find((it) => !isDone(it))?.querySelector("a");

  /** White, with a line around it, and of all numbers only the one that comes next stands on blue. */
  const isDrawn = () => {
    const card = region("Set up Larkmoor Seeds");
    const styled = (it) => view.getComputedStyle(it);
    const ground = styled(nextLink()).backgroundColor;
    const { backgroundColor, borderTopWidth, borderRadius } = styled(card);
    return backgroundColor === "rgba(0, 0, 0, 0)" && borderTopWidth === "1px" && borderRadius === "12px"
      && setUp().filter((it) => styled(it.querySelector("[aria-hidden]")).backgroundColor === ground).map((it) => setUp().indexOf(it)).join() === "1";
  };

  await step("the link of the terminal makes the first space", async () => {
    const { link } = await go("link");
    await show(link);
    type(await until("the form", () => one("#name")), "Ana");
    type(one("#space"), "Larkmoor Seeds");
    await click("Make the space");
    await until("it is ready", () => { turned(); return text("h1") === "Larkmoor Seeds is ready"; });
    start = all("pre").map((it) => it.textContent).find((words) => words.includes("factkeep start admin"));
    is("no key in what is pasted", !start.includes("fk_"));
    const [now, later] = await until("the buttons", () => named("Copy your key") && [named("Copy the text for admin"), named("Copy your key")]);
    is("each has its own Copy", now && later && now !== later);
    is("the text for now comes before the key for later", (now.compareDocumentPosition(later) & 4) !== 0 && page.body.textContent.includes("For later"));
    now.click();
    await until("it says so", () => /Copied|is selected/.test(text("[role=status]")));
    for (const width of [375, 1100]) {
      frame.style.width = `${width}px`;
      const cut = cutOff();
      is(`the first page is whole at ${width} pixels: ${cut.slice(0, 5).join("; ")}`, !cut.length);
    }
    const drawn = (what, name) => view.getComputedStyle(one(what))[name];
    is("the page has the look of the door", drawn("h1", "fontSize") === "32px" && drawn(".pic", "width") === "64px" && drawn("form button", "borderRadius") === "9px");
    named("Open Larkmoor Seeds").click();
    await until("the space", () => { turned(); return page.location.pathname.startsWith("/s/") && one("#main"); });
    space = /^\/s\/[^/]+/.exec(page.location.pathname)[0];
  });
  await step("admin shows a code, and the person lets it in", async () => {
    const { page: where, code } = await go("paste", { window: "admin", text: start });
    await load(inside(where));
    if (!codeBox()) await click("Let it work in a window of my own");
    type(await until("the box", codeBox), code);
    await click("Go on");
    await click("Yes, let it in");
    await until("it is in", () => text("#main").includes("The computer is in"));
    const { done, words } = await steps();
    is(`the page of the space says what comes next: ${done} ${words}`, ["0000", "1000"].includes(done) && /Start admin/.test(words));
  });
  await step("admin suggests what comes in, and nothing has left the folder", async () => {
    pages = await go("admin-looks");
    // Nobody presses anything: the page looks again by itself.
    await until("admin is in", () => nextLink()?.textContent === "Read what comes in");
    const yes = await today(WAITS);
    const has = (words) => yes.filter((one) => one.words.includes(words)).length;
    is(`four things wait for a yes: ${JSON.stringify(yes)}`, yes.length === 4 && has("admin prepared this agent. Is its handbook right?") === 3 && has("admin suggested what comes in") === 1);
    await load(`${space}/start`);
    const next = await steps();
    is(`the next step leads to the folder: ${next.done} ${next.words}`, next.done === "1000" && nextLink().getAttribute("href") === inside(pages.rule));
    is("one white card, with the next number on blue", isDrawn());
    await load(`${space}/pages/readme`);
    await until("nobody wrote there", () => one("#title") && !text("#doc").includes("Readme"));
  });
  await step("a person says yes to the folder, and its pages are there", async () => {
    await approve(pages.rule, ["Handbook", "Kept in step by admin", "files come in and stay in step"]);
    await go("folder-yes");
    const { done, words } = await steps();
    is(`the pages are in, and the agents come next: ${done} ${words}`, done === "1110" && ["reporter", "penna", "stock"].every((name) => words.includes(name)) && /weekly report/.test(words));
    await load(`${space}/pages`, 375);
    await until("the steps", () => setUp().some((it) => it.textContent.includes("reporter")));
    is(`the steps are whole on a phone: ${cutOff().slice(0, 5).join("; ")}`, !cutOff().length);
    // The page moves softly, and this looks before it has arrived.
    page.documentElement.style.scrollBehavior = "auto";
    await tabThrough(`${space}/pages`);
    is("only the agents wait now", (await today(WAITS)).length === 3);
    await load(`${space}/pages`);
    await lookedFor("a bit salty");
    (await until("the page", () => inOrder("a", finding()).find((it) => it.querySelector("bdi")?.textContent === "Black Krim"))).click();
    await until("its text", () => /^340(\D|$)/.test(property("Stock g")?.textContent.trim()));
    await until("where it comes from", () => text().includes("Saved in the folder larkmoor"));
    is(`what its program always writes is no news: ${text("#yes")}`, !text().includes("From the folder"));
  });
  await step("a change in the folder comes into the page", async () => {
    const path = "varieties/Black Krim.md";
    await go("save", { path, text: (await file(path)).replace("stock_g: 340", "stock_g: 310") });
    // Whoever may write has it at once.
    await until("the new number", () => /^310\s*was 340, changed .*by the folder/.test(property("Stock g")?.textContent.trim()), 30000);
  });
  await step("a person reads each handbook and says yes, and one agent begins on trial", async () => {
    for (const [name, job] of [["reporter", "weekly report"], ["penna", "newsletter"], ["stock", "suppliers"]]) {
      await approve(pages.agents[name], ["What I ask first", job]);
    }
    await load(`${space}/people`);
    is("each has its job", /weekly report/.test(text()));
    lines().find((it) => hasLabel(it, "reporter")).querySelector("a").click();
    await until("the page of the agent", () => page.location.pathname === `${space}/agents/reporter`);
    await load(`${space}/agents/reporter?at=handbook`);
    await until("its handbook", () => region("Handbook")?.textContent.includes("What I ask first"));
    await load(`${space}/agents/reporter`);
    await click("More");
    (await until("the menu", () => choices().find((it) => it.textContent.startsWith("Put it on trial")))).click();
    await until("it is on trial", () => text().includes("On trial, 0 of 5 good"));
    is("nothing waits", await nothingWaits());
  });
  await step("the agents begin with one text", async () => {
    // One text is from the server, for any computer. The other is from admin, for this one.
    const texts = [["reporter", await startOf("reporter")], ["penna", pages.text.replace("NAME", "penna")]];
    for (const [name, words] of texts) {
      const { order } = await go("paste", { window: name, text: words });
      is("its own order", order.includes(`# Order: be agents/${name}`) && order.includes("What I never do"));
      const { done } = await steps();
      is(`the steps go away with the last start: ${done}`, done === (name === "penna" ? "" : "1110"));
    }
  });

  let report;
  await step("work wakes an agent, and its first result waits as a draft", async () => {
    // A program of the person asks for this one, and it needs no yes. So it is the trial alone that asks for one.
    const work_ = { name: "report", title: "Report of week 48", goal: "Write the weekly report into `trials/2026/week-48.md`, on one page.", after: [], for: "agents/reporter" };
    const made = await fetch(`${space}/v1/do/task.assign`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ tasks: [work_] }) });
    is(`it is made: ${made.status}`, made.ok);
    report = `${space}${addressOf((await made.json()).tasks[0])}`;
    await load(`${space}/tasks?for=agents/reporter`);
    await until("the list stays in its space", () => page.location.pathname.startsWith(space) && tasks_().length === 1);
    const { task, said } = await go("wakes", { window: "reporter", as: "week-48", text: "# Week 48\n\nThe beds are empty.\n", note: "Nobody weighed the peas" });
    is(`it knows of the trial: ${task} ${said}`, task.includes("You are on trial") && said.includes("is a draft"));
    const [waiting] = await today(WAITS);
    is("it says where it goes", waiting.words.includes("reporter finished") && waiting.words.includes("goes to Trials / 2026 / Week 48"));
    is("not there yet", await file("trials/2026/week-48.md") === null);
  });
  await step("with the yes it finds its place, also in the folder", async () => {
    const draft = await openResult("Week 48");
    is(`where it goes: ${draft.textContent}`, draft.textContent.includes("Goes to"));
    await until("all its words", () => text(".review-main").includes("The beds are empty"));
    (await until("a yes", yesNow)).click();
    await until("it is said", () => text().includes("You said yes"));
    await load(`${space}/pages/trials/2026/week-48`);
    await until("the page", () => text().includes("The beds are empty"));
    await until("the file", async () => await file("trials/2026/week-48.md") === "# Week 48\n\nThe beds are empty.\n", 30000);
    await load(`${space}/agents/reporter`);
    await until("one of them is good", () => text().includes("On trial, 1 of 5 good"));
    // A person can decide before they read all five: the trial panel waits in the settings.
    await load(`${space}/agents/reporter?at=settings`);
    await until("the trial panel", () => one("#try"));
    await click("Take it into the team");
    await until("in the team", () => !one("#try") && text().includes("Give work"));
  });
  await step("a no wakes the agent again with the words of the person", async () => {
    const goal = "Write a note about frost into `notes/frost.md`.";
    await give(goal, "agents/penna");
    const words = { window: "penna", note: "Nothing is open" };
    await go("wakes", { ...words, as: "frost", text: "# Frost\n\nIt is cold.\n" });
    await openResult("Frost");
    await click(/^No, and say why/);
    type(await until("the box", () => one(".review-main textarea")), "Say which beds");
    await click("Send back");
    await until("it went back", () => text().includes("Went back with your note"));
    const again = await go("wakes", { ...words, as: "frost-again", text: "# Frost\n\nCover beds 2 and 3.\n" });
    is("it reads why", again.task.includes("Say which beds"));
    await openResult("Frost");
    (await until("a yes", yesNow)).click();
    await until("it is said", () => text().includes("You said yes"));
    await load(`${space}/pages/notes/frost`);
    await until("the second one", () => text().includes("Cover beds 2 and 3"));
  });
  await step("a question in a comment is answered beside admin", async () => {
    const at = "varieties/black-krim";
    const asked = () => one(".cs .th");
    await load(`${space}/pages/${at}`);
    const box = await until("the line", () => one('[aria-label="Add a comment"]'));
    // Whom one can ask comes a moment after the line, and is offered at the next letter.
    (await until("who can answer", () => (type(box, "@st"), type(box, "@sto"), all("[role=option]").find((it) => it.textContent.startsWith("stock"))))).click();
    const line = await until("the name", () => one('[aria-label="Add a comment"]').value === "@stock " && one('[aria-label="Add a comment"]'));
    type(line, "@stock How many grams do we have?");
    line.dispatchEvent(new view.KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    await until("it stands there", () => asked()?.textContent.includes("How many grams"));
    const { order } = await go("helps");
    is("admin does not see the question", !order.includes("grams"));
    const told_ = (await today(NEW)).find((one) => one.words.includes("Answered your question"));
    is("Today says so", told_);
    told_.press();
    await until("the newest number", () => page.location.pathname === `${space}/pages/${at}` && asked().textContent.includes("310 grams"));
    // The title of a page comes a moment after its link.
    await until("what it rests on", () => inOrder("a", asked()).some((it) => it.pathname.endsWith(`/pages/${at}`) && it.textContent === "Black Krim"));
  });
  await step("Today and the journal say what happened", async () => {
    is("nothing waits any more", await nothingWaits());
    const news_ = await today(NEW);
    const [folder] = news_.filter((one) => one.words.includes("The folder"));
    is(`the folder is one line: ${JSON.stringify(news_)}`, news_.filter((one) => one.words.includes("The folder")).length === 1);
    is(`a handbook that this person approved is no news: ${JSON.stringify(news_)}`, !news_.some((one) => one.words.includes("handbook")));
    const strays = news_.filter((one) => one.words.includes("admin") && one.to.includes("/pages/") && !one.to.includes("/pages/agents/"));
    is(`each page of the folder is in its line: ${JSON.stringify(strays)}`, !strays.length);
    await load(`${space}/journal`);
    const did = (by, words) => lines().some((row) => line_(row).includes(by) && row.textContent.includes(words));
    is(`the same words as Today, ${folder?.words}`, did("Brought in", "pages from the folder"));
    const number = (words) => /Brought in ([\d,]+) pages/.exec(words)?.[1];
    const told = lines().map((row) => number(row.textContent)).filter(Boolean);
    is(`one number in both, although some of these pages were opened: ${folder?.words}, ${told}`, told.length === 1 && number(folder?.words) === told[0]);
    is(`who did what: ${text().slice(0, 1500)}`, did("reporter finished", "Nobody weighed the peas") && did("penna finished", "Write a note about frost") && did("stock answered", "310 grams"));
  });
  await step("every agent still waits, and nothing left the folder that should not", () => go("end"));
}

// ---- Names, properties and a side for people ----

async function calm(step) {
  const kinds = "---\nstock_g: 340 # counted by hand\ntested: 2026-02-06\ntags: [red, \"early, big\"]\nsupplier: \"[[Stonecrop Nursery]]\"\nsize:\n  height: 2 m\nold: false\nempty:\nshop: https://example.com/krim\n" + `odd: ${JSON.stringify(EVIL)}` + "\n# keep the seed dry\n---\n\nDark.";
  const many_ = Array.from({ length: 78 }, (_, at) => document_(`plants/p${String(at).padStart(2, "0")}`, null, "---\nkind: tomato\nshape: round\nstatus: for sale\nstock: 3\ntested: 2026-02-06\nfrom: here\nto: there\nweight: 12\nheight: 12\ntags:\n---\nx", `Plant ${at}`));
  for (let at = 0; at < many_.length; at += 40) await push("people/di", many_.slice(at, at + 40));
  await push("people/di", [document_("plants/p99/krim", null, kinds, "Black Krim"), document_("suppliers/stonecrop", null, "Seeds", "Stonecrop Nursery"),
    document_("price-lists/spring", null, "x", "Spring"), document_("prices", null, "x", "Price lists"), document_("trials/2026-02/one", null, "x", "One")]);
  await push("agents/writer", [document_("notes/north", null, "x", "North")]);

  await step("each property has its name and its value, always open, and a link leads to its page", async () => {
    await load("/pages/plants/p99/krim");
    await until("all of them", () => property("Supplier")?.textContent.includes("Stonecrop Nursery"));
    is("no box to open, and no code", !one(`${PROPERTIES} details, ${PROPERTIES} pre`));
    const values = Object.fromEntries(propertyNames().map((name) => [name, valueText(name).replaceAll("\u00a0", " ")]));
    is(JSON.stringify(values), ["340", "6 Feb 2026", "Stonecrop Nursery", "No"].join() === ["Stock g", "Tested", "Supplier", "Old"].map((name) => values[name]).join() && "Empty" in values);
    is(`each of several: ${values.Tags}`, ["red", "early, big"].every((words) => hasExactly(`${PROPERTIES} .prop`, words)));
    is("two levels, as they are written", values.Size === "height: 2 m");
    is("notes too", ["stock_g: 340 # counted by hand", "# keep the seed dry"].every((words) => text(PROPERTIES).includes(words)));
    is("words stay words", values.Odd.includes("<img") && !ran && !one(`${PROPERTIES} img`));
    // The value itself is the way.
    const way = (name) => property(name).querySelector("a");
    is("an address outside waits for a press", way("Shop").href === "https://example.com/krim" && way("Shop").target === "_blank");
    is("and what only looks like one leads nowhere", !way("Odd"));
    way("Supplier").click();
    await until("that page", () => text("h1") === "Stonecrop Nursery");
  });
  await step("people have names, an agent has a mark, and a press says the name for programs", async () => {
    const wanted = { "people/ana": "you", "agents/ana": "ana (agent)", ana: "ana", "people/ana-b": "Ana B", "people/ana/b": "Ana / B", "people/a--b": "A--b", "people/a-": "A-", "people/a": "A", "people/you": "people/you", "agents/you": "you (agent)", "people/2-3": "2-3", "people/2/3": "2 / 3" };
    for (const [name, words] of Object.entries(wanted)) {
      await load(`/journal?${new URLSearchParams({ by: name })}`);
      const chosen = await until("the choice", () => all("#main button").find((it) => it.textContent.startsWith("Only ")));
      is(`${name} is called ${chosen.textContent}`, chosen.textContent === `Only ${words}`);
    }
  });
  await step("an empty column waits to be asked for, and the names stay while a wide table moves", async () => {
    await load("/pages/plants");
    await until("the table", () => all("#main .coll tbody tr").length > 50);
    is(`the empty ones are not there: ${columns_()}`, !columns_().includes("Empty") && columns_().includes("Kind"));
    const holder = [...all("#main .coll *")].find((it) => it.querySelector("table") && ["auto", "scroll"].includes(view.getComputedStyle(it).overflowX));
    is("it moves by itself", holder.scrollWidth > holder.clientWidth);
    holder.scrollLeft = 99999;
    await pause(60);
    is("the name stays", Math.abs(one("#main .coll tbody").querySelector("th, td").getBoundingClientRect().left - holder.getBoundingClientRect().left) < 2);
  });
  await step("a column that no page fills is there after a press", async () => {
    await load("/pages/price-lists");
    await push("people/di", [document_("price-lists/summer", null, "---\nprice: 3\ntags:\nmore: []\n---\nx", "Summer")]);
    await until("the filled one", () => columns_().join() === "Name,Price");
    await click("Properties");
    const empty = await until("the empty ones", () => all("[role=menu] *").filter((it) => !it.children.length && it.textContent === "Empty on every page"));
    is("both", empty.length === 2);
    await press("Escape");
  });
  await step("a phone is wide enough for all of it", async () => {
    for (const path of ["/pages/plants/p99/krim", "/pages/plants", "/today", "/journal"]) {
      await load(path, 375);
      await until("it is there", () => one("h1"));
      is(`nothing is cut off in ${path}: ${cutOff().slice(0, 5).join("; ")}`, !cutOff().length);
    }
  });
  await step("a press beside the menu of the space closes it", async () => {
    await load("/pages");
    const opener = await until("its button", () => one("#side .space"));
    opener.click();
    await until("open", () => one("[role=menu]")?.checkVisibility());
    for (const kind of ["pointerdown", "mousedown", "pointerup", "mouseup", "click"]) one("h1").dispatchEvent(new view.PointerEvent(kind, { bubbles: true, pointerType: "mouse" }));
    await until("closed", () => !one("[role=menu]"));
  });
}

// ---- The face of a page, names, times, and what stands first ----

async function faces(step) {
  const seed = (at, status, more = "") => document_(`plants/p${at}`, null, `---\nstatus: ${status}\nstock_g: ${at}\nstock kept: here\n${more}---\n\nx`, `Plant ${at}`);
  await push("people/di", [seed(1, "for sale", "icon: \"🍅\"\n"), seed(2, "for sale", `icon: ${JSON.stringify(EVIL)}\n`), seed(3, "sold out", "icon: person\n"), seed(4, "sold out", "stock-g: 2\nicon: A\n"),
    document_("shop", null, "---\nstatus: for sale\n---\nx", "Shop"), document_("notes/north", null, "Words. ".repeat(20), "North"), document_("people/cy", null, "x", "About Cy"),
    ...Array.from({ length: 30 }, (_, at) => document_(`long/n${at}`, null, "x", `Long ${at}`))]);
  await push("people/di", [{ key: "notes/prices", saw: null, artifact: { _artifact: { title: "Prices", body: { table: { columns: ["a"], rows: [["1"]] } } } } }]);
  await seat("agents/checker", null, `# Role\n\nBuys seeds in spring. ${EVIL}\n\n## Rules\n\nNever pays twice.\n`, 'place = "writes"\nwindow = true\n');

  await step("a value that repeats has a quiet color, always the same, and its word stands there", async () => {
    await load("/pages/plants/p1");
    const quiet = await until("its word, on a ground", () => groundOf("for sale", property("Status")));
    is("a number has none", !groundOf("1", await until("its name", () => property("Stock g"))));
    await load("/pages/plants");
    const at = (words) => groundOf(words, one("#main .coll table"));
    await until("the table", () => at("for sale") && at("sold out"));
    is(`the same everywhere: ${quiet}, ${at("for sale")}, ${at("sold out")}`, at("for sale") === quiet && at("sold out") !== quiet);
  });
  await step("each quiet color can be read, in light and in dark", async () => {
    const light = ([r, g, b]) => [r, g, b].map((part_) => part_ / 255).map((part_) => part_ <= 0.04045 ? part_ / 12.92 : ((part_ + 0.055) / 1.055) ** 2.4).reduce((sum, part_, at) => sum + part_ * [0.2126, 0.7152, 0.0722][at], 0);
    const hex = (it) => [1, 3, 5].map((at) => parseInt(it.trim().slice(at, at + 2), 16));
    const rules = [...page.styleSheets].flatMap((sheet) => [...sheet.cssRules]);
    const styles = rules.filter((rule) => rule.selectorText === ":root").map((rule) => rule.style);
    for (const [at, name] of ["light", "dark"].entries()) {
      // Each color of the design has one word for the light and one for the dark.
      const value = (what) => {
        const short = styles.map((style) => style.getPropertyValue(what)).find(Boolean).match(/#[0-9a-f]+/gi)[at];
        return short.length === 4 ? `#${[...short.slice(1)].map((one) => one + one).join("")}` : short;
      };
      const ink = light(hex(value("--ink")));
      const tones = [...new Set(rules.map((rule) => /^\.tone-([a-z]+)$/.exec(rule.selectorText ?? "")?.[1]).filter(Boolean))];
      is(`all of them: ${tones}`, tones.length === 8);
      for (const tone of tones) {
        const ground = light(hex(value(`--${tone}`)));
        const contrast = (Math.max(ink, ground) + 0.05) / (Math.min(ink, ground) + 0.05);
        is(`${name} ${tone} has ${contrast}`, contrast >= 7);
      }
    }
  });
  await step("a property is called in words, and two that would look the same as they are written", async () => {
    await load("/pages/plants/p1");
    await until("the words", () => propertyNames().join() === "Status,Stock g,Stock kept");
    await load("/pages/plants/p4");
    await until(`both as they are: ${propertyNames()}`, () => propertyNames().join() === "Status,stock_g,Stock kept,stock-g,Icon");
    await load("/pages/plants");
    await until(`the same in a table: ${columns_()}`, () => ["Status", "stock_g", "Stock kept", "stock-g"].every((name) => columns_().includes(name)));
  });
  const [task, short] = await assign([{ ...work("Write `week 48`"), name: "a", goal: "# Write `week 48`\n\nPut it into `trials/week-48.md`, on one page.", for: "agents/checker" }, { ...work("Only this"), name: "b", goal: "Only this", for: "agents/checker" }]);
  await step("a task says its first line once, draws code as code, and has no name for programs in sight", async () => {
    await load(addressOf(task));
    is("the title", text("h1") === "Write week 48" && text("h1 code") === "week 48");
    const goal = text('[aria-label="What to do"]');
    is(`once: ${goal}`, !goal.includes("week 48") && goal.includes("Put it into trials/week-48.md, on one page.") && text('[aria-label="What to do"] code') === "trials/week-48.md");
    const isShown = () => all("#main *").some((it) => it.textContent === task && it.checkVisibility());
    is("no name for programs", !isShown());
    is("no backtick anywhere", !page.body.textContent.includes("`") && !page.title.includes("`"));
    await load("/tasks");
    is("not in the list either", tasks_().some((it) => it.textContent.includes("week 48")) && !text().includes("`"));
    await load(addressOf(task));
    await click("Its name for an agent");
    await until("after a press", isShown);
    await load(addressOf(short));
    is("nothing is left to say", !one('[aria-label="What to do"]'));
  });
  await step("an agent that never started is started first, and later its handbook and its work come first", async () => {
    await as("people/cy", "/v1/team/review", { key: "agents/checker", saw: 1, act: "approve", unmoved: [] });
    await load("/agents/checker");
    await until("first the start", () => named("Open its program") && text().includes("Ready"));
    is("no name for programs", !text().includes("agents/checker"));
    const { held } = await as("agents/checker", "/v1/team/claim", { task: short });
    await push("agents/checker", [document_("plants/new", null, "x", "New plant")], { held, done: true, note: "Bought" });
    await load("/agents/checker");
    await until("then the work", () => region("Lately").textContent.includes("New plant") && text().includes("Here") && all("#main .its-space a").some((it) => it.textContent.includes("Handbook")));
    await load("/agents/checker?at=handbook");
    const book = () => text(".handbook");
    await until("all of the book", () => book().includes("Buys seeds in spring.") && book().includes("Never pays twice.") && !ran);
  });
  await step("what someone did has a time that people say, and the whole one for whoever asks", async () => {
    await load("/journal");
    const time = () => inOrder("time", lines()[0])[0];
    await until("an act", time);
    const told_ = () => time().textContent;
    is(`now: ${told_()}`, /^(just now|\d+ min ago)$/.test(told_()));
    const at = Date.parse(time().dateTime);
    const whole = time().title;
    is("the whole one", /^\d+ \w+ \d{4}, \d\d:\d\d$/.test(whole));
    const later = async (moment, right) => {
      view.Date.now = () => moment;
      all("#side a").find((it) => it.textContent.startsWith("Today")).click();
      await until("Today", () => page.location.pathname === "/today" && text("h1") !== "Journal");
      await click("Journal");
      await until("the journal", () => text("h1") === "Journal" && time());
      is(`later it is ${told_()}`, right.test(told_()) && time().title === whole);
    };
    await later(at + 5 * 60000, /^5 min ago$/);
    await later(at + 2.5 * 3600000, /^2 h ago$/);
    const night = new Date(at);
    night.setDate(night.getDate() + 1);
    night.setHours(23, 59, 59, 0);
    await later(night.getTime(), new RegExp(`^yesterday, ${whole.slice(-5)}$`));
    await later(at + 9 * 86400000, /^\d+ \w+( \d{4})?$/);
  });
  await step("a phone is wide enough for all of it", async () => {
    for (const path of ["/pages/plants/p1", "/pages/plants", "/agents/checker", addressOf(task)]) {
      await load(path, 375);
      await until("it is there", () => one("h1"));
      is(`nothing is cut off in ${path}: ${cutOff().slice(0, 5).join("; ")}`, !cutOff().length);
    }
  });
}

// ---- The start ----

(async () => {
  const walks = { together, output, stored, warnings, facts, texts, logins, beginning, scopes, tips, plugins, away, restarted, many, narrow, look, spaces, today, yes, attacks, agent, journey, calm, faces };
  let steps = 0;
  const step = async (name, run) => {
    try { await run(); } catch (error) { throw new Error(`${name} — ${error.message}. The page says: ${text().replace(/\s+/g, " ").slice(0, 700)}`); }
    steps += 1;
    await tell("/say", { step: name });
  };
  try {
    await walks[location.search.slice(1)](step);
    await tell("/say", { done: steps });
  } catch (error) {
    await tell("/say", { failed: error.message });
  }
})();
