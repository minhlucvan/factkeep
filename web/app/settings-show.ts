import type { SettingsPart } from "./using.tsx";

export type SettingsShow = { part: SettingsPart; profile?: string };

/** What an address such as `?show=vault` or `?show=profile&profile=coder` opens in Settings. Other kinds of show stay as they are. */
export function settingsShowOf(show: string | null, profile: string | null): SettingsShow | undefined {
  switch (show) {
    case "plugins": return { part: "plugins" };
    case "vault": return { part: "vault" };
    case "models": return { part: "models" };
    case "profiles": return { part: "profiles" };
    case "profile": return profile ? { part: "profiles", profile } : { part: "profiles" };
    default: return undefined;
  }
}
