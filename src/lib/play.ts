import { commands, type Browse_Deserialize as Browse, type Category, type Group_Deserialize as Group } from "./bindings";
import { send } from "./stores/player";

export function view(group: Group | null): Browse {
  return {
    folder: null, subfolder: "", group, query: "",
    sort: group?.kind === "Album" ? "Album" : "Title",
    descending: false, tag_ids: [], match_all: false
  };
}

export const album = (name: string, artists: string[] = []): Group => ({ kind: "Album" as Category, name, artists });

export function playGroup(group: Group | null, start: number | null = null) {
  return send(commands.playContext({ View: { view: view(group), start } }));
}

export async function shuffleGroup(group: Group | null) {
  await send(commands.setShuffle(true));
  await playGroup(group);
}

export function playSongs(ids: number[], start: number | null = null) {
  return send(commands.playContext({ Songs: { ids, start } }));
}

/** Play a song and then the rest of its album. */
export async function playNow(id: number) {
  const name = (await commands.getTrackDetail(id))?.track.album;
  return name ? playGroup(album(name), id) : playSongs([id]);
}

export function time(ms: number | null | undefined) {
  if (!ms) return "–:––";
  const seconds = Math.floor(ms / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

export const songs = (count: number) => `${count.toLocaleString()} ${count === 1 ? "song" : "songs"}`;
