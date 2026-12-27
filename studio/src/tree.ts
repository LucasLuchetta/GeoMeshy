import type { ModelFile } from "./types";

export interface Folder {
  name: string;
  path: string;
  folders: Folder[];
  files: ModelFile[];
}

/** Model files as the folders they are in. */
export function tree(files: ModelFile[]): Folder {
  const root: Folder = { name: "", path: "", folders: [], files: [] };
  const known = new Map([["", root]]);
  const folder = (path: string): Folder => {
    let f = known.get(path);
    if (!f) {
      const cut = path.lastIndexOf("/");
      f = { name: path.slice(cut + 1), path, folders: [], files: [] };
      known.set(path, f);
      folder(path.slice(0, Math.max(cut, 0))).folders.push(f);
    }
    return f;
  };
  for (const m of files) folder(m.path.slice(0, Math.max(m.path.lastIndexOf("/"), 0))).files.push(m);
  for (const f of known.values()) f.folders.sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true }));
  return root;
}
