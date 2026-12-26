// Strands of light that every riff runs down through.
import type { Scene, View } from "./scenes";
import { BANDS } from "./spectrum";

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
 *  decibels only, so what counts is the last moment and not the whole scale. A note
 *  that is held sinks back at once, which leaves room for the next hit. */
function pump(from = FROM, to = TO) {
  let [now, high, low, peak] = [-50, -50, -50, -30];
  return (raw: Float32Array, wave: Float32Array, dt: number) => {
    let guitar = 0, power = 1e-5;
    for (let i = from; i < to; i++) guitar += raw[i] / (to - from);
    for (const at of wave) power += at * at / wave.length;
    // Both in decibels. The bands are full at 0, and empty 54 below.
    now = near(now, (guitar - 1) * 27 + 5 * Math.log10(power), 60, dt);
    high = near(high, now, now > high ? 40 : 2.6, dt);
    low = near(low, now, now < low ? 40 : 3.4, dt);
    peak = Math.max(-30, high, peak - dt * .2);
    const beat = Math.min(1, Math.max(0, .38 + (now - (high + low) / 2) / Math.max(1.9, (high - low) * .7)));
    // A quiet part of the song stays smaller than a loud one.
    const part = Math.min(1, Math.max(0, 1 - (peak - high) / 20));
    return beat * beat * (3 - 2 * beat) * part;
  };
}

const COUNT = 6;
/** How thick a strand is in the large picture, in pixels. */
export const THICK = 5.8;

/** A line that wanders from side to side through points at uneven distances. Close
 *  points make small wiggles, distant ones wide open curves. `gap` is the usual
 *  distance. `sharp` goes from round tips at 0 to jagged ones at 1. It only repeats
 *  after a long while. */
function trail(gap: number, sharp: number, size = 120) {
  const at = [0], to: number[] = [], speed: number[] = [], phase: number[] = [];
  let side = 1, dense = 1;
  for (let i = 0; i < size; i++) {
    // Tight and open stretches take turns.
    if (Math.random() < .22) dense = .45 + 1.5 * Math.random() ** 1.6;
    const long = dense * (.55 + .9 * Math.random());
    at.push(at[i] + gap * long);
    // Now and then it stays on its side, which leaves an even wider curve.
    if (Math.random() > .14) side = -side;
    to.push(side * (.4 + .6 * Math.random()) * Math.min(1.25, .45 + .55 * long));
    speed.push((.55 + .9 * Math.random()) * (Math.random() < .5 ? -1 : 1));
    phase.push(Math.random() * Math.PI * 2);
  }
  const length = at[size];
  let k = 0;
  const point = (i: number, time: number, sway: number) => to[i % size] + sway * Math.sin(time * speed[i % size] + phase[i % size]);
  /** Where the line is at `y`. Its points sway by `sway` as `time` goes on. */
  return (y: number, time: number, sway: number) => {
    const z = y - Math.floor(y / length) * length;
    if (z < at[k]) k = 0;
    while (k < size - 1 && z >= at[k + 1]) k++;
    const from = point(k, time, sway), next = point(k + 1, time, sway);
    const part = (z - at[k]) / (at[k + 1] - at[k]);
    return from + (next - from) * (part * sharp + part * part * (3 - 2 * part) * (1 - sharp));
  };
}

/** Seconds between two entries of a trace, and how many it keeps. */
const TICK = 1 / 120, KEPT = 160;
/** What went into a strand at its top lately. It takes a while to get to the bottom,
 *  so the past can be seen further down. */
function trace() {
  const past = new Float32Array(KEPT);
  return {
    add(value: number) { past.copyWithin(1, 0); past[0] = value; },
    /** The value so many ticks ago. */
    at(ago: number) {
      const i = Math.min(KEPT - 2, Math.max(0, ago)), k = Math.floor(i);
      return past[k] + (past[k + 1] - past[k]) * (i - k);
    }
  };
}

/** Values from 0 to 1, evenly apart but in any order, one for each strand. */
function deal() {
  const list = Array.from({ length: COUNT }, (_, i) => i / (COUNT - 1));
  for (let i = COUNT - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [list[i], list[j]] = [list[j], list[i]];
  }
  return list;
}

