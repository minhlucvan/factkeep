/** Turns the sizes of letters in a style from pixels into rem, and nothing else.
 *
 * The style of the design has them in pixels. In rem they give the same pixels at the usual size of 16, and grow with the
 * size that a person set in the browser. */
export const inRem = (css: string): string => css.replace(/(font(?:-size)?:[^;}]*?)(\d*\.?\d+)px/g, (_, before: string, size: string) => `${before}${Number(size) / 16}rem`);
