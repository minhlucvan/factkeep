/** A folder of files that a person chose to bring in. */
export type Chosen = { key: string; files: { path: string; file: File }[]; left: number };
