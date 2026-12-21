import { isAbsolute, relative } from "node:path";

export function within(root: string, path: string) {
  const remaining = relative(root, path);
  return remaining === "" || (!isAbsolute(remaining) && remaining.split(/[\\/]/)[0] !== "..");
}
