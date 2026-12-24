// Draws the visualizers picture by picture. The full window, the player and the
// small previews all use these, so they can't look different.
import { Bokeh } from "./bokeh";
import { measure } from "./canvas";
import { originals } from "./classics";
import { calm, Feedback, type Paint } from "./feedback";
import { Fluid, type Splat } from "./fluid";
import { PANE, water } from "./frost";
import { Press } from "./glsl";
import { swell } from "./lights";
import { looks, type Look, type Moving, type Own } from "./looks";
import { blend, bytes, type RGB } from "./palette";
import { natural, scenes } from "./scenes";
import type { Sound } from "./spectrum";
import type { Inks, Visual } from "./visuals";

export type Flat = Exclude<Visual, "ink" | "bokeh" | "frost" | Moving>;
type Moment = {
  now: number; dt: number;
  /** 1 while playing, easing to 0 when it stops. */
  live: number;
  ink: Inks;
  /** Use the colors a visualizer had in Windows Media Player. */
  original: boolean;
};
export type Painter = {
  /** Draws the next picture and returns how opaque the canvas should be. */
  draw(moment: Moment): number;
  destroy(): void;
};

/** The classic visualizers, on a plain canvas. */
export function paintScene(canvas: HTMLCanvasElement, name: Flat, strip: boolean, sound: Sound): Painter {
  const context = canvas.getContext("2d")!;
  const draw = scenes[name]();
  const own = originals[name as keyof typeof originals];
  const colors = natural[name];
  let clock = 0;
  return {
    draw({ now, dt, live, ink, original }) {
      clock += dt * live;
      const { width, height, scale } = measure(canvas);
      if (canvas.width !== width || canvas.height !== height) { canvas.width = width; canvas.height = height; }
      // Meters should jump with the music. The others look better gliding.
      const heard = own ? sound.glide(now) : { levels: sound.sample(now), wave: sound.wave };
      draw({ context, width, height, scale, clock, dt, live, raw: sound.raw, ...heard, ink, tones: original && colors ? colors : ink.css, strip });
      return live * (own && !strip ? 1 : ink.shine);
    },
    destroy() {}
  };
}

const black: RGB = [0, 0, 0];
const white: RGB = [255, 255, 255];
const mix = (a: RGB, b: RGB, at: number) => blend(a, b, at) as RGB;
const authentic = (own: Own) => ({ ramp: own.ramp.map(bytes) as RGB[], first: bytes(own.first), second: bytes(own.second) });
const themed = ({ bytes: [one, two, three] }: Inks) => ({
  ramp: [mix(one, black, .93), mix(one, black, .62), mix(one, black, .12), three, mix(three, white, .55)], first: two, second: mix(two, white, .5)
});

/** The visualizers that draw into their own moving picture. */
export function paintMoving(canvas: HTMLCanvasElement, name: Moving, strip: boolean, sound: Sound, start?: { look: number; clock: number }): Painter {
  const screen = new Feedback(canvas, strip ? 96 : 400, strip);
  const list: Look[] = looks[name];
  const warp = { ...calm };
  let at = start?.look ?? Math.floor(Math.random() * list.length);
  let clock = start?.clock ?? Math.random() * 60;
  let colors = authentic(list[at].own);
  let first = true;
  let age = 0;
  let slow = 0;
  let beatAt = 0;
  let beats = 0;
  return {
    draw({ now, dt, live, ink, original }) {
      clock += dt * live;
      age += dt * live;
      const { levels, wave } = sound.glide(now);
      const [bass, mid, high] = [sound.average(0, 6), sound.average(8, 20), sound.average(20, 31)].map(level => Math.max(0, level - .2) * 1.2);
      const beat = bass > slow * 1.3 + .05 && now - beatAt > 230;
      if (beat) { beatAt = now; beats++; }
      slow += (bass - slow) * Math.min(1, dt * 2.2);
      // Change over on a kick, or without one if the song has none.
      if (list.length > 1 && (age > 22 && beat || age > 32)) { at = (at + 1) % list.length; age = 0; }
      const look = list[at];
      screen.resize();
      look.draw({ pen: screen.pen, warp, clock, age, dt, levels, wave, bass, mid, high, beat, beats, wide: screen.aspect, tall: screen.high });
      if (live < .05) screen.pen.count = 0;
      screen.step(dt, clock, warp);
      const to = original ? authentic(look.own) : themed(ink);
      const ease = first ? 1 : Math.min(1, dt * 1.6);
      first = false;
      colors = { ramp: colors.ramp.map((c, i) => mix(c, to.ramp[i], ease)), first: mix(colors.first, to.first, ease), second: mix(colors.second, to.second, ease) };
      const paint: Paint = { ...colors, gain: look.gain ?? 1.2, bands: look.bands ?? 0 };
      screen.show(clock, paint);
      return Math.min(1, live * 1.1) * (strip ? ink.shine : 1);
    },
    destroy: () => screen.destroy()
  };
}

