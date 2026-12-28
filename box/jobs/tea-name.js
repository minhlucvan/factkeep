import { clean } from "box:clean";
import { times } from "box:number";
import { amounts } from "box:read";
import { fold, tidy } from "box:text";

export default clean(({ item }) => {
  const found = amounts(item.text, { decimal: ".", units: ["G", "KG"] }).find(({ unit }) => fold(unit) === "g" || fold(unit) === "kg");
  const name = tidy((found ? item.text.replace(found.quote, "") : item.text).replace(/[,()]/g, " "));
  return { name: name.toLowerCase(), grams: found ? times(found.value, fold(found.unit) === "kg" ? 1000 : 1) : null };
});
