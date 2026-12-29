const FOLDERS = "sys/folders/";
export const isFolder = (key: string): boolean => key.startsWith(FOLDERS);
export const folderName = (key: string): string => `the folder ${isFolder(key) ? key.slice(FOLDERS.length) : key}`;