/** Spreads light around lines. It works on a small copy, which costs next to nothing. */
function bloom() {
  const [sharp, soft] = [0, 1].map(() => document.createElement("canvas").getContext("2d")!);
  return (c: CanvasRenderingContext2D, width: number, height: number, shrink: number, line: number, strength: number, lines: [Path2D, string][]) => {
    const [w, h] = [Math.ceil(width / shrink), Math.ceil(height / shrink)];
    for (const { canvas } of [sharp, soft]) if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
    sharp.setTransform(1, 0, 0, 1, 0, 0);
    sharp.clearRect(0, 0, w, h);
    sharp.scale(1 / shrink, 1 / shrink);
    // One by one, so the light adds up where strands meet.
    sharp.globalCompositeOperation = "lighter";
    sharp.lineJoin = "round";
    sharp.lineWidth = line * 1.5;
    sharp.globalAlpha = .8;
    for (const [path, tone] of lines) { sharp.strokeStyle = tone; sharp.stroke(path); }
    soft.clearRect(0, 0, w, h);
    soft.globalCompositeOperation = "lighter";
    // A close glow and a wide haze.
    for (const [size, alpha] of [[1.7, .8], [6.5, 1]]) {
      soft.filter = `blur(${(line * size / shrink).toFixed(2)}px)`;
      soft.globalAlpha = alpha;
      soft.drawImage(sharp.canvas, 0, 0);
    }
    soft.filter = "none";
    c.globalAlpha = Math.min(1, strength);
    c.imageSmoothingQuality = "high";
    c.drawImage(soft.canvas, 0, 0, w * shrink, h * shrink);
  };
}

/** How many pieces a strand has. */
export const PIECES = 640;
/** How far down the window a point of a strand is. They go on a little outside, so
 *  the glow doesn't fade at the edges. */
export const down = (i: number, points = PIECES) => i / points * 1.08 - .04;

/** Moves the strands. It knows nothing about how they are drawn. */
export function motion() {
  const listen = ear(), follow = pump(), hiss = pump(TO - 2, BANDS);
  let torn = 0, due = 0, sizzle = 0, clock = 0, slide = Math.random() * 40;
  // Everything below moves on without a break. The sound only decides how far the
  // strands swing out and how fast they scroll and shiver, so nothing ever jumps.
  let [pace, shake] = [0, Math.random() * 40];
  // The sound enters at the top and runs down the strands: each hit is a pulse that
  // throws them into chaos where it passes, and they settle behind it. All strands get
  // the same pulse, but each has its own speed, reach and shape, and follows some notes
  // more than others.
  const [speeds, delays, reaches] = [deal(), deal(), deal()];
  // The one that comes first leads: it swings far wider than the others.
  const lead = delays.indexOf(0);
  const strands = Array.from({ length: COUNT }, (_, i) => ({
    roll: Math.random() * 20, speed: .55 + .75 * speeds[i],
    // Wide loops, the waves on them, and what is never quite even.
    loops: trail(.27, .45), waves: trail(.043, .75), grit: trail(.016, 1),
    // What the sound itself draws. It runs down with the pulse, faster than the strand.
    shock: trail(.085, .8),
    // In seconds. The pulse stays together, but not in a straight line.
    late: .06 * delays[i], travel: .94 + .14 * delays[i], stiff: 74 - 18 * delays[i],
    notes: pump(FROM + Math.round(i * 2.4), FROM + Math.round(i * 2.4) + 3), reach: i === lead ? 1.7 : .6 + .45 * reaches[i],
    swell: 0, push: 0, stir: 0, hits: trace(), chaos: trace(), noise: trace(), across: new Float32Array(721)
  }));

  return ({ width, height, dt, live, levels, raw, wave: sound, strip }: Pick<View, "width" | "height" | "dt" | "live" | "levels" | "raw" | "wave" | "strip">) => {
    torn = near(torn, listen(levels, dt), 14, dt);
    const all = follow(raw, sound, dt) * (.6 + .4 * torn), high = hiss(raw, sound, dt);
    due += dt;
    const ticks = Math.floor(due / TICK);
    due -= ticks * TICK;
    // In heights of the window. It speeds up with the riffs, but never jerks.
    pace = near(pace, torn, 3, dt);
    shake += dt * live * (4 + 26 * torn);
    clock = (clock + dt) % 3600;

    // Top and bottom slide from side to side, and never to the same one at once.
    slide += dt * live * (1.7 + .9 * pace);
    const wide = strip ? height : width;
    const half = strip ? height * .47 : Math.min(width * .4, height * .5);
    const points = strip ? 720 : PIECES, span = strip ? 2.3 : 1;
    // Seconds a pulse needs from one end to the other.
    const way = strip ? .85 : .5;
    let lit = 0;
    strands.forEach((strand, s) => {
      const { loops, waves, grit, shock, reach, stiff, hits, chaos, noise, across } = strand;
      strand.roll += dt * live * (.56 + .94 * pace) * strand.speed;
      const want = all * (.58 + .42 * strand.notes(raw, sound, dt));
      for (let i = 0; i < ticks; i++) {
        // On a spring, so a hit throws it out a little too far before it settles.
        for (let j = 0, step = TICK / 3; j < 3; j++) {
          strand.push += ((want - strand.swell) * stiff - strand.push * .95) * stiff * step;
          strand.swell += strand.push * step;
        }
        strand.stir = near(strand.stir, want, want > strand.stir ? 60 : 11, TICK);
        sizzle = near(sizzle, high, 30 / COUNT, TICK);
        hits.add(Math.max(0, strand.swell));
        chaos.add(strand.stir);
        noise.add(sizzle);
      }
      lit += strand.swell / COUNT;
      for (let i = 0; i <= points; i++) {
        const at = down(i, points), y = at * span - strand.roll;
        // Further down is longer ago.
        const late = Math.max(0, at) * way * strand.travel + strand.late, ago = (late - due) / TICK;
        const hit = hits.at(ago), wider = hit * reach, wild = chaos.at(ago);
        // A loose bundle in the gaps, thrown apart in loops by the hits.
        const off = (loops(y, shake * .35, .15 + .6 * wild) + (s / (COUNT - 1) - .5) * .7) * (.125 + .6 * wider)
          + shock((late - clock) / way, shake * .5, .5) * (.05 * wild + .24 * wild * wider)
          + waves(y, shake, .15 + 1.1 * wild) * (.05 + .05 * wild + .16 * wider) + grit(y, shake * 1.6, .5) * (.014 + .046 * wild + .06 * hit * noise.at(ago))
          + .25 * Math.sin(slide - at * (strip ? 5 : 2.5) - strand.late * 2);
        // The widest swings bend back softly before the edge.
        across[i] = wide / 2 * (1 + Math.tanh(off * half / wide * 2));
      }
    });
    return { strands, points, lit };
  };
}

