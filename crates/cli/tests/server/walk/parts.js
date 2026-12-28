// What a person cannot read or reach on this page, for `parts.rs`.
(() => {
  const wrong = [];
  const parts = (color) => {
    // A mixed color comes as `color(srgb 0.5 0.5 0.5)`, from 0 to 1, and every other one from 0 to 255.
    if (!/^(rgba?|color)\((?!(?!srgb )[a-z])/.test(color)) throw new Error(`no color that this can read: ${color}`);
    const [r, g, b, a = 1] = color.match(/[\d.]+(?:e-?\d+)?/g).map(Number);
    const most = color.startsWith("color(") ? 255 : 1;
    return { rgb: [r, g, b].map((part) => part * most), a };
  };
  const bright = ({ rgb }) => {
    const [r, g, b] = rgb.map((part) => part / 255).map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const ground = (element) => {
    for (let one = element; one; one = one.parentElement) {
      const color = parts(getComputedStyle(one).backgroundColor);
      if (color.a === 1) return color;
      if (color.a > 0) wrong.push(`${one.className}: a ground that one can see through`);
    }
    return parts("rgb(255, 255, 255)");
  };
  const inSight = (element) => element.checkVisibility() && !element.closest(".unseen, :disabled, [data-disabled]");
  let read = 0;
  const words = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = words.nextNode(); node; node = words.nextNode()) {
    const element = node.parentElement;
    if (!node.data.trim() || !inSight(element)) continue;
    read++;
    const [one, two] = [bright(parts(getComputedStyle(element).color)), bright(ground(element))].sort((a, b) => a - b);
    const contrast = (two + 0.05) / (one + 0.05);
    if (contrast < 4.5) wrong.push(`"${node.data.trim().slice(0, 30)}" has ${contrast.toFixed(2)} to 1`);
  }
  // In the app only the page beside the list moves, and the window never does.
  for (const wide of [document.documentElement, document.getElementById("scroll")].filter(Boolean)) if (wide.scrollWidth > wide.clientWidth) wrong.push(`the page is ${wide.scrollWidth} wide, of ${wide.clientWidth}: ${[...wide.querySelectorAll("*")].filter((it) => it.getBoundingClientRect().right > wide.clientWidth + 1).slice(0, 6).map((it) => `${it.tagName}.${it.className} to ${it.getBoundingClientRect().right.toFixed()}`).join(", ")}`);
  for (const element of document.querySelectorAll("a, button, input, [role=menuitem], [role=option]")) {
    // A sign that nobody can come to is no target: what is around it is pressed.
    if (!inSight(element) || element.matches('[tabindex="-1"][aria-hidden="true"]')) continue;
    // A link can spread its ground over the whole line that it stands in, and then all of that line is pressed.
    const spread = getComputedStyle(element, "::after");
    // A box to tick is pressed by all of its label. One that nobody can tick is no target.
    const box = element.matches("input[type=checkbox]");
    if (box && element.disabled) continue;
    const { width, height } = spread.content !== "none" && spread.position === "absolute" ? { width: parseFloat(spread.width), height: parseFloat(spread.height) } : ((box && element.closest("label")) || element).getBoundingClientRect();
    if (Math.min(width, height) < 22) wrong.push(`"${element.textContent || element.ariaLabel}" is ${width.toFixed()} by ${height.toFixed()}`);
  }
  return { read, wrong };
})();
