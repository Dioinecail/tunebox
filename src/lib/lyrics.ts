import { writable } from "svelte/store";
import { commands, type Lyrics_Serialize as Lyrics } from "./bindings";
import { saved } from "./theme";

const lookups = ["on", "off"] as const;
/** Whether songs without lyrics are looked up online while the panel is open. */
export const lookup = saved("lyrics-lookup", lookups);

/** Counts up when a song's lyrics were chosen, written or removed. */
export const revision = writable(0);
export const touched = () => revision.update(n => n + 1);

export const origins: Record<Lyrics["origin"], string> = {
  Chosen: "Your choice", File: "From the .lrc file beside the song", Embedded: "Saved in the song file", Online: "Found on LRCLIB"
};

const STAMPS = /[[<]\d+:\d{1,2}(?:[.:]\d{1,3})?[\]>]/g;
/** Lyrics without time stamps, for a preview. */
export const plain = (text: string) => text.replace(/^\[[a-z]+:.*\]\s*$/gim, "").replace(STAMPS, "").replace(/^ +/gm, "").trim();

export async function keep(id: number, text: string | null) {
  await commands.chooseLyrics(id, text);
  touched();
}