export const riff: Scene = () => {
  const glow = bloom(), move = motion();

  return view => {
    const { context: c, width, height, scale, tones, strip } = view;
    const { strands, points, lit } = move(view);
    const long = strip ? width : height;
    const lines = strands.map(({ across }, s): [Path2D, string] => {
      const path = new Path2D();
      for (let i = 0; i <= points; i++) {
        const at = down(i, points) * long;
        if (strip) { if (i) path.lineTo(at, across[i]); else path.moveTo(at, across[i]); }
        else if (i) path.lineTo(across[i], at); else path.moveTo(across[i], at);
      }
      return [path, tones[s % tones.length]];
    });
    c.clearRect(0, 0, width, height);
    c.globalCompositeOperation = "lighter";
    c.lineJoin = c.lineCap = "round";
    const line = (strip ? 2.4 : THICK) * scale;
    // It flares up with the hits.
    glow(c, width, height, strip ? 4 : 8, line, .6 + .55 * lit, lines);
    // One path for each color, so strands that touch melt together.
    const paths = tones.map((tone, i) => {
      const all = new Path2D();
      lines.forEach(([path], s) => { if (s % tones.length === i) all.addPath(path); });
      return [all, tone] as const;
    });
    for (const [size, alpha] of [[2.3, .16], [1.6, .3], [1, 1]]) {
      if (alpha === 1) c.globalCompositeOperation = "source-over";
      c.lineWidth = line * size;
      c.globalAlpha = alpha;
      for (const [path, tone] of paths) { c.strokeStyle = tone; c.stroke(path); }
    }
    // The middle is almost white, as if it burned.
    c.strokeStyle = "#fff";
    for (const [size, alpha] of [[.72, .18], [.46, .22], [.24, .3]]) {
      c.lineWidth = line * size;
      c.globalAlpha = alpha;
      for (const [path] of paths) c.stroke(path);
    }
    c.globalAlpha = 1;
  };
};
