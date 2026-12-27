"use strict";
// Tells `trial.rs` of each rule that the page breaks, of each error that nobody caught, and when the page is quiet.
(() => {
  let last = Date.now();
  let before = Promise.resolve();
  const say = (body) => {
    before = before.then(() => fetch("/trial/said", { method: "POST", body: JSON.stringify(body) }));
  };
  document.addEventListener("securitypolicyviolation", (event) => {
    last = Date.now();
    say({ rule: event.effectiveDirective, blocked: event.blockedURI, sample: event.sample, file: event.sourceFile, line: event.lineNumber });
  });
  addEventListener("error", (event) => say({ failed: event.message }));
  addEventListener("unhandledrejection", (event) => say({ failed: String(event.reason) }));
  const untilQuiet = () => {
    last = Date.now();
    const look = setInterval(() => {
      if (Date.now() - last < 300) return;
      clearInterval(look);
      say({ quiet: true });
    }, 50);
  };
  addEventListener("load", untilQuiet);
  addEventListener("trial-ends", untilQuiet);
})();
