// One clock for everything that moves, so a hidden or resting page does nothing.
type Step = (now: number, dt: number) => void;
const steps = new Set<Step>();
let frame = 0;
let last = 0;

const motion = matchMedia("(prefers-reduced-motion: reduce)");
/** Windows and other systems can ask pages not to animate. */
export const calm = () => motion.matches;
motion.addEventListener("change", () => location.reload());

/** Where the page is scrolled to and how fast, in pixels a second. */
export const scroll = { y: scrollY, speed: 0 };

function run(now: number) {
  frame = steps.size ? requestAnimationFrame(run) : 0;
  const dt = Math.min(.05, Math.max(0, (now - last) / 1000));
  last = now;
  if (dt) {
    const speed = (scrollY - scroll.y) / dt;
    scroll.speed += (speed - scroll.speed) * (1 - Math.exp(-dt * 12));
    if (Math.abs(scroll.speed) < 1) scroll.speed = 0;
  }
  scroll.y = scrollY;
  for (const step of steps) step(now, dt);
}

/** Runs a step with every picture until the returned function is called. */
export function every(step: Step) {
  steps.add(step);
  frame ||= requestAnimationFrame(run);
  return () => { steps.delete(step); };
}

/** Runs a step only while an element is near the screen. */
export function whileSeen(node: Element, step: Step, margin = "0px") {
  let stop: (() => void) | undefined;
  new IntersectionObserver(entries => {
    const seen = entries.at(-1)!.isIntersecting;
    if (seen) stop ??= every(step);
    else { stop?.(); stop = undefined; }
  }, { rootMargin: margin }).observe(node);
}

export const clamp = (value: number, least = 0, most = 1) => Math.min(most, Math.max(least, value));
/** Moves a value towards another at a speed that doesn't depend on the screen. */
export const ease = (from: number, to: number, dt: number, rate: number) => from + (to - from) * (1 - Math.exp(-dt * rate));
/** The first element for a selector, which has to exist. */
export const find = <T extends Element = HTMLElement>(selector: string, within: ParentNode = document) => within.querySelector<T>(selector)!;
export const all = <T extends Element = HTMLElement>(selector: string, within: ParentNode = document) => [...within.querySelectorAll<T>(selector)];
