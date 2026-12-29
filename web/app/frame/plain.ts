/** A line of a page without the signs of its form. A line that was cut can have the end of a pair and not its beginning. */
export const plain = (line: string): string =>
  line
    .replace(/^\s*(?:#{1,6}\s+|>\s*|(?:[-*+]|\d+[.)])\s+)+/, "")
    .replace(/^\[[ x]\]\s*/i, "")
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/\*\*|__|~~|`/g, "")
    .replace(/(^|\s)\*(\S(?:[^*]*\S)?)\*(?=\W|$)/g, "$1$2")
    .trim();
