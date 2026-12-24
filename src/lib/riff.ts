// Strands of light that hang loosely and warble with every riff.
import type { Scene } from "./scenes";

/** The colors it has on its own. */
export const blush = ["#dba79d"];

// Guitars live in these bands, from about 220 Hz to 4 kHz. Kicks are below them
// and cymbals above.
const FROM = 10, TO = 25;

/** Listens for guitar riffs: how hard they drive, from 0 to 1. */
function ear() {
  let peak = .35, drive = 0;
  return (levels: Float32Array, dt: number) => {
    let sum = 0, top = 0;
    for (let i = FROM; i < TO; i++) { sum += levels[i]; top = Math.max(top, levels[i]); }
    const loud = sum / (TO - FROM);
    // Distortion fills the gaps between the notes, so all bands are up at once.
    let full = 0;
    for (let i = FROM; i < TO; i++) if (levels[i] > top * .7) full++;
    const dense = Math.min(1, Math.max(0, (full / (TO - FROM) - .3) / .5));
    // Loud is what is loud for this song. A quiet one still gets its moments.
    peak = Math.max(.35, loud, peak - dt * .012);
    const push = Math.min(1, Math.max(0, (loud / peak - .52) / .4)) ** 1.3 * (.25 + .75 * dense);
    drive += (push - drive) * (1 - Math.exp(-dt * (push > drive ? 15 : 5)));
    return drive;
  };
}

const near = (from: number, to: number, speed: number, dt: number) => from + (to - from) * (1 - Math.exp(-dt * speed));

/** Follows how the sound swells and dies away: 0 for its weakest moment lately, 1
 *  for its strongest. A distorted guitar is loud all the time and moves by a few
 *  decibels only, so what counts is the last second and not the whole scale. */
export function pump() {
  let [now, high, low, peak] = [-50, -50, -50, -30];
  return (raw: Float32Array, wave: Float32Array, dt: number) => {
    let guitar = 0, power = 1e-5;
    for (let i = FROM; i < TO; i++) guitar += raw[i] / (TO - FROM);
    for (const at of wave) power += at * at / wave.length;
    // Both in decibels. The bands are full at 0, and empty 54 below.
    now = near(now, (guitar - 1) * 27 + 5 * Math.log10(power), 60, dt);
    high = near(high, now, now > high ? 30 : .8, dt);
    low = near(low, now, now < low ? 30 : 1.1, dt);
    peak = Math.max(-30, high, peak - dt * .2);
    const beat = Math.min(1, Math.max(0, .38 + (now - (high + low) / 2) / Math.max(2.6, (high - low) * .74)));
    // A quiet part of the song stays smaller than a loud one.
    const part = Math.min(1, Math.max(0, 1 - (peak - high) / 20));
    return beat * beat * (3 - 2 * beat) * part;
  };
}

const COUNT = 6;
const TURN = Math.PI * 2;
/** A wave between a sine and a zigzag: straight flanks with round tips. */
const wave = (at: number) => Math.asin(.86 * Math.sin(at)) / Math.asin(.86);

/** How many steps a burst takes from the middle to the ends. */
const STEPS = 5;

export const riff: Scene = () => {
  const listen = ear(), follow = pump();
  let [torn, swell] = [0, 0];
  // How far the bundle is open: first in the middle, last at the ends.
  const open = new Float32Array(STEPS);
  // Everything below moves on without a break. The sound only decides how wide the
  // strands spread and swing and how fast the waves run, so nothing ever jumps.
  let [drift, run, shake] = [Math.random() * 40, Math.random() * 40, 0];
  // Every other strand runs the other way, a little faster or slower than the rest.
  const strands = Array.from({ length: COUNT }, (_, i) => ({
    way: (i % 2 ? -1 : 1) * (.8 + .4 * Math.random()), tight: .9 + .22 * Math.random(), start: Math.random() * TURN, own: Math.random() * TURN
  }));

  return ({ context: c, width, height, scale, dt, live, levels, raw, wave: sound, tones, strip }) => {
    torn = near(torn, listen(levels, dt), 14, dt);
    // Bursts open at once and closes a little slower. Eased twice, so it swells
    // instead of switching.
    const want = follow(raw, sound, dt) * (.6 + .4 * torn);
    swell = near(swell, want, want > swell ? 42 : 22, dt);
    open.forEach((at, i) => open[i] = near(at, i ? open[i - 1] : swell, i ? 70 : 42, dt));
    drift += dt * live * (.5 + 1.5 * torn);
    run += dt * live * (.22 + 1.5 * torn);
    shake += dt * live * (2.4 + 3 * torn) * TURN;

    const [long, wide] = strip ? [width, height] : [height, width];
    const half = strip ? height * .47 : Math.min(width * .4, height * .5);
    const points = strip ? 560 : 420, span = strip ? 2.3 : 1;
    const paths = tones.map(() => new Path2D());
    strands.forEach(({ way, tight, start, own }, s) => {
      const path = paths[s % paths.length];
      for (let i = 0; i <= points; i++) {
        const at = i / points, y = at * span;
        const step = Math.abs(at - .5) * 2 * (STEPS - 1), first = Math.min(STEPS - 2, Math.floor(step));
        const wider = open[first] + (open[first + 1] - open[first]) * (step - first);
        // Where the strand hangs. They part and meet again, in slow bulges.
        const hang = .56 * Math.sin(y * 5.1 + own + drift * .9 * way) + .3 * Math.sin(y * 10.7 - own * 2 - drift * 1.3) + (s / (COUNT - 1) - .5) * .5;
        // The wave on it is never quite even, and trembles while it runs.
        const bend = 1.5 * Math.sin(y * 7.3 + own * 3 + drift * 1.1) + .8 * Math.sin(y * 17.9 - own + drift * 1.7);
        const phase = start + TURN * (y * 12.5 * tight + run * way) + bend;
        const size = .64 + .3 * Math.sin(y * 8.3 - own * 2 + drift * 1.9 * way) + .12 * Math.sin(y * 3.1 + shake * .5 + own);
        const warble = 1 + .16 * Math.sin(shake + y * 9 + own);
        const small = .2 * Math.sin(phase * 2.3 + own - run * 3) + .06 * Math.sin(y * 210 * tight + own + drift * 5);
        // Drawn together to a cord in the gaps, thrown wide apart by the hits.
        const x = wide / 2 + half * (hang * (.07 + .53 * wider) + (wave(phase) + small) * size * warble * (.014 + .5 * wider ** 1.25));
        if (strip) { if (i) path.lineTo(at * long, x); else path.moveTo(0, x); }
        else if (i) path.lineTo(x, at * long); else path.moveTo(x, 0);
      }
    });
    c.clearRect(0, 0, width, height);
    c.globalCompositeOperation = "lighter";
    c.lineJoin = c.lineCap = "round";
    const line = (strip ? 1.9 : 4.2) * scale;
    // One path for each color, so strands that touch melt together.
    for (const [size, alpha] of [[4.6, .06], [3.5, .1], [2.6, .17], [1.8, .28], [1, 1]]) {
      if (alpha === 1) c.globalCompositeOperation = "source-over";
      c.lineWidth = line * size;
      c.globalAlpha = alpha;
      paths.forEach((path, i) => { c.strokeStyle = tones[i]; c.stroke(path); });
    }
    c.globalAlpha = 1;
  };
};
