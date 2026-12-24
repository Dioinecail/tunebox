import { commands } from "./bindings";

export const BANDS = 32;
/** The latest waveform from -1 to 1. Steady tones stand still. */
export const wave = new Float32Array(128);
const target = new Float32Array(BANDS);
let users = 0;
let timer = 0;

async function poll() {
  const started = performance.now();
  if (!document.hidden) {
    try {
      const sound = await commands.getSpectrum();
      sound.levels.forEach((level, i) => target[i] = level / 255);
      sound.wave.forEach((value, i) => wave[i] = (value - 128) / 127);
    } catch {
      target.fill(0);
      wave.fill(0);
    }
  }
  if (users) timer = window.setTimeout(poll, Math.max(4, 30 - (performance.now() - started)));
}

/** Keep the levels updating until the returned function is called. */
export function hear() {
  if (++users === 1) void poll();
  return () => {
    if (--users === 0) {
      clearTimeout(timer);
      target.fill(0);
      wave.fill(0);
    }
  };
}

/** Turns raw levels and a waveform into something pleasant to look at. */
export function meter(target: Float32Array, wave: Float32Array) {
  const levels = new Float32Array(BANDS);
  const calmLevels = new Float32Array(BANDS);
  const calmWave = new Float32Array(128);
  let last = 0;
  let settled = 0;

  /** Band levels from 0 to 1, smoothed. Rises fast and falls slowly, like a meter. */
  function sample(now: number) {
    const dt = Math.min(.1, (now - last) / 1000);
    if (dt > 0) {
      last = now;
      const rise = 1 - Math.exp(-dt * 34);
      const fall = 1 - Math.exp(-dt * 7);
      for (let i = 0; i < BANDS; i++) {
        const gap = target[i] - levels[i];
        levels[i] += gap * (gap > 0 ? rise : fall);
      }
    }
    return levels;
  }

  /** The same sound for shapes that should glide. The waveform is a new one about
   *  30 times a second, so anything that follows it directly shakes. */
  function glide(now: number) {
    sample(now);
    const dt = Math.min(.1, (now - settled) / 1000);
    if (dt > 0) {
      settled = now;
      const rise = 1 - Math.exp(-dt * 9);
      const fall = 1 - Math.exp(-dt * 3.2);
      for (let i = 0; i < BANDS; i++) {
        const gap = levels[i] - calmLevels[i];
        calmLevels[i] += gap * (gap > 0 ? rise : fall);
      }
      const ease = 1 - Math.exp(-dt * 7);
      for (let i = 0; i < 128; i++) {
        // Neighbours are averaged, which rounds the corners off as well.
        const at = (wave[Math.max(0, i - 2)] + wave[Math.max(0, i - 1)] * 2 + wave[i] * 3 + wave[Math.min(127, i + 1)] * 2 + wave[Math.min(127, i + 2)]) / 9;
        calmWave[i] += (at - calmWave[i]) * ease;
      }
    }
    return { levels: calmLevels, wave: calmWave };
  }

  function average(from: number, to: number) {
    let sum = 0;
    for (let i = from; i < to; i++) sum += levels[i];
    return sum / (to - from);
  }

  return { raw: target, wave, sample, glide, average };
}
export type Sound = ReturnType<typeof meter>;

/** What is playing. */
export const music = meter(target, wave);
export const { sample, average } = music;
