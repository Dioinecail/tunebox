// The visualizers. A few of them take turns until somebody chooses one. The
// page scrolls past as usual.
import { get } from "svelte/store";
import { looks, type Moving } from "../src/lib/looks";
import { paintBokeh, paintFrost, paintInk, paintMoving, paintScene, type Flat, type Painter } from "../src/lib/painters";
import { groups, ink, visuals, type Visual } from "../src/lib/visuals";
import { calm, every, find, whileSeen } from "./clock";
import { music, pretend, wish } from "./sound";
import { paintStrands } from "./strands";
import { covers } from "./wall";

const tour: Visual[] = ["riff", "spiral", "frost", "orbit", "bokeh", "alchemy"];
/** Seconds each of them gets. */
const TURN = 7;
const classic = new Set<Visual>(groups[1].items.map(([id]) => id));

/** Opens one on a canvas that is already on the page. */
export function open(id: Visual, canvas: HTMLCanvasElement): Painter {
  if (id === "ink") return paintInk(canvas, false, music);
  if (id === "frost") return paintFrost(canvas, false, music);
  if (id === "riff") return paintStrands(canvas, music);
  if (id in looks) return paintMoving(canvas, id as Moving, false, music);
  if (id !== "bokeh") return paintScene(canvas, id as Flat, false, music);
  const lens = paintBokeh(canvas, false, music);
  const cover = new Image();
  cover.onload = () => {
    const print = document.createElement("canvas");
    print.width = print.height = 256;
    print.getContext("2d")!.drawImage(cover, 0, 0, 256, 256);
    lens.dress(print);
  };
  cover.src = covers.nebula;
  return lens;
}
/** The ones after Windows Media Player keep the colors they had there. */
const moment = (id: Visual, now: number, dt: number) => ({ now, dt, live: 1, ink: get(ink), original: classic.has(id) });

/** Runs a visualizer on a canvas, or takes one picture of it where nothing should move. */
export function run(id: Visual, canvas: HTMLCanvasElement) {
  let painter: Painter;
  try { painter = open(id, canvas); } catch { return () => {}; }
  let stop = () => {};
  if (calm()) {
    let time = 0;
    // Shaders need a moment before they can draw.
    stop = every(() => {
      if (time > 4.6) return stop();
      for (let i = 0; i < 6; i++) {
        pretend(time);
        const opacity = painter.draw(moment(id, 1000 + time * 1000, .025));
        canvas.style.opacity = String(opacity);
        if (!opacity) break;
        time += .025;
      }
    });
  } else {
    let waited = 0;
    stop = every((now, dt) => {
      // Fast screens get every second picture, which is still 60 or more.
      waited += dt;
      if (waited < .012) return;
      canvas.style.opacity = String(painter.draw(moment(id, now, waited)));
      waited = 0;
    });
  }
  return () => { stop(); painter.destroy(); };
}

export function stage(section: HTMLElement) {
  const screen = find(".screen", section);
  const title = find(".name", section);
  const list = find(".names", section);
  let shown: Visual | undefined;
  let close: (() => void) | undefined;
  let step = 0;
  let shownFor = 0;
  let seen = false;
  // Whoever chose one keeps it.
  let chosen = false;

  const buttons = new Map(visuals.map(([id, name]) => {
    const button = Object.assign(document.createElement("button"), { type: "button", textContent: name });
    button.onclick = () => { chosen = true; show(id); };
    list.append(button);
    return [id, button] as const;
  }));

  function light() {
    if (!shown || close) return;
    const frame = document.createElement("div");
    const canvas = document.createElement("canvas");
    frame.append(canvas);
    screen.append(frame);
    const end = run(shown, canvas);
    close = () => {
      close = undefined;
      frame.classList.add("gone");
      // The old one fades while the new one starts.
      setTimeout(() => { end(); frame.remove(); }, calm() ? 0 : 480);
    };
  }
  function show(id: Visual) {
    if (id === shown) return;
    shown = id;
    wish.guitar = id === "riff";
    for (const [key, button] of buttons) button.setAttribute("aria-pressed", String(key === id));
    const button = buttons.get(id)!;
    if (list.scrollWidth > list.clientWidth) list.scrollTo({ left: button.offsetLeft - list.clientWidth / 2 + button.offsetWidth / 2, behavior: calm() ? "instant" : "smooth" });
    const name = button.textContent!;
    const letters = document.createElement("span");
    letters.ariaHidden = "true";
    [...name].forEach((letter, i) => {
      const cell = Object.assign(document.createElement("span"), { textContent: letter === " " ? "\u00a0" : letter });
      cell.style.setProperty("--i", String(i));
      letters.append(cell);
    });
    title.replaceChildren(Object.assign(document.createElement("span"), { className: "aloud", textContent: name }), letters);
    title.style.setProperty("--length", String(Math.max(6, name.length)));
    close?.();
    if (seen) light();
  }
  show(tour[0]);

  new IntersectionObserver(entries => {
    seen = entries.at(-1)!.isIntersecting;
    if (seen) { wish.guitar = shown === "riff"; light(); } else close?.();
  }, { rootMargin: "5% 0px" }).observe(find(".stage", section));
  if (calm()) return;
  whileSeen(section, (_, dt) => {
    if (chosen || (shownFor += dt) < TURN) return;
    shownFor = 0;
    step = (step + 1) % tour.length;
    show(tour[step]);
  });
}
