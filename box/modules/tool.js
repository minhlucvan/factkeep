const { kindOf, mustBeList, show } = globalThis.inside;

export const tool = (look) =>
  kindOf("tool", look, (answer, input) => {
    if (typeof answer?.report !== "string") throw new Error(`tool: the answer needs a \`report\`, which is a text, and it is ${show(answer)}`);
    const given = new Set([...(input.facts ?? []), ...(input.inputs ?? []).flatMap((one) => one.facts)].map((one) => one.key));
    const facts = mustBeList(answer.facts ?? [], "tool");
    for (const one of facts) {
      if (!Array.isArray(one?.rests_on) || !one.rests_on.length) throw new Error(`tool: the fact ${show(one?.name)} does not say in \`rests_on\` which facts it came from`);
      const other = one.rests_on.find((key) => !given.has(key));
      if (other !== undefined) throw new Error(`tool: the fact ${show(one.name)} says that it rests on ${show(other)}, which was not in the input`);
    }
    return { ...answer, facts };
  });
