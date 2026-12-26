import { writable } from "svelte/store";
import type { Group, TagTarget } from "./bindings";

/** The dialogs any screen can open. Dialogs.svelte shows them. */
export type Dialog = { done?: () => void } & (
  | { at: "playlist"; ids: number[] }
  | { at: "tags"; target: TagTarget }
  | { at: "edit"; ids: number[]; cover?: boolean }
  | { at: "match"; ids: number[] }
  | { at: "details"; id: number }
  | { at: "lyrics"; id: number; write?: boolean }
  | { at: "rename" | "delete"; id: number; name: string }
  | { at: "musicbee" }
);
export const dialog = writable<Dialog | undefined>();

type Notice = { text: string; warn?: boolean; action?: { label: string; run: () => void } };
/** A short message at the bottom of the window. */
export const notice = writable<Notice | undefined>();
export const say = (text: string, action?: Notice["action"]) => notice.set({ text, action });
export const warn = (text: string) => notice.set({ text, warn: true });

/** Counts up when tags or playlists changed without the library noticing. */
export const changes = writable(0);
export const changed = () => changes.update(n => n + 1);

/** Where menus and dialogs can take the listener. Library.svelte fills it in. */
export const places = {
  group: (_: Group) => {},
  playlist: (_: number) => {},
  /** Look for music that isn’t in the library. */
  find: (_: string) => {},
  /** Every song of a group moved to another name. */
  renamed: (_kind: Group["kind"], _from: string, _to: string) => {}
};
