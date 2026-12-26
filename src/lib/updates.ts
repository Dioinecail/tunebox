import { listen } from "@tauri-apps/api/event";
import { derived, get, writable } from "svelte/store";
import { commands, type UpdateProblem, type UpdateState, type UpdateWay } from "./bindings";
import { say, warn } from "./desk";

export const updates = writable<UpdateState>();
const load = async () => updates.set(await commands.getUpdates());

/** What the listener put off, so that every start doesn’t ask again. */
type Later = { what: string; until: number };
const read = (): Later | undefined => {
  try { return JSON.parse(localStorage.getItem("update-later") ?? "null") ?? undefined; }
  catch { return undefined; }
};
const later = writable<Later | undefined>(read());
later.subscribe(value => value ? localStorage.setItem("update-later", JSON.stringify(value)) : localStorage.removeItem("update-later"));
const DAY = 86_400_000;
const named = (state: UpdateState) => `${state.stage === "Ready" ? "Ready" : "New"} ${state.next?.version}`;

/** Whether to ask now. With automatic updates there is nothing to ask before one is ready. */
export const asking = derived([updates, later], ([state, put]) => !!state?.next && state.stage !== "Nothing" &&
  (state.way !== "Auto" || state.stage === "Ready" || !state.next.installs) &&
  !(put?.what === named(state) && Date.now() < put.until));
export const notNow = (state: UpdateState) => later.set({ what: named(state), until: Date.now() + DAY });
export const askAgain = () => later.set(undefined);

export function followUpdates() {
  const stop = listen("updates://changed", () => void load());
  void stop.then(load).then(async () => {
    const before = await commands.updateArrived();
    if (before) say(`Soulgem has been updated to ${get(updates).version}.`, { label: "What’s new", run: openPage });
  }).catch(() => { /* The settings say that this doesn’t work. */ });
  return () => void stop.then(stop => stop());
}

export const openPage = () => void commands.openUpdatePage().then(open => { if (!open) warn("Couldn’t open the web page."); }, () => warn("Couldn’t open the web page."));

export const ways: readonly (readonly [UpdateWay, string])[] = [["Ask", "Ask me first"], ["Auto", "Download by itself"], ["Off", "Off"]];
export const problems: Record<UpdateProblem, string> = {
  Offline: "GitHub couldn’t be reached. Check your connection and try again.",
  Damaged: "The file wasn’t what it should be, so Soulgem deleted it. Try again.",
  Disk: "The file couldn’t be saved. Check that there is space left.",
  Install: "The update didn’t go through last time. Try again, or get it from the web page."
};

const plain = (text: string) => text.replace(/\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/\*\*|`/g, "").trim();
/** What the release notes say about changes, without the Markdown. */
export function news(notes: string) {
  const found: { title: string; items: string[] }[] = [];
  let part: (typeof found)[number] | undefined;
  for (const line of notes.split(/\r?\n/)) {
    const heading = /^#+\s+(.+)/.exec(line);
    if (heading) {
      const title = plain(heading[1]);
      part = /^(what.s new|new|fixed|changed|improved)/i.test(title) ? { title, items: [] } : undefined;
      if (part) found.push(part);
    } else if (part && /^[-*]\s+/.test(line)) part.items.push(plain(line.replace(/^[-*]\s+/, "")));
  }
  return found.filter(p => p.items.length);
}
