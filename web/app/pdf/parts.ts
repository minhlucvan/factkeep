import dingbats from "pdfjs-dist/standard_fonts/FoxitDingbats.pfb?url";
import symbol from "pdfjs-dist/standard_fonts/FoxitSymbol.pfb?url";
import fax from "pdfjs-dist/wasm/jbig2.wasm?url";
import scan from "pdfjs-dist/wasm/openjpeg.wasm?url";

/** How the letters of Chinese, Japanese and Korean are numbered in a file that does not say it itself. Only the addresses
 * are here. */
const maps = import.meta.glob<string>("./*.bcmap", { base: "/node_modules/pdfjs-dist/cmaps", query: "?url", import: "default", eager: true });

/** All that a closed frame can have beside the file, by the name that the reader of PDFs has for it. */
const PARTS: ReadonlyMap<string, string> = new Map([
  ["jbig2.wasm", fax],
  ["openjpeg.wasm", scan],
  ["FoxitSymbol.pfb", symbol],
  ["FoxitDingbats.pfb", dingbats],
  ...Object.entries(maps).map(([name, address]) => [name.slice(2), address] as const),
]);

/** Where one of them lies. A name comes out of a frame that read the file of a stranger, so no other name leads anywhere. */
export const whereIs = (name: string): string | undefined => PARTS.get(name);
