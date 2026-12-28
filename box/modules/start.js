const { kindOf, reason, answers, show } = globalThis.inside;
const { make, must } = answers();

export const start = (look) => kindOf("start", look, must("start", "yes(inputs) or no(why)"));

export function yes(inputs = {}) {
  if (typeof inputs !== "object" || inputs === null || Array.isArray(inputs)) throw new Error(`yes: the inputs have names, such as { tea: "green" }, and this is ${show(inputs)}`);
  return make({ answer: "yes", inputs });
}
export const no = (why) => make({ answer: "no", why: reason(why, "no") });
