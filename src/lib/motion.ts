import { readable } from "svelte/store";

const query = matchMedia("(prefers-reduced-motion: reduce)");
/** True while Windows asks apps to skip animation. */
export const still = readable(query.matches, set => {
  const update = () => set(query.matches);
  query.addEventListener("change", update);
  return () => query.removeEventListener("change", update);
});

/** Give way under the pointer on a spring. Sets --tilt-x and --tilt-y from -1 to 1
 *  and --near from 0 to 1, for the styles to use. */
export function tilt(node: HTMLElement, active: boolean) {
  const at = [0, 0, 0];
  const speed = [0, 0, 0];
  let goal = [0, 0, 0];
  let frame = 0;
  let last = 0;
  function step(now: number) {
    const dt = Math.min(.03, (now - last) / 1000);
    last = now;
    let moving = false;
    for (let i = 0; i < 3; i++) {
      speed[i] += ((goal[i] - at[i]) * 190 - speed[i] * 16) * dt;
      at[i] += speed[i] * dt;
      if (Math.abs(goal[i] - at[i]) > .001 || Math.abs(speed[i]) > .01) moving = true;
      else { at[i] = goal[i]; speed[i] = 0; }
    }
    node.style.setProperty("--tilt-x", at[0].toFixed(4));
    node.style.setProperty("--tilt-y", at[1].toFixed(4));
    node.style.setProperty("--near", Math.max(0, at[2]).toFixed(4));
    frame = moving ? requestAnimationFrame(step) : 0;
  }
  function run() {
    if (frame) return;
    last = performance.now();
    frame = requestAnimationFrame(step);
  }
  function move(event: PointerEvent) {
    if (!active) return;
    const box = node.getBoundingClientRect();
    const side = (value: number) => Math.min(1, Math.max(-1, value * 2 - 1));
    goal = [side((event.clientX - box.left) / box.width), side((event.clientY - box.top) / box.height), 1];
    run();
  }
  function leave() { goal = [0, 0, 0]; run(); }
  node.addEventListener("pointermove", move, { passive: true });
  node.addEventListener("pointerleave", leave);
  return {
    update(next: boolean) { active = next; if (!next) leave(); },
    destroy() {
      cancelAnimationFrame(frame);
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerleave", leave);
    }
  };
}

const REACH = 150;

/** Light the borders of nearby `.halo` elements as the pointer moves. */
export function halo(node: HTMLElement) {
  let frame = 0;
  let x = 0;
  let y = 0;
  let inside = false;
  let lit: HTMLElement[] = [];

  function paint() {
    frame = 0;
    // Measure everything before writing so the browser lays out only once.
    const near = !inside ? [] : [...node.querySelectorAll<HTMLElement>(".halo")]
      .map(card => ({ card, box: card.getBoundingClientRect() }))
      .filter(({ box }) => x > box.left - REACH && x < box.right + REACH && y > box.top - REACH && y < box.bottom + REACH);
    const next = near.map(({ card }) => card);
    for (const card of lit) if (!next.includes(card)) card.style.setProperty("--lit", "0");
    for (const { card, box } of near) {
      card.style.setProperty("--x", `${Math.round(x - box.left)}px`);
      card.style.setProperty("--y", `${Math.round(y - box.top)}px`);
      card.style.setProperty("--lit", "1");
    }
    lit = next;
  }
  function move(event: PointerEvent) {
    x = event.clientX;
    y = event.clientY;
    inside = true;
    frame ||= requestAnimationFrame(paint);
  }
  function leave() {
    inside = false;
    frame ||= requestAnimationFrame(paint);
  }
  node.addEventListener("pointermove", move, { passive: true });
  node.addEventListener("pointerleave", leave);
  return {
    destroy() {
      cancelAnimationFrame(frame);
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerleave", leave);
    }
  };
}
