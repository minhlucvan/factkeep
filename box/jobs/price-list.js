import { extract } from "box:extract";
import { fact, key } from "box:facts";
import { amounts } from "box:read";
import { lines } from "box:text";

export default extract(({ item }) => {
  let from = 0;
  return lines(item.text).flatMap((line) => {
    const at = item.text.indexOf(line, from);
    from = at + line.length;
    const [weight, price] = [["g", "kg"], ["EUR"]].map((units) => amounts(line, { decimal: "," }).find(({ unit }) => units.includes(unit)));
    if (!weight || !price) return [];
    const tea = line.slice(0, weight.at).trim();
    return [fact(key(tea), { ...price, at: at + price.at }, { text: `${tea}, ${weight.quote}` })];
  });
});
