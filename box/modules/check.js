const { kindOf, reason, answers, show } = globalThis.inside;
const { make, must } = answers();

export const check = (look) => kindOf("check", look, must("check", "yes(), no(why) or unsure(why)"));

export function yes(...words) {
  if (words.length) throw new Error(`yes: it takes no words, and got ${show(words[0])}. If something is open, answer unsure(why)`);
  return make({ answer: "yes" });
}
export const no = (why) => make({ answer: "no", why: reason(why, "no") });
export const unsure = (why) => make({ answer: "unsure", why: reason(why, "unsure") });
