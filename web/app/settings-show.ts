import type { SettingsPart } from "./using.tsx";

export type SettingsShow = { part: SettingsPart };

/** What an address such as `?show=vault` opens in Settings. Other kinds of show stay as they are. */
export function settingsShowOf(show: string | null): SettingsShow | undefined {
  switch (show) {
    case "plugins": return { part: "plugins" };
    case "vault": return { part: "vault" };
    case "models": return { part: "models" };
    default: return undefined;
  }
}
