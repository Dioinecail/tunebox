import { readable, writable } from "svelte/store";
import { listen } from "@tauri-apps/api/event";
import { commands, type PlayerState_Serialize as Snapshot } from "../bindings";

export const transportError = writable("");

export async function send(request: Promise<unknown>) {
  transportError.set("");
  try {
    await request;
  } catch {
    transportError.set("The audio player is unavailable. Restart Tunebox and try again.");
  }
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
      set(state);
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
