// Two visualizers made of small lights: trails that orbit an empty middle, and
// comets thrown out of a spiral.
import { BANDS } from "./spectrum";
import type { Scene } from "./scenes";

/** The colors they have on their own. */
export const embers = ["#ff2438", "#25cfc0", "#f6e6c9", "#ff8a8c"];
export const sparks = ["#ff7a22", "#ff3a34", "#35e86a", "#28e0d0", "#3b7bff", "#7b4dff", "#f03ad8", "#ff3a4c"];

const TURN = Math.PI * 2;
const smooth = (from: number, to: number, x: number) => { const t = Math.min(1, Math.max(0, (x - from) / (to - from))); return t * t * (3 - 2 * t); };

/** How far some bands stand out from their usual level, from 0 to 1. */
export function swell(from: number, to: number, rise = 14, fall = 3.6) {
  let usual = .3, value = 0;
  return (levels: Float32Array, dt: number) => {
    let sum = 0;
    for (let i = from; i < to; i++) sum += levels[i];
    const now = sum / (to - from);
    usual += (now - usual) * (1 - Math.exp(-dt * .7));
    const goal = Math.min(1, Math.max(0, (now - usual) * 2.8 + now * .4));
    return value += (goal - value) * (1 - Math.exp(-dt * (goal > value ? rise : fall)));
  };
}

/** A small round light for each color. Drawing a picture of one is much faster
 *  than drawing thousands of circles. */
function bulbs(hazy = false) {
  let made: { key: string; lights: HTMLCanvasElement[] } | undefined;
  return (tones: string[]) => {
    const key = tones.join();
    if (made?.key !== key) made = { key, lights: tones.map(tone => {
      const light = document.createElement("canvas");
      light.width = light.height = 48;
      const c = light.getContext("2d")!;
      const layer = (size: number, alpha: number, stops: [number, string][]) => {
        const paint = c.createRadialGradient(24, 24, 0, 24, 24, size);
        for (const [at, color] of stops) paint.addColorStop(at, color);
        c.globalAlpha = alpha;
        c.fillStyle = paint;
        c.fillRect(0, 0, 48, 48);
      };
      if (hazy) { layer(24, 1, [[0, tone], [.4, tone + "60"], [.7, tone + "1c"], [1, tone + "00"]]); return light; }
      layer(24, .3, [[0, tone], [1, "transparent"]]);
      layer(9, 1, [[0, tone], [.68, tone], [1, "transparent"]]);
      layer(6, .5, [[0, "#fff"], [1, "transparent"]]);
      return light;
    }) };
    return made.lights;
  };
}
/** A light is this much wider than its bright middle. */
const HALO = 3;

/** Lights leave one every so often, so quick ones leave them further apart. */
const EVERY = 1 / 60;
const TRAIL = 300;
type Spot = [x: number, y: number, z: number];
type Swarm = { count: number; color: number; few: number; pace: number; size: number; hear: ReturnType<typeof swell>; path: (u: number, i: number, push: number) => Spot };

