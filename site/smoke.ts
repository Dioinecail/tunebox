// The app's own smoke behind the record. The music and the pointer stir it.
import { get } from "svelte/store";
import { paintInk } from "../src/lib/painters";
import { ink } from "../src/lib/visuals";
import { calm, whileSeen } from "./clock";
import { music, pretend } from "./sound";

export function smoke(canvas: HTMLCanvasElement) {
  let painter: ReturnType<typeof paintInk>;
  const small = innerWidth < 700;
  try { painter = paintInk(canvas, false, music, small ? [96, 280] : [132, 460]); }
  catch { return; /* The page reads just as well without it. */ }
  const draw = (now: number, dt: number) => painter.draw({ now, dt: Math.min(.034, dt), live: 1, ink: get(ink), original: false });
  if (calm()) {
    // One picture of it, a few seconds in.
    const settle = () => { for (let time = 0; time < 4; time += .033) { pretend(time); draw(1000 + time * 1000, .033); } };
    ink.subscribe(() => requestAnimationFrame(settle));
    return;
  }
  let from: { x: number; y: number } | undefined;
  addEventListener("pointermove", event => {
    const box = canvas.getBoundingClientRect();
    const [x, y] = [(event.clientX - box.x) / box.width, 1 - (event.clientY - box.y) / box.height];
    if (y > 0 && y < 1 && from && painter.pushes.length < 4) {
      const [vx, vy] = [(x - from.x) * box.width / box.height * 9, (y - from.y) * 9];
      painter.pushes.push({ x, y, vx, vy, radius: .035, color: get(ink).linear[2], dye: Math.min(1, Math.hypot(vx, vy)) * .22 });
    }
    from = { x, y };
  }, { passive: true });
  ink.subscribe(() => {});
  whileSeen(canvas, draw);
}
