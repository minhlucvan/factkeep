const { kindOf, mustBeList, show } = globalThis.inside;

export const extract = (look) =>
  kindOf("extract", look, (facts, { item }) => {
    const names = new Set();
    for (const one of mustBeList(facts, "extract")) {
      const { name, quote, at } = one ?? {};
      if (typeof quote !== "string" || !quote || item.text.slice(at, at + quote.length) !== quote) throw new Error(`extract: the quote ${show(quote)} of ${show(name)} does not stand in the item at ${show(at)}. Make the fact with \`fact\` of box:facts, from what was read`);
      if (names.has(name)) throw new Error(`extract: the name ${show(name)} is there twice. Number them, such as price-1`);
      names.add(name);
    }
    return facts;
  });
