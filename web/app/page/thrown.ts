import type { MandateLine, Page } from "../../client/shapes.ts";
import { goesToo } from "../trash/index.tsx";

/** What a person reads in the menu of a page before it goes to the trash. The trash takes the page alone, so a mandate below
 * it goes on to accept changes. */
export function beforeTrash(page: Pick<Page, "from_file" | "key">, isEmpty: boolean, mandates: MandateLine[] = []): { says?: string } {
  const { says } = goesToo(page, isEmpty);
  const goOn = mandates.filter((one) => one.mandate.startsWith(`${page.key}/`) && one.approved !== undefined && !one.over && !one.paused).length;
  const all = [says, goOn > 0 && `Mandates in it that go on: ${goOn.toLocaleString("en-GB")}`].filter(Boolean).join(". ");
  return all ? { says: all } : {};
}
