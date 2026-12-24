import { readable, writable } from "svelte/store";
import { listen } from "@tauri-apps/api/event";
import { commands, type PlayerState_Serialize as Snapshot } from "../bindings";

export const transportError = writable("");

export async function send(request: Promise<unknown>) {
  transportError.set("");
  try {
    await request;
  } catch {
    transportError.set("The audio player is unavailable. Restart Soulgem and try again.");
  }
}

/** Where the listener asked to go in the song, until the player is there. */
export const asked = writable<number | null>(null);
let sought: number | null = null;
export function seek(ms: number) {
  // The player tells the place it went to last, so never ask for that one again.
  if (ms === sought) ms += ms ? -1 : 1;
  asked.set(ms);
  return send(commands.seek(ms).catch(e => { asked.set(null); throw e; }));
}

// The Rust player outlives WebView reloads. Subscribe before requesting the
// snapshot so updates received during startup can't be lost or rolled back.
export const player = readable<Snapshot | null>(null, (set) => {
  let revision = -1;
  let disposed = false;
  const stops: (() => void)[] = [];
  function accept(state: Snapshot) {
    if (!disposed && state.revision > revision) {
      revision = state.revision;
      sought = state.sought;
      set(state);
      asked.update(ms => ms === sought || state.status === "Stopped" ? null : ms);
    }
  }
  async function connect() {
    for (const name of ["player://state", "player://position"]) {
      const stop = await listen<Snapshot>(name, event => accept(event.payload));
      if (disposed) return stop();
      stops.push(stop);
    }
    accept(await commands.playerSnapshot());
  }
  connect().catch(() => transportError.set("Couldn’t connect to the audio player."));
  return () => {
    disposed = true;
    stops.forEach(stop => stop());
  };
});
