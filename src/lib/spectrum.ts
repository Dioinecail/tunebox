import { commands } from "./bindings";

export const BANDS = 32;
/** The latest waveform from -1 to 1. Steady tones stand still. */
export const wave = new Float32Array(128);
const target = new Float32Array(BANDS);
const levels = new Float32Array(BANDS);
let users = 0;
let timer = 0;
let last = 0;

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

/** Band levels from 0 to 1, smoothed. Rises fast and falls slowly, like a meter. */
export function sample(now: number) {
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

export function average(from: number, to: number) {
  let sum = 0;
  for (let i = from; i < to; i++) sum += levels[i];
  return sum / (to - from);
}
