/** What moving a picture around does. Distances are in pixels of the page. */
type Hands = {
  /** The picture follows by this much. */
  move: (x: number, y: number) => void;
  /** It is drawn larger, and what is this far from the middle stays in place. */
  zoom: (times: number, x: number, y: number) => void;
};

/** Lets a picture be moved and zoomed with the pointer, two fingers, the wheel
 *  and the keys. The element carries data-held while it is moved. */
export function pan(node: HTMLElement, hands: Hands) {
  const held = new Map<number, { x: number; y: number }>();
  const mark = () => { if (held.size) node.dataset.held = ""; else delete node.dataset.held; };
  const middle = () => { const box = node.getBoundingClientRect(); return { x: box.x + box.width / 2, y: box.y + box.height / 2 }; };
  const apart = () => { const [a, b] = [...held.values()]; return Math.hypot(a.x - b.x, a.y - b.y); };
  function grab(event: PointerEvent) {
    // Buttons on top of the picture stay buttons.
    if (event.button !== 0 || (event.target as Element).closest("button")) return;
    node.setPointerCapture(event.pointerId);
    held.set(event.pointerId, { x: event.clientX, y: event.clientY });
    mark();
  }
  function drag(event: PointerEvent) {
    const last = held.get(event.pointerId);
    if (!last) return;
    const before = held.size === 2 ? apart() : 0;
    held.set(event.pointerId, { x: event.clientX, y: event.clientY });
    hands.move((event.clientX - last.x) / held.size, (event.clientY - last.y) / held.size);
    if (before) hands.zoom(apart() / Math.max(1, before), 0, 0);
  }
  function release(event: PointerEvent) { held.delete(event.pointerId); mark(); }
  function wheel(event: WheelEvent) {
    event.preventDefault();
    const { x, y } = middle();
    hands.zoom(Math.exp(-event.deltaY * .0016), event.clientX - x, event.clientY - y);
  }
  function key(event: KeyboardEvent) {
    if (event.target !== node) return;
    const step = event.shiftKey ? 24 : 6;
    const by = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[event.key];
    if (by) hands.move(by[0] * step, by[1] * step);
    else if (event.key === "+" || event.key === "=") hands.zoom(1.1, 0, 0);
    else if (event.key === "-") hands.zoom(1 / 1.1, 0, 0);
    else return;
    event.preventDefault();
  }
  const events = { pointerdown: grab, pointermove: drag, pointerup: release, pointercancel: release, wheel, keydown: key };
  for (const [name, act] of Object.entries(events)) node.addEventListener(name, act as EventListener, { passive: false });
  return { destroy() { for (const [name, act] of Object.entries(events)) node.removeEventListener(name, act as EventListener); } };
}
