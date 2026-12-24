// Small pictures of the visualizers. Each one runs for a few seconds to a
// made-up song and is photographed, in the colors it would have right now.
import { picture } from "./covers";
import { looks, type Moving } from "./looks";
import { paintBokeh, paintFrost, paintInk, paintMoving, paintScene, type Flat, type Painter } from "./painters";
import { BANDS, meter, type Sound } from "./spectrum";
import { natural } from "./scenes";
import type { Inks, Visual } from "./visuals";

const WIDTH = 480;
const HEIGHT = 300;
const STEP = 1 / 40;
/** Long enough to fill the picture, and just after a kick. */
const LENGTH = 4.6;

/** A kick twice a second, with chords and a melody wandering above it. The one
 *  that waits for guitars gets some. */
function song(id: Visual) {
  const target = new Float32Array(BANDS);
  const wave = new Float32Array(128);
  return {
    sound: meter(target, wave),
    play(time: number) {
      const kick = Math.exp(-(time % .5) * 6);
      const snare = Math.exp(-((time + .5) % 1) * 8);
      const tune = 15 + Math.sin(time * 1.9) * 5 + Math.sin(time * 3.1) * 2;
      for (let i = 0; i < BANDS; i++) {
        const low = Math.max(0, 1 - i / 7) * (.35 + .6 * kick);
        const middle = .3 + .16 * Math.sin(i * 1.7 + time * 2.3) + .42 * Math.exp(-(((i - tune) / 2.2) ** 2));
        const high = i > 19 ? .3 * snare : 0;
        const guitar = id === "riff" && i > 8 && i < 26 ? .92 * Math.exp(-(time % .75) * 1.1) * (time % 6 < 4.8 ? 1 : .1) : 0;
        target[i] = Math.max(guitar, Math.min(1, low + middle * (1 - i / 60) + high));
      }
      for (let i = 0; i < 128; i++) {
        const at = i / 127 * Math.PI * 2;
        wave[i] = (.5 * Math.sin(at * 2 + time * 1.3) + .26 * Math.sin(at * 5 - time * 2.1) + .13 * Math.sin(at * 11 + time * 3)) * (.55 + .45 * kick);
      }
    }
  };
}

/** The colors to use, and the song whose cover one of them blurs. */
type Mood = { ink: Inks; original: boolean; song?: number };

function open(id: Visual, sound: Sound, cover?: HTMLCanvasElement) {
  const canvas = document.createElement("canvas");
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  const bokeh = id === "bokeh" ? paintBokeh(canvas, false, sound) : undefined;
  bokeh?.dress(cover);
  const painter: Painter = bokeh ?? (id === "ink" ? paintInk(canvas, false, sound, [96, 300])
    : id === "frost" ? paintFrost(canvas, false, sound)
    : id in looks ? paintMoving(canvas, id as Moving, false, sound, { look: 0, clock: 12 })
    : paintScene(canvas, id as Flat, false, sound));
  return { canvas, painter };
}

const taken = new Map<Visual, { look: string; print: HTMLCanvasElement }>();
const next = () => new Promise<number>(requestAnimationFrame);

/** Photographs the visualizers one after the other without holding up the
 *  interface. Returns a function that stops it. */
export function photograph(ids: readonly Visual[], { ink, original, song: track }: Mood, show: (id: Visual, print: HTMLCanvasElement) => void) {
  let stopped = false;
  void (async () => {
    for (const id of ids) {
      const own = original && (id in looks || id in natural);
      const covered = id === "bokeh";
      const look = own ? "own" : [...ink.css, ink.text, ink.shine, covered && track, covered && original].join();
      const ready = taken.get(id);
      if (ready) show(id, ready.print);
      if (ready?.look === look) continue;
      const { sound, play } = song(id);
      const cover = covered ? await picture(track) : undefined;
      if (stopped) return;
      let set: ReturnType<typeof open>;
      try { set = open(id, sound, cover); } catch { continue; /* It wouldn't run on this computer either. */ }
      let opacity = 1;
      let patience = 600;
      for (let time = 0; time < LENGTH && patience--;) {
        const now = await next();
        if (stopped) break;
        // The graphics processor works on its own time, so count pictures as well.
        for (let i = 0; i < 24 && time < LENGTH && performance.now() - now < 9; i++, time += STEP) {
          play(time);
          opacity = set.painter.draw({ now: 1000 + time * 1000, dt: STEP, live: 1, ink, original });
          // It is still getting ready.
          if (!opacity) break;
        }
      }
      // A canvas only holds its picture until the browser gets a turn.
      const print = document.createElement("canvas");
      print.width = WIDTH * .75;
      print.height = HEIGHT * .75;
      const context = print.getContext("2d")!;
      context.imageSmoothingQuality = "high";
      context.globalAlpha = opacity;
      context.drawImage(set.canvas, 0, 0, print.width, print.height);
      set.painter.destroy();
      if (stopped) return;
      taken.set(id, { look, print });
      show(id, print);
    }
  })();
  return () => { stopped = true; };
}

/** Lets a preview move while the pointer rests on it. */
export function enliven(canvas: HTMLCanvasElement, options: () => Mood & { id: Visual; cover?: HTMLCanvasElement }) {
  const { id, cover } = options();
  const { sound, play } = song(id);
  let set: ReturnType<typeof open>;
  try { set = open(id, sound, cover); } catch { return; }
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  const context = canvas.getContext("2d")!;
  let last = performance.now();
  let time = 0;
  let frame = requestAnimationFrame(function draw(now) {
    frame = requestAnimationFrame(draw);
    const dt = Math.min(.05, (now - last) / 1000);
    if (dt < .012) return;
    last = now;
    time += dt;
    play(time);
    const { ink, original } = options();
    context.clearRect(0, 0, WIDTH, HEIGHT);
    context.globalAlpha = set.painter.draw({ now: 1000 + time * 1000, dt, live: 1, ink, original });
    context.drawImage(set.canvas, 0, 0);
  });
  return { destroy() { cancelAnimationFrame(frame); set.painter.destroy(); } };
}
