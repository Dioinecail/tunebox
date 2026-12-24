// Strands of light that hang loosely and warble with every riff.
import type { Scene } from "./scenes";

/** The colors it has on its own. */
export const blush = ["#dba79d"];

// Guitars live in these bands, from about 220 Hz to 4 kHz. Kicks are below them
// and cymbals above.
const FROM = 10, TO = 25;

/** Listens for guitar riffs: how hard they drive, and when the next stroke comes. */
export function ear() {
  const before = new Float32Array(TO);
  let peak = .35, usual = 0, rise = 0, drive = 0, rest = 0, due = 0;
  return (levels: Float32Array, dt: number) => {
    let sum = 0, top = 0, jump = 0;
    for (let i = FROM; i < TO; i++) {
      sum += levels[i];
      top = Math.max(top, levels[i]);
      jump += Math.max(0, levels[i] - before[i]);
      before[i] = levels[i];
    }
    const loud = sum / (TO - FROM);
    // Distortion fills the gaps between the notes, so all bands are up at once.
    let full = 0;
    for (let i = FROM; i < TO; i++) if (levels[i] > top * .7) full++;
    const dense = Math.min(1, Math.max(0, (full / (TO - FROM) - .3) / .5));
    // Loud is what is loud for this song. A quiet one still gets its moments.
    peak = Math.max(.35, loud, peak - dt * .012);
    const push = Math.min(1, Math.max(0, (loud / peak - .52) / .4)) ** 1.3 * (.25 + .75 * dense);
    drive += (push - drive) * (1 - Math.exp(-dt * (push > drive ? 15 : 5)));
    // A stroke stands out from how much the sound usually moves. A snare does as
    // well, but it is gone again right away, so wait for what follows.
    const speed = jump / (TO - FROM) / Math.max(dt, .004);
    rise += (speed - rise) * (1 - Math.exp(-dt * 40));
    rest += dt;
    due = rise > usual * 1.7 + .35 && push > .12 ? .08 : due - dt;
    const stroke = due > 0 && drive > .4 && rest > .1;
    if (stroke) rest = due = 0;
    usual += (speed - usual) * (1 - Math.exp(-dt * 2.4));
    return { drive, stroke };
  };
}

const COUNT = 6;
const TURN = Math.PI * 2;
/** A wave between a sine and a zigzag: straight flanks with round tips. */
const wave = (at: number) => Math.asin(.86 * Math.sin(at)) / Math.asin(.86);

export const riff: Scene = () => {
  const listen = ear();
  let [hit, goal, torn] = [0, 0, 0];
  // Everything below moves on without a break. The guitar only decides how wide
  // the waves swing and how fast they run, so nothing ever jumps.
  let [drift, run, shake] = [Math.random() * 40, Math.random() * 40, 0];
  // Every other strand runs the other way, a little faster or slower than the rest.
  const strands = Array.from({ length: COUNT }, (_, i) => ({
    way: (i % 2 ? -1 : 1) * (.8 + .4 * Math.random()), tight: .9 + .22 * Math.random(), start: Math.random() * TURN, own: Math.random() * TURN
  }));

  return ({ context: c, width, height, scale, dt, live, levels, tones, strip }) => {
    const { drive, stroke } = listen(levels, dt);
    if (stroke) hit = 1;
    hit *= Math.exp(-dt * 5);
    // Eased twice, so a stroke swells up instead of switching on.
    const want = drive * (.56 + .44 * hit);
    goal += (want - goal) * (1 - Math.exp(-dt * (want > goal ? 22 : 5)));
    torn += (goal - torn) * (1 - Math.exp(-dt * 24));
    drift += dt * live * (.5 + 1.5 * torn);
    run += dt * live * (.22 + 1.5 * torn);
    shake += dt * live * (2.4 + 3 * torn) * TURN;

    // Only the hardest strokes swing all the way out.
    const swing = .042 + .17 * torn + .2 * torn ** 4;
    const [long, wide] = strip ? [width, height] : [height, width];
    const half = strip ? height * .47 : Math.min(width * .4, height * .5);
    const points = strip ? 560 : 420, span = strip ? 2.3 : 1;
    const paths = tones.map(() => new Path2D());
    strands.forEach(({ way, tight, start, own }, s) => {
      const path = paths[s % paths.length];
      for (let i = 0; i <= points; i++) {
        const at = i / points, y = at * span;
        // Where the strand hangs. They part and meet again, in slow bulges.
        const hang = .56 * Math.sin(y * 5.1 + own + drift * .9 * way) + .3 * Math.sin(y * 10.7 - own * 2 - drift * 1.3) + (s / (COUNT - 1) - .5) * .5;
        // The wave on it is never quite even, and trembles while it runs.
        const bend = 1.5 * Math.sin(y * 7.3 + own * 3 + drift * 1.1) + .8 * Math.sin(y * 17.9 - own + drift * 1.7);
        const phase = start + TURN * (y * 12.5 * tight + run * way) + bend;
        const swell = .64 + .3 * Math.sin(y * 8.3 - own * 2 + drift * 1.9 * way) + .12 * Math.sin(y * 3.1 + shake * .5 + own);
        const warble = 1 + .16 * Math.sin(shake + y * 9 + own);
        const small = .2 * Math.sin(phase * 2.3 + own - run * 3) + .06 * Math.sin(y * 210 * tight + own + drift * 5);
        const x = wide / 2 + half * (hang * (.36 + .12 * torn) + (wave(phase) + small) * swell * warble * swing);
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
