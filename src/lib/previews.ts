import { convertFileSrc } from "@tauri-apps/api/core";
import { commands, type CoverPreview } from "./bindings";

// Soulgem downloads pictures itself. Pages of the interface can't.
const LIMIT = 4;
const found = new Map<string, Promise<CoverPreview>>();
const waiting: (() => void)[] = [];
let running = 0;

async function turn<T>(task: () => Promise<T>): Promise<T> {
  if (running >= LIMIT) await new Promise<void>(start => waiting.push(start));
  running++;
  try { return await task(); }
  finally {
    running--;
    waiting.shift()?.();
  }
}

/** Download a cover from one of the catalogs. */
export function preview(url: string) {
  let picture = found.get(url);
  if (!picture) {
    picture = turn(() => commands.fetchCover(url));
    found.set(url, picture);
    picture.catch(() => found.delete(url));
  }
  return picture;
}

export const source = (picture: CoverPreview) => convertFileSrc(picture.path);
export const measure = ({ width, height, size }: CoverPreview) => `${width} × ${height} · ${size > 1048576 ? `${(size / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(size / 1024))} KB`}`;
export const catalogs = { MusicBrainz: "MusicBrainz", Apple: "iTunes", Deezer: "Deezer" };
