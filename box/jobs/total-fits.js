import { check, yes, no } from "box:check";
import { sum, minus, times } from "box:number";

export default check(({ after }) => {
  const { lines, discount, delivery, total } = after.value;
  const wanted = minus(sum([...lines.map((line) => times(line.count, line.price)), delivery]), discount);
  const away = minus(total, wanted);
  return away === 0 ? yes() : no(`the total is ${total}, and the parts give ${wanted}: a difference of ${away}`);
});
