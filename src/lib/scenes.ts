// The classic visualizers. Each returns a function that draws one frame.
import { classics, originals } from "./classics";
import { embers, orbit, sparks, spiral } from "./lights";
import { rime } from "./frost";
import type { Moving } from "./looks";
import { blush, riff } from "./riff";
import { BANDS } from "./spectrum";
import type { Inks, Visual } from "./visuals";

export type View = {
  context: CanvasRenderingContext2D; width: number; height: number;
  /** Canvas pixels per CSS pixel. */
  scale: number;
  /** Seconds of music so far; stands still while paused. */
  clock: number;
  dt: number;
  /** 1 while playing, easing to 0 when it stops. */
  live: number;
  levels: Float32Array; wave: Float32Array;
  /** The levels as they come in, without any smoothing. */
  raw: Float32Array;
  ink: Inks;
  /** The visualizer's own colors if it should keep them, otherwise the ink. */
  tones: string[];
  /** True behind the player, false in the full window. */
  strip: boolean;
};
export type Scene = () => (view: View) => void;

function mean(levels: Float32Array, from: number, to: number) {
  let sum = 0;
  for (let i = from; i < to; i++) sum += levels[i];
  return sum / (to - from);
}
/** Bass that stands out, from 0 to about 1. */
const punch = (levels: Float32Array) => Math.max(0, mean(levels, 0, 6) - .3) * 1.4;

// LED columns with caps that hang and then drop.
const bars: Scene = () => {
  const caps = new Float32Array(BANDS);
  const speed = new Float32Array(BANDS);
  return ({ context: c, width, height, scale, dt, levels, ink, strip }) => {
    const cell = (strip ? 6 : 11) * scale;
    const gap = (strip ? 2 : 3) * scale;
    const reach = height * (strip ? .96 : .7);
    const column = width / BANDS;
    const paint = c.createLinearGradient(0, height, 0, height - reach);
    paint.addColorStop(0, ink.css[0]);
    paint.addColorStop(.5, ink.css[2]);
    paint.addColorStop(.95, ink.css[1]);
    c.clearRect(0, 0, width, height);
    c.fillStyle = paint;
    for (let i = 0; i < BANDS; i++) {
      const rows = Math.round(levels[i] ** 1.7 * reach / cell);
      speed[i] += dt * 1.5;
      caps[i] = Math.max(rows * cell, caps[i] - speed[i] * dt * reach);
      if (caps[i] === rows * cell) speed[i] = -.35;
      const x = i * column + gap / 2;
      c.globalAlpha = .9;
      c.fillRect(x, height - rows * cell, column - gap, rows * cell);
      c.globalAlpha = 1;
      const cap = Math.round(caps[i] / cell) * cell;
      if (cap) c.fillRect(x, height - cap - cell, column - gap, cell);
    }
    for (let y = height; y > 0; y -= cell) c.clearRect(0, y - gap, width, gap);
  };
};

function trace(c: CanvasRenderingContext2D, wave: Float32Array, at: (i: number, value: number) => [number, number], close = false) {
  c.beginPath();
  let [px, py] = at(0, wave[0]);
  c.moveTo(px, py);
  for (let i = 1; i < wave.length; i++) {
    const [x, y] = at(i, wave[i]);
    c.quadraticCurveTo(px, py, (px + x) / 2, (py + y) / 2);
    [px, py] = [x, y];
  }
  if (close) c.closePath(); else c.lineTo(px, py);
}

// An oscilloscope: one bright line that leaves a glow behind it.
const scope: Scene = () => {
  let gain = 1;
  return ({ context: c, width, height, scale, dt, wave, ink, strip }) => {
    let peak = 0;
    for (const value of wave) peak = Math.max(peak, Math.abs(value));
    gain += (Math.min(5, .9 / Math.max(.05, peak)) - gain) * Math.min(1, dt * 2);
    c.globalCompositeOperation = "destination-out";
    c.fillStyle = `rgb(0 0 0 / ${1 - Math.exp(-dt * 16)})`;
    c.fillRect(0, 0, width, height);
    c.globalCompositeOperation = "source-over";
    const paint = c.createLinearGradient(0, 0, width, 0);
    ink.css.forEach((color, i) => paint.addColorStop([.5, 1, 0][i], color));
    c.strokeStyle = paint;
    c.lineJoin = "round";
    trace(c, wave, (i, value) => [i / (wave.length - 1) * width, height * .5 - Math.max(-1, Math.min(1, value * gain)) * height * (strip ? .44 : .34)]);
    for (const [line, alpha] of strip ? [[7, .14], [2, 1]] : [[22, .07], [9, .16], [3, 1]]) {
      c.lineWidth = line * scale;
      c.globalAlpha = alpha;
      c.stroke();
    }
    c.globalAlpha = 1;
  };
};

// Flying through space, faster with the bass.
const stars: Scene = () => {
  const field = Array.from({ length: 620 }, () => ({ x: Math.random() * 2 - 1, y: Math.random() * 2 - 1, z: Math.random(), ink: Math.random() }));
  return ({ context: c, width, height, scale, dt, live, levels, ink, strip }) => {
    c.clearRect(0, 0, width, height);
    const step = dt * live * (.09 + punch(levels) * 1.1);
    const reach = Math.max(width, height) * .5;
    c.lineCap = "round";
    for (const star of strip ? field.slice(0, 260) : field) {
      const before = star.z + .012 + step * 1.6;
      star.z -= step;
      if (star.z < .04) { star.x = Math.random() * 2 - 1; star.y = Math.random() * 2 - 1; star.z = 1; continue; }
      const x = width / 2 + star.x / star.z * reach * .5;
      const y = height / 2 + star.y / star.z * reach * (strip ? .16 : .5);
      if (x < 0 || x > width || y < 0 || y > height) { star.z = Math.min(star.z, .05); continue; }
      const near = 1 - star.z;
      c.globalAlpha = Math.min(1, near * 1.5) * (strip ? .75 : 1);
      c.strokeStyle = star.ink < .55 ? ink.text : ink.css[Math.floor(star.ink * 97) % 3];
      c.lineWidth = (.6 + near * near * 2.6) * scale;
      c.beginPath();
      c.moveTo(width / 2 + star.x / before * reach * .5, height / 2 + star.y / before * reach * (strip ? .16 : .5));
      c.lineTo(x, y);
      c.stroke();
    }
    c.globalAlpha = 1;
  };
};

