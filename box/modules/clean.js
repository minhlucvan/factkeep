const { kindOf } = globalThis.inside;

export const clean = (look) => kindOf("clean", look, (value) => value);
