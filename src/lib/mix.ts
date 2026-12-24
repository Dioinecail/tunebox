import { commands } from "./bindings";
import { dialog, say, warn } from "./desk";
import { artistLookup } from "./online";
import { songs } from "./play";
import { get } from "svelte/store";
import { send } from "./stores/player";

let latest = 0;

/** Play songs that sound like these or belong with them. */
export async function startMix(ids: number[], name: string) {
  const mine = ++latest;
  // Listening to unfamiliar songs takes a moment. Say so only then.
  const timer = setTimeout(() => say(`Finding songs that go with ${name}…`), 350);
  try {
    const mix = await commands.getMix(ids, get(artistLookup) === "on");
    if (mine !== latest) return;
    if (mix.length < 2) return warn(`Nothing in your library goes with ${name} yet.`);
    await send(commands.playContext({ Mix: mix }));
    say(`${name} mix, ${songs(mix.length)}`, { label: "Save as playlist", run: () => dialog.set({ at: "playlist", ids: mix }) });
  } catch {
    if (mine === latest) warn("Couldn’t make a mix. Try again.");
  } finally {
    clearTimeout(timer);
  }
}
