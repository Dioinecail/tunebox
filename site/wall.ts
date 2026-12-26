// A wall of records lying back, whose columns slide past each other.
import { calm, scroll, whileSeen } from "./clock";

export const covers = Object.fromEntries(Object.entries(import.meta.glob<string>("./assets/covers/*.webp", { eager: true, query: "?url", import: "default" }))
  .map(([path, url]) => [path.slice(path.lastIndexOf("/") + 1, -5), url]));

const COLUMNS = 8;
// Neighbours shouldn't look alike, so the order is chosen by hand.
const order = [
  ["1999", "onyx", "nebula", "rooms", "alchemy", "dunes"], ["frost", "spectrum", "gardens", "orbit", "copper", "facets"],
  ["silk", "teeth", "prisms", "q", "afterglow", "glass"], ["riff", "steps", "lights", "ribbons", "shards", "spiral"]
];

export function wall(node: HTMLElement) {
  const plane = node.querySelector<HTMLElement>(".plane")!;
  const columns = Array.from({ length: COLUMNS }, (_, i) => {
    const column = document.createElement("div");
    const list = order[i % 4];
    const turned = [...list.slice(i % 3), ...list.slice(0, i % 3)];
    // Twice, so there is always another one coming.
    for (const id of [...turned, ...turned]) {
      const image = new Image(400, 400);
      image.loading = "lazy";
      image.decoding = "async";
      image.alt = "";
      image.src = covers[id];
      image.draggable = false;
      column.append(image);
    }
    plane.append(column);
    return column;
  });
  let drift = 0;
  const place = () => columns.forEach((column, i) => {
    const way = i % 2 ? -1 : 1;
    const at = (((drift * (1 + i % 3 * .18) * way + i * 13) % 50) + 50) % 50;
    column.style.transform = `translate3d(0, ${(-at).toFixed(3)}%, 0)`;
  });
  place();
  if (calm()) return;
  whileSeen(node, (_, dt) => { drift += dt * .7 + Math.abs(scroll.speed) * dt * .009; place(); }, "20%");
}