export const orbit: Scene = () => {
  const swarms: Swarm[] = [
    // A wide disc of rings that breathe with the melody.
    { count: 10, color: 1, few: 0, pace: 1.25, size: 1, hear: swell(9, 20, 7, 2.6), path: (u, i, push) => {
      const a = u * (1 + i * .011) + i * TURN / 10, r = .92 + .11 * Math.sin(u * .23 + i * 1.9) + .24 * push;
      return [r * Math.cos(a), -.16 + .07 * Math.sin(a + i * .8) + .04 * Math.sin(a * 2.3 + i) + .07 * push * Math.sin(a * 3 + i), r * Math.sin(a)];
    } },
    // A ribbon that the bass throws high across the whole picture.
    { count: 4, color: 0, few: 1, pace: .95, size: 1.3, hear: swell(0, 6, 12, 3), path: (u, i, push) => {
      const wide = .96 + (i - 1.5) * .06 + push * .12;
      return [wide * (.98 * Math.cos(u) + .3 * Math.cos(u * 2.3 + 1.1 + i * .1)), .2 + .36 * Math.sin(u * .63 + .6) + .14 * Math.sin(u * 1.9 + i * .12) + push * .24, wide * (.56 * Math.sin(u + i * .05) + .24 * Math.sin(u * 1.7))];
    } },
    // Pale strands crossing the middle.
    { count: 3, color: 2, few: 2, pace: 1.2, size: 1.05, hear: swell(20, 31, 9, 3), path: (u, i, push) => {
      const wide = 1 + push * .35 + i * .05;
      return [wide * (.84 * Math.cos(u + i * .13) - .1), .1 + .28 * Math.sin(u * .53 + i * .16) + push * .2, wide * .72 * Math.sin(u * .77 + 1 + i * .1)];
    } },
    // A funnel below everything.
    { count: 3, color: 3, few: 1, pace: 2.5, size: .9, hear: swell(6, 14, 8, 3), path: (u, i, push) => {
      const deep = .5 + .5 * Math.sin(u * .27 + i * .22), r = (.12 + .4 * (1 - deep)) * (1 + push * .7), a = u + i * .3;
      return [r * Math.cos(a), -.26 - .66 * deep, r * Math.sin(a)];
    } }
  ];
  const total = swarms.reduce((sum, { count }) => sum + count, 0);
  const [xs, ys, zs, glow] = Array.from({ length: 4 }, () => new Float32Array(total * TRAIL));
  const walked = swarms.map((_, i) => 3 + i * 2.6);
  const push = new Float32Array(swarms.length);
  // The way bends more gently than the light changes, so no trail has a kink.
  const bend = new Float32Array(swarms.length);
  const light = bulbs();
  let [step, due] = [0, 0];

  function leave() {
    const at = step++ % TRAIL;
    let n = 0;
    swarms.forEach(({ count, pace, path }, s) => {
      bend[s] += (push[s] - bend[s]) * (1 - Math.exp(-EVERY * 4));
      walked[s] += EVERY * pace * (.72 + .75 * bend[s]);
      for (let i = 0; i < count; i++, n++) {
        const slot = n * TRAIL + at;
        [xs[slot], ys[slot], zs[slot]] = path(walked[s], i, bend[s]);
        glow[slot] = .42 + .58 * push[s];
      }
    });
  }
  // Begin with whole trails instead of an empty picture.
  for (let i = 0; i < TRAIL; i++) leave();

  return ({ context: c, width, height, scale, clock, dt, live, levels, tones, strip }) => {
    swarms.forEach(({ hear }, i) => push[i] = hear(levels, dt));
    due = Math.min(.1, due + dt * live);
    while (due >= EVERY) { due -= EVERY; leave(); }

    const lights = light(tones);
    const across = strip ? width * .31 : Math.min(width * .33, height * .47);
    const up = strip ? height * .46 : across;
    const turn = clock * .11, [sin, cos] = [Math.sin(turn), Math.cos(turn)];
    const lean = strip ? .5 : .4 + .09 * Math.sin(clock * .13), [down, level] = [Math.sin(lean), Math.cos(lean)];
    const [cx, cy] = [width / 2, height * (strip ? .54 : .52)];
    const dot = (strip ? 2 : 3.3) * scale * HALO;
    c.clearRect(0, 0, width, height);
    c.globalCompositeOperation = "lighter";
    let n = 0;
    for (const { count, color, few, size } of swarms) {
      const picture = lights[tones.length > 3 ? color : few];
      for (let i = 0; i < count; i++, n++) for (let j = 0; j < TRAIL; j++) {
        const slot = n * TRAIL + j;
        const age = ((step - 1 - j) % TRAIL + due / EVERY) / TRAIL;
        const fade = 1 - age;
        // Old lights drift outward a little and go out.
        const loose = 1 + age * .07;
        const x = xs[slot] * loose, y = ys[slot], z = zs[slot] * loose;
        const near = z * cos - x * sin, side = x * cos + z * sin;
        const lens = 4.2 / (4.2 - near * level - y * down);
        const wide = dot * size * lens * lens * (.45 + .55 * fade) * (.62 + .5 * glow[slot]);
        c.globalAlpha = Math.min(1, smooth(0, .3, fade) * (.4 + .6 * glow[slot]) * Math.min(1.15, lens));
        c.drawImage(picture, cx + side * across * lens - wide / 2, cy - (y * level - near * down) * up * lens - wide / 2, wide, wide);
      }
    }
    c.globalAlpha = 1;
    c.globalCompositeOperation = "source-over";
  };
};

const ARMS = 7;
const MOST = 340;
type Comet = { angle: number; age: number; life: number; far: number; quick: number; twist: number; tone: number; size: number };

