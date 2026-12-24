import { writable } from "svelte/store";
import { commands, type Playlist } from "../bindings";

/** Shared by the side panel and the Playlists page. Load again after a change. */
export const playlists = writable<Playlist[]>([]);
export async function loadPlaylists() {
  playlists.set(await commands.getPlaylists());
}

/** The open playlist, or 0 for the page that lists them all. */
export const openPlaylist = writable(Number(localStorage.getItem("activePlaylist")) || 0);
openPlaylist.subscribe(id => localStorage.setItem("activePlaylist", String(id)));
