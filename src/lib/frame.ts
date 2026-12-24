import { tick } from "svelte";
import { get, writable } from "svelte/store";
import { commands, type Look, type Shape } from "./bindings";
import { warn } from "./desk";
import { still } from "./motion";
import { saved } from "./theme";

/** The shape of the window: the whole app, or one of two small players. */
export const frame = writable<Look>({ shape: "Full", pinned: false });
frame.subscribe(({ shape }) => { document.documentElement.dataset.frame = shape.toLowerCase(); });

/** How large the whole app was. It waits at that size, out of sight, so that
 *  every list is still where it was when the listener comes back. */
export const room = writable<[number, number]>([960, 680]);

// A miniplayer is for working in another window, so it stays in front.
const pins = { Compact: saved("pin-compact", ["off", "on"]), Mini: saved("pin-mini", ["on", "off"]) };

const pause = (ms: number) => new Promise(done => setTimeout(done, ms));
const painted = () => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
/** The page hears about a new window size a moment later. */
async function sized(width: number) {
  for (let i = 0; i < 25 && Math.abs(innerWidth - width) > 2; i++) await pause(16);
}

let turning: Promise<void> | undefined;
async function turn(shape: Shape) {
  const from = get(frame);
  if (from.shape === shape) return;
  const root = document.documentElement;
  root.classList.add("turning");
  if (!get(still)) await pause(140);
  try {
    const pinned = shape !== "Full" && get(pins[shape]) === "on";
    if (shape === "Full") {
      await commands.setFrame(shape, pinned);
      await sized(get(room)[0]);
      frame.set({ shape, pinned });
    } else {
      if (from.shape === "Full") room.set([innerWidth, innerHeight]);
      frame.set({ shape, pinned });
      await tick();
      await commands.setFrame(shape, pinned);
    }
  } catch {
    frame.set(from);
    warn("Couldn’t change the window.");
  }
  await painted();
  root.classList.remove("turning");
}

/** Changes the window. Resolves once it has its new shape. */
export function become(shape: Shape): Promise<void> {
  return turning ??= turn(shape).finally(() => turning = undefined);
}
const order: Shape[] = ["Full", "Compact", "Mini"];
export const nextShape = () => become(order[(order.indexOf(get(frame).shape) + 1) % order.length]);

export async function pin(pinned: boolean) {
  const { shape } = get(frame);
  if (shape === "Full") return;
  try {
    frame.set(await commands.pinWindow(pinned));
    pins[shape].set(pinned ? "on" : "off");
  } catch { warn("Couldn’t change the window."); }
}

// The page can start over while the window stays small.
void commands.getFrame().then(look => { if (look.shape !== "Full") frame.set(look); }, () => { /* It is the whole app. */ });