/** Stands in for a cover: the three colors as soft lights on black. */
function unknown(ink: Inks) {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 128;
  const context = canvas.getContext("2d")!;
  context.fillRect(0, 0, 128, 128);
  [[30, 38, 62], [98, 92, 58], [92, 24, 40]].forEach(([x, y, size], i) => {
    const light = context.createRadialGradient(x, y, 0, x, y, size);
    light.addColorStop(0, ink.css[i]);
    light.addColorStop(1, "transparent");
    context.fillStyle = light;
    context.fillRect(0, 0, 128, 128);
  });
  return canvas;
}

/** The cover out of focus, with lights and shadows drifting over it. */
export function paintBokeh(canvas: HTMLCanvasElement, strip: boolean, sound: Sound) {
  const lens = new Bokeh(canvas, strip);
  const at: [number, number] = [0, 0];
  let clock = 40;
  let cover: HTMLCanvasElement | undefined;
  let blank: string | undefined;
  let waiting = true;
  let faded = 0;
  const painter: Painter & { gaze: [number, number]; dress(cover?: HTMLCanvasElement): void } = {
    /** Where the listener looks from, -1 to 1 each way. */
    gaze: [0, 0],
    dress(next) {
      waiting = false;
      if (next && next === cover) return;
      cover = next;
      blank = undefined;
      if (cover) lens.dress(cover);
    },
    draw({ now, dt, live, ink, original }) {
      if (waiting) return 0;
      // Without a cover the colors make the picture, and make it again when they change.
      if (!cover && blank !== ink.css.join()) { blank = ink.css.join(); lens.dress(unknown(ink)); }
      clock += dt * live;
      const { levels } = sound.glide(now);
      const ease = 1 - Math.exp(-dt * 2.2);
      const drift = [Math.sin(clock * .11) * .7, Math.cos(clock * .083) * .6];
      for (const i of [0, 1]) at[i] += (painter.gaze[i] * .9 + drift[i] - at[i]) * ease;
      lens.resize();
      lens.show(dt, {
        time: clock, live, bass: Math.max(0, sound.average(0, 6) - .2), levels: Array.from({ length: 8 }, (_, i) => levels[i * 3 + 1]),
        gaze: at, inks: ink.linear, tint: original || !cover ? 0 : .5
      });
      faded = Math.min(1, faded + dt * 2.5);
      return faded * (strip ? ink.shine * (cover ? .45 + .55 * live : live) : 1);
    },
    destroy: () => lens.destroy()
  };
  return painter;
}

/** A frozen window with water running down it. */
export function paintFrost(canvas: HTMLCanvasElement, strip: boolean, sound: Sound): Painter {
  const press = new Press(canvas);
  // The player shows a small part of the window, or its drops would be dots.
  const zoom = strip ? .3 : 1;
  const wide = () => canvas.width / canvas.height * zoom;
  const { step, values } = water(() => ({ wide: wide(), high: zoom }));
  const [low, whole, cymbals] = [swell(0, 6, 18, 4), swell(4, 30, 4, 1.2), swell(20, 31, 16, 5)];
  let [clock, faded, before, ice] = [Math.random() * 200, 0, 0, 0];
  return {
    draw({ now, dt, live, ink, original }) {
      const { width, height } = measure(canvas);
      press.resize(width, height);
      clock += dt * live;
      const levels = sound.sample(now);
      const [bass, loud, high] = [low(levels, dt), whole(levels, dt), cymbals(levels, dt)];
      const calmer = sound.glide(now).levels;
      step(dt * live, bass, loud, bass > .45 && bass > before + .02);
      before = bass;
      ice += (loud - ice) * (1 - Math.exp(-dt * .8));
      const cold = (natural.frost ?? []).map(bytes) as RGB[];
      const [one, two] = ink.bytes;
      const [shade, fog, lamp] = original ? cold : [mix(mix(cold[0], one, .5), black, .22), mix(cold[1], one, .34), mix(two, white, .38)];
      const drawn = press.draw(PANE, {
        time: clock, aspect: width / height, zoom, bass, high, ice: (strip ? .035 : .1) * (1 + ice * .7), sharp: zoom / height,
        levels: Array.from({ length: 8 }, (_, i) => Math.max(0, calmer[i * 4 + 1] - .12) * 1.1),
        shade: shade.map(c => c / 255), fog: fog.map(c => c / 255), lamp: lamp.map(c => c / 255), ...values()
      }, width, height);
      if (drawn) faded = Math.min(1, faded + dt * 2.5);
      return faded * Math.min(1, live * 1.1) * (strip ? .42 * ink.shine : 1);
    },
    destroy: () => press.destroy()
  };
}