export const spiral: Scene = () => {
  const comets: Comet[] = [];
  const kick = swell(0, 6, 20, 5), whole = swell(4, 30, 12, 3);
  const usual = new Float32Array(BANDS).fill(.3);
  // Streaks spread evenly around the middle, each on its own way out.
  const petals = Array.from({ length: 170 }, (_, i) => ({ angle: (i * 61 % 170 + Math.random()) / 170 * TURN, start: Math.random() }));
  const light = bulbs(), mist = bulbs(true);
  let [spin, flow, due] = [0, 0, 0];

  return ({ context: c, width, height, scale, dt, live, levels, wave, tones, strip }) => {
    const bass = kick(levels, dt), loud = whole(levels, dt);
    spin += dt * live * (.22 + .5 * loud);
    flow += dt * live * (.16 + .3 * bass);
    const lights = light(tones), haze = mist(tones);
    const plenty = tones.length > 3;
    const [heart, ring, first] = plenty ? [0, 1, 2] : [2, 1, 0];

    // Comets leave in the arms of the spiral. Bands that stand out send more.
    let sum = 0;
    const share: number[] = [];
    for (let i = 0; i < BANDS; i++) {
      usual[i] += (levels[i] - usual[i]) * (1 - Math.exp(-dt * .8));
      share.push(sum += Math.max(0, levels[i] - usual[i] * .82) ** 1.4);
    }
    due = Math.min(26, due + dt * live * (26 + 250 * bass * bass + 130 * loud));
    while (due >= 1) {
      due--;
      if (comets.length >= MOST) continue;
      const pick = Math.random() * sum;
      const band = sum > .01 ? share.findIndex(value => value >= pick) : Math.floor(Math.random() * BANDS);
      const far = .35 + 1.5 * Math.random() ** 1.4 + (Math.random() < .26 ? 3.6 * Math.random() : 0);
      comets.push({
        angle: spin + (Math.floor(Math.random() * ARMS) + (Math.random() + Math.random() - 1) * .42) / ARMS * TURN,
        age: 0, life: 1.1 + far * .22 + Math.random() * .7, far: far * (1.15 + .6 * bass), quick: 1 + Math.random() * .6, twist: .85 + Math.random() * .3,
        tone: first + Math.floor(Math.min(.999, Math.max(0, band / BANDS + (Math.random() - .5) * .3)) * (tones.length - first)),
        size: .8 + Math.random() * .8
      });
    }

    const [cx, cy] = [width / 2, height / 2];
    const small = strip ? height * .32 : Math.min(width, height) * .155;
    const edge = small * (1 + .2 * bass);
    // The player is long and flat, so they fly further to the sides there.
    const reach = strip ? Math.max(1, width / height * .42) : 1;
    const dot = (strip ? 2 : 3.3) * scale * HALO;
    const put = (tone: number, angle: number, r: number, size: number, alpha: number) => {
      c.globalAlpha = Math.min(1, alpha);
      const wide = dot * size;
      c.drawImage(lights[tone], cx + Math.cos(angle) * (r > edge ? edge + (r - edge) * reach : r) - wide / 2, cy + Math.sin(angle) * r - wide / 2, wide, wide);
    };
    c.clearRect(0, 0, width, height);
    c.globalCompositeOperation = "lighter";

    // A breath of light around the middle.
    for (const [tone, size, alpha] of [[first + (plenty ? 1 : 0), 7, .1], [ring, 3.4, .16]]) {
      c.globalAlpha = alpha * (.6 + .6 * bass);
      const wide = edge * size;
      c.drawImage(haze[tone], cx - wide * reach / 2, cy - wide / 2, wide * reach, wide);
    }

    // Inside: a flower that opens into a turning ring of streaks.
    for (let i = 0; i < (strip ? 70 : petals.length); i++) {
      const at = (petals[i].start + flow) % 1;
      const flower = 1 - smooth(.36, .5, at);
      const alpha = smooth(0, .08, at) * (1 - smooth(.86, 1, at)) * (1 - .85 * smooth(.3, .4, at) * (1 - smooth(.44, .54, at)));
      const angle = petals[i].angle - spin * .8, long = (.018 + .016 * bass) * (1 + flower * .3);
      for (let j = 0; j < 7; j++) {
        const r = at - j * long;
        if (r < .03) break;
        put(flower > .5 ? heart : ring, angle + Math.log(r) * (1.25 - flower * .85), r * edge * .97, .72 * (1 - j * .09), alpha * (.7 + .4 * bass) * (1 - j * .12));
      }
    }
    // The line around it trembles with the sound.
    const beads = strip ? 70 : 150;
    for (let i = 0; i < beads; i++) {
      const at = Math.abs(i / beads * 2 - 1) * 127, k = Math.floor(at);
      const value = wave[k] + (wave[Math.min(127, k + 1)] - wave[k]) * (at - k);
      put(ring, i / beads * TURN + spin * .3, edge * (1.03 + value * .05), .5, .7);
    }
    // Outside: the comets, each with a tail along the way it came.
    for (let i = comets.length - 1; i >= 0; i--) {
      const comet = comets[i];
      comet.age += dt * live;
      if (comet.age >= comet.life) { comets[i] = comets[comets.length - 1]; comets.pop(); continue; }
      const alpha = smooth(0, .07, comet.age) * (1 - smooth(.45, 1, comet.age / comet.life));
      for (let j = 0; j < 12; j++) {
        const age = comet.age - j * .03;
        if (age < 0) break;
        const r = 1.04 + comet.far * (1 - Math.exp(-age * comet.quick));
        put(comet.tone, comet.angle + Math.log(r) * comet.twist, r * small * (1 + .2 * bass / r), comet.size * (j ? .84 - j * .048 : 1.4), alpha * (j ? .88 - j * .07 : 1));
      }
    }
    c.globalAlpha = 1;
    c.globalCompositeOperation = "source-over";
  };
};
