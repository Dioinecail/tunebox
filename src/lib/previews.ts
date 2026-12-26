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

function once(key: string, load: () => Promise<CoverPreview>) {
  let picture = found.get(key);
  if (!picture) {
    picture = turn(load);
    found.set(key, picture);
    picture.catch(() => found.delete(key));
  }
  return picture;
}

/** Download a cover from one of the catalogs. */
export const preview = (url: string) => once(url, () => commands.fetchCover(url));
/** The small picture of a video on YouTube. */
export const videoPicture = (id: string) => once(`youtube ${id}`, () => commands.youtubePicture(id));

export const source = (picture: CoverPreview) => convertFileSrc(picture.path);
export const measure = ({ width, height, size }: CoverPreview) => `${width} × ${height} · ${size > 1048576 ? `${(size / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(size / 1024))} KB`}`;
export const catalogs = { MusicBrainz: "MusicBrainz", Apple: "iTunes", Deezer: "Deezer" };