// Every frame zooms and turns the last one, then draws the sound in the middle.
const tunnel: Scene = () => {
  let [front, back] = [document.createElement("canvas"), document.createElement("canvas")];
  return ({ context: c, width, height, scale, clock, dt, live, levels, wave, ink, strip }) => {
    const [w, h] = [Math.ceil(width / 2), Math.ceil(height / 2)];
    if (front.width !== w || front.height !== h) for (const canvas of [front, back]) { canvas.width = w; canvas.height = h; }
    [front, back] = [back, front];
    const f = front.getContext("2d")!;
    const beat = punch(levels);
    f.globalCompositeOperation = "copy";
    f.globalAlpha = Math.exp(-dt * (strip ? 1.5 : .85));
    f.setTransform(1, 0, 0, 1, w / 2, h / 2);
    f.rotate(Math.sin(clock * .23) * dt * .9);
    const zoom = 1 + dt * live * (.55 + beat * 1.6);
    f.scale(zoom, zoom);
    f.drawImage(back, -w / 2, -h / 2);
    f.globalCompositeOperation = "source-over";
    f.setTransform(1, 0, 0, 1, w / 2, h / 2);
    f.globalAlpha = .9 * live;
    const radius = Math.min(w, h) * (strip ? .3 : .27) * (1 + beat * .3);
    for (let ring = 0; ring < 3; ring++) {
      f.strokeStyle = ink.css[ring];
      f.lineWidth = (1 + levels[ring * 11 + 3] * 3) * scale / 1.4;
      trace(f, wave, (i, value) => {
        const angle = i / wave.length * Math.PI * 2 + clock * (.3 + ring * .17) * (ring === 1 ? -1 : 1);
        // Fade the ends into each other so the ring closes without a step.
        const seam = Math.sin(i / (wave.length - 1) * Math.PI);
        const r = radius * (1 + ring * .16 + value * seam * 1.1);
        return [Math.cos(angle) * r * (strip ? 2.6 : 1), Math.sin(angle) * r];
      }, true);
      f.stroke();
    }
    c.globalCompositeOperation = "copy";
    c.drawImage(front, 0, 0, width, height);
    c.globalCompositeOperation = "source-over";
  };
};

// Slow overlapping waves of color, as in old demos.
const plasma: Scene = () => {
  const small = document.createElement("canvas");
  const ramp = new Uint8ClampedArray(256 * 3);
  let ramped: unknown;
  let heat = 0;
  return ({ context: c, width, height, scale, clock, dt, levels, ink, strip }) => {
    if (ramped !== ink) {
      ramped = ink;
      // Dark, first color, dark, second, dark, third.
      for (let i = 0; i < 256; i++) {
        const at = i / 256 * 3;
        const glow = Math.sin((at % 1) * Math.PI) ** 2;
        for (let j = 0; j < 3; j++) ramp[i * 3 + j] = ink.bytes[Math.floor(at)][j] * glow;
      }
    }
    const cell = (strip ? 5 : 9) * scale;
    const [w, h] = [Math.ceil(width / cell), Math.ceil(height / cell)];
    if (small.width !== w || small.height !== h) { small.width = w; small.height = h; }
    const s = small.getContext("2d")!;
    const image = s.createImageData(w, h);
    heat += (punch(levels) - heat) * Math.min(1, dt * 7);
    const [t, zoom] = [clock * .55, strip ? .11 : .062];
    const [cx, cy] = [w * (.5 + .34 * Math.sin(t * .7)), h * (.5 + .34 * Math.cos(t * .9))];
    for (let y = 0, i = 0; y < h; y++) {
      const row = Math.sin(y * zoom * 1.3 - t * 1.2);
      for (let x = 0; x < w; x++, i += 4) {
        const value = Math.sin(x * zoom + t) + row + Math.sin((x + y) * zoom * .7 + t * .8) + Math.sin(Math.hypot(x - cx, y - cy) * zoom * 1.5 - t * 2 - heat * 3);
        const at = (Math.floor((value + 4) * 32 + clock * 9) & 255) * 3;
        const [r, g, b] = [ramp[at], ramp[at + 1], ramp[at + 2]];
        image.data[i] = r; image.data[i + 1] = g; image.data[i + 2] = b;
        image.data[i + 3] = Math.max(r, g, b) * (.5 + heat * .7);
      }
    }
    s.putImageData(image, 0, 0);
    c.clearRect(0, 0, width, height);
    c.drawImage(small, 0, 0, w * cell, h * cell);
  };
};

export const scenes: Record<Exclude<Visual, "ink" | "bokeh" | "frost" | Moving>, Scene> = { riff, orbit, spiral, bars, scope, stars, tunnel, plasma, ...classics };
/** Those that have colors of their own. */
export const natural: Partial<Record<Visual, string[]>> = { ...originals, riff: blush, orbit: embers, spiral: sparks, frost: rime };
