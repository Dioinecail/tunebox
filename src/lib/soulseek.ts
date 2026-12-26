import { listen } from "@tauri-apps/api/event";
import { get, writable } from "svelte/store";
import { commands, type FoundFile_Serialize, type FoundFolder_Serialize, type SoulseekDownload_Serialize, type SoulseekState_Serialize } from "./bindings";
import { warn } from "./desk";

export type File = FoundFile_Serialize;
export type Folder = FoundFolder_Serialize;
export type Download = SoulseekDownload_Serialize;

export const soulseek = writable<SoulseekState_Serialize>();
const load = async () => soulseek.set(await commands.getSoulseek());

/** Follow what Soulseek does, on every screen: downloads go on after leaving the page. */
export function followSoulseek() {
  const stop = listen("soulseek://changed", () => void load());
  void stop.then(load).catch(() => { /* The page says that Soulseek isn’t there. */ });
  return () => void stop.then(stop => stop());
}

/** Downloads that aren’t over. Nothing moves, or can be seen, while signed out. */
export const running = (state?: SoulseekState_Serialize) => !state || state.connection === "SignedOut" ? 0 : state.downloads.filter(d => d.state !== "Done" && d.state !== "Failed").length;

/** The quality someone may ask for, from any to the best. */
export const qualities = [["any", "Any quality"], ["good", "256 kbps or better"], ["lossless", "Lossless only"]] as const;
export type Quality = (typeof qualities)[number][0];
export const fits = (file: File, quality: Quality) => quality === "any" || file.lossless || (quality === "good" && (file.bitrate ?? 0) >= 256);

const kind = (name: string) => name.split(".").pop()!.toUpperCase();
/** Such as “MP3 320” or “FLAC 16/44.1”. */
export function sound(files: File[]) {
  const kinds = new Set(files.map(f => kind(f.name)));
  if (kinds.size > 1) return [...kinds].join(" + ");
  const [name] = kinds;
  const depths = new Set(files.map(f => f.lossless && f.depth && f.rate ? `${f.depth}/${f.rate / 1000}` : ""));
  if (files[0].lossless) return depths.size === 1 && !depths.has("") ? `${name} ${[...depths][0]}` : name;
  const rates = files.map(f => f.bitrate ?? 0).filter(Boolean);
  const [low, high] = [Math.min(...rates), Math.max(...rates)];
  return !rates.length ? name : low === high ? `${name} ${low}` : `${name} ${low}–${high}`;
}

export function size(bytes: number | null) {
  const mb = (bytes ?? 0) / 1048576;
  return mb >= 1000 ? `${(mb / 1024).toFixed(1)} GB` : `${mb >= 10 ? Math.round(mb) : mb.toFixed(1)} MB`;
}
export const speed = (bytes: number | null) => (bytes ?? 0) >= 104858 ? `${((bytes ?? 0) / 1048576).toFixed(1)} MB/s` : `${Math.round((bytes ?? 0) / 1024)} KB/s`;
/** A disc of an album is a folder inside it. */
export const title = (name: string) => name.replace("\\", ", ") || "Songs";
export const plain = (name: string) => name.replace(/\.[^.]+$/, "");

export async function download(folder: Folder, files = folder.files) {
  try { await commands.soulseekDownload(folder.user, folder.path, files); }
  catch { warn("Couldn’t start the download. Try again."); }
}

/** Text to look for once the page is open and signed in. */
export const wish = writable("");
export const search = (text: string) => commands.soulseekSearch(text).catch(() => {
  if (get(soulseek)?.connection === "Online") warn("The search didn’t start. Try again.");
});
