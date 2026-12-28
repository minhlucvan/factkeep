export { To, When } from "../link.tsx";

/** One version as it is stored, with all that stands beside it. */
export const storedAddress = (key: string, version?: number): string => `/w/${key}${version ? `?v=${version}&stored=1` : ""}`;
