import { readable } from "svelte/store";

const query = matchMedia("(prefers-reduced-motion: reduce)");
/** True while Windows asks apps to skip animation. */
export const still = readable(query.matches, set => {
  const update = () => set(query.matches);
  query.addEventListener("change", update);
  return () => query.removeEventListener("change", update);
});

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