/** Smoke that the music stirs. */
export function paintInk(canvas: HTMLCanvasElement, strip: boolean, sound: Sound, [flow, detail] = strip ? [40, 110] : [132, 520]) {
  const fluid = new Fluid(canvas, flow, detail);
  let slow = 0;
  let beatAt = 0;
  let turn = 0;

  function drive(now: number, dt: number, aspect: number, colors: RGB[]) {
    sound.sample(now);
    const energy = [sound.average(0, 7), sound.average(9, 19), sound.average(20, 31)].map(level => Math.max(0, level - .16) ** 1.6 * 1.5);
    const splats: Splat[] = [];
    energy.forEach((power, i) => {
      if (power < .01) return;
      // The accent is far brighter than the other two, so it needs less dye.
      const dye = power * dt * [1, 1.15, .5][i];
      const force = (strip ? 34 : 15) * power * dt;
      // Opposite pairs balance out. A single source would blow all the smoke
      // to one side of the window.
      for (const side of strip ? [0] : [0, Math.PI]) {
        const angle = now * .00062 * (1 + i * .23) * (i === 1 ? -1 : 1) + i * 1.05 + side;
        const x = strip ? .5 + .47 * Math.sin(angle * .62 + i * 1.3) : .5 + Math.cos(angle) * .34 / aspect;
        const y = strip ? .5 + .32 * Math.cos(angle * 1.7) : .56 + Math.sin(angle) * .34;
        const turn = i === 1 ? -1 : 1;
        const along = strip ? [Math.cos(angle * .62 + i * 1.3), -.35 * Math.sin(angle * 1.7)]
          : [-Math.sin(angle) * turn + Math.cos(angle) * .55, Math.cos(angle) * turn + Math.sin(angle) * .55];
        splats.push({
          x, y, vx: along[0] * force, vy: along[1] * force,
          radius: strip ? .34 : .045 + power * .03, color: colors[i], dye: dye * (strip ? 3.4 : 5.5)
        });
      }
    });
    // A kick is bass that jumps clear of its own recent average.
    const bass = energy[0];
    if (bass > slow * 1.35 + .06 && now - beatAt > 210) {
      beatAt = now;
      turn += 1;
      const count = strip ? 2 : 6;
      for (let i = 0; i < count; i++) {
        const angle = i / count * Math.PI * 2 + turn * .7;
        const color = colors[(turn + i) % 3];
        const push = Math.min(1, bass);
        splats.push(strip
          ? { x: (turn * .37 + i * .5) % 1, y: .5, vx: 0, vy: (i ? 1.5 : -1.5) * push, radius: .4, color, dye: (color === colors[2] ? .14 : .26) * push }
          : { x: .5 + Math.cos(angle) * .29 / aspect, y: .56 + Math.sin(angle) * .29, vx: Math.cos(angle) * 1.5 * push, vy: Math.sin(angle) * 1.5 * push, radius: .05, color, dye: (color === colors[2] ? .2 : .42) * push });
      }
    }
    slow += (bass - slow) * Math.min(1, dt * 2.2);
    return splats;
  }

  const painter: Painter & { idle: number; pushes: Splat[] } = {
    /** Seconds without anything new. */
    idle: 0,
    /** Smoke to add with the next picture. */
    pushes: [],
    draw({ now, dt, live, ink }) {
      fluid.resize();
      const splats = [...(live ? drive(now, dt, canvas.width / canvas.height, ink.linear) : []), ...painter.pushes.splice(0)];
      painter.idle = splats.length ? 0 : painter.idle + dt;
      fluid.step(dt, splats);
      fluid.show(strip ? 4 : 7, strip ? 1.5 : 1.9, ink.shine, Math.min(1, ink.vivid * 2));
      return 1;
    },
    destroy: () => fluid.destroy()
  };
  return painter;
}
