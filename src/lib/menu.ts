import { writable } from "svelte/store";
import { commands, type Group } from "./bindings";
import { view } from "./play";

/** What a right-click menu acts on. */
export type Target =
  | { kind: "songs"; ids: number[]; title: string; subtitle?: string; missing?: boolean;
      /** Plays the song where it is, so its album or playlist carries on after it. */
      play?: () => unknown;
      /** The current song in the visualizer, where the way to its album comes first. */
      playing?: boolean;
      /** Clears the selection the songs came from. */
      done?: () => void }
  | { kind: "group"; group: Group; cover?: number | null; count: number;
      /** Set on an artist's own page, where their picture can be changed. */
      portrait?: { chosen: boolean } }
  | { kind: "playlist"; id: number; name: string; count: number; cover?: number | null };

export const menu = writable<{ target: Target; x: number; y: number } | undefined>();

let closed = 0;
let opener: EventTarget | null = null;

export function openMenu(event: MouseEvent, target: Target) {
  event.preventDefault();
  event.stopPropagation();
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
  // The ••• buttons open below themselves, and so do keyboards.
  const pointer = event.type === "contextmenu" && (event.clientX || event.clientY);
  // Pressing ••• again closes the menu, which the browser has just done.
  if (!pointer && performance.now() - closed < 300 && opener === event.currentTarget) return;
  opener = event.currentTarget;
  menu.set({ target, x: pointer ? event.clientX : box.left, y: pointer ? event.clientY : box.bottom + 4 });
}
export function menuClosed() {
  closed = performance.now();
  menu.set(undefined);
}

export async function songsOf(target: Target): Promise<number[]> {
  if (target.kind === "songs") return target.ids;
  if (target.kind === "group") return commands.getTrackIds(view(target.group));
  return (await commands.playlistEntries(target.id)).filter(e => !e.unavailable).map(e => e.track_id);
}
