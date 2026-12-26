// The record. It winds up when the music starts, follows the page when it is
// scrolled, and can be taken by hand.
import { get } from "svelte/store";
import { calm, ease, scroll, whileSeen } from "./clock";
import { playing } from "./sound";

const REST = 22;
const TURN = 360 / 4.2;

export function turntable(record: HTMLElement, free = false) {
  const platter = record.querySelector<HTMLElement>(".platter")!;
  let angle = -14;
  let speed = calm() ? 0 : 420;
  let held: { at: number; time: number } | undefined;
  const show = () => { platter.style.transform = `rotate(${angle.toFixed(2)}deg)`; };
  show();
  whileSeen(record, (_, dt) => {
    if (!held) {
      const goal = calm() ? 0 : (get(playing) ? TURN : REST) + scroll.speed * .1;
      speed = ease(speed, goal, dt, Math.abs(goal) > Math.abs(speed) ? 3 : 1.5);
      if (Math.abs(speed) < .05) return;
      angle += speed * dt;
    }
    show();
  });
  if (!free) return;

  const where = (event: PointerEvent) => {
    const box = record.getBoundingClientRect();
    return Math.atan2(event.clientY - box.y - box.height / 2, event.clientX - box.x - box.width / 2) * 180 / Math.PI;
  };
  record.addEventListener("pointerdown", event => {
    if (event.button) return;
    record.setPointerCapture(event.pointerId);
    record.classList.add("held");
    held = { at: where(event), time: event.timeStamp };
    speed = 0;
  });
  record.addEventListener("pointermove", event => {
    if (!held) return;
    const at = where(event);
    const by = ((at - held.at + 540) % 360) - 180;
    const dt = Math.max(4, event.timeStamp - held.time) / 1000;
    angle += by;
    // Remember how fast the hand was, for when it lets go.
    speed += (Math.max(-1400, Math.min(1400, by / dt)) - speed) * .4;
    held = { at, time: event.timeStamp };
  });
  const drop = () => { held = undefined; record.classList.remove("held"); };
  record.addEventListener("pointerup", drop);
  record.addEventListener("pointercancel", drop);
}
