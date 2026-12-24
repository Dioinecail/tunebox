// A cold window: fogged glass with beads of water, drops that run down it and
// ice growing in from the edges. The music glows behind it.
import { TOOLS } from "./glsl";

/** The colors it has on its own: shadow, fog, and the light behind the glass. */
export const rime = ["#5d717c", "#c0ced6", "#b9ebea"];
/** Drops on the glass at once. */
export const DROPS = 18;

export const PANE = `${TOOLS}
uniform float time, aspect, zoom, bass, high, ice, sharp;
uniform float levels[8];
uniform vec3 shade, fog, lamp;
// Where a drop is and how large, then where it started, how wet its way still
// is, and how fast it runs.
uniform vec3 drops[${DROPS}], trails[${DROPS}];
uniform float seeds[${DROPS}];

float line(float x) { float i = floor(x), f = fract(x); f = f * f * (3. - 2. * f); return mix(hash(i), hash(i + 1.), f) - .5; }
// Water never runs straight. The way depends on the height only, so a streak
// stays where the drop has been.
float way(float y, float seed) { return line(y * 6. + seed) * .05 + line(y * 15. + seed * 3.) * .018 + line(y * 41. + seed * 5.) * .004; }

float heard(float x) {
  float at = clamp(x, 0., 1.) * 7.; int i = int(at);
  return mix(levels[i], levels[min(7, i + 1)], smoothstep(0., 1., fract(at)));
}
// What is behind the glass, far out of focus.
vec3 behind(vec2 p) {
  float cloud = fbm(vec2(p.x * 1.5, p.y * .9) + vec2(time * .012, 3.));
  float tall = noise(vec2(p.x * 3.4 + 9., p.y * .5 + time * .02));
  float bright = .5 + (cloud - .47) * 1.3 + (tall - .5) * .28 + p.y * .1;
  bright += bass * .24 * exp(-dot(p, p) * 1.6);
  vec3 c = mix(shade, fog, clamp(bright, 0., 1.15));
  // The spectrum, lows in the middle, as light rising from below.
  float level = heard(abs(p.x) * 2. / (aspect * zoom));
  float glow = smoothstep(.62, -.5, p.y / zoom + .5 - level * 1.05) * level;
  return mix(c, lamp, glow * .5);
}
// Small beads: how much light they add or take, and where they are.
vec2 beads(vec2 p, float scale, float many) {
  p *= scale; vec2 id = floor(p), at = fract(p) - .5, h = hash2(id + scale);
  if (h.x > many) return vec2(0);
  float size = mix(.13, .4, hash(id + 3.7) * h.y);
  vec2 q = (at - (hash2(id + 9.1) - .5) * (1. - size * 2.)) / size; q.y *= q.y > 0. ? .8 : 1.;
  float d = length(q), on = smoothstep(1., 1. - 2.6 * sharp * scale / size, d);
  return vec2(on * (dot(q, vec2(.35, -.75)) * .85 + .1), on);
}
// Feathers of ice: needles around many centers.
float needles(vec2 p) {
  vec2 i = floor(p), f = fract(p); float most = 0.;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 g = vec2(x, y), r = f - g - hash2(i + g); float n = hash(i + g + 5.), d = length(r);
    float a = atan(r.y, r.x) + n * 6.3, arm = abs(fract(a * (2.5 + floor(n * 3.)) / 3.14159) - .5) * 2.;
    float side = abs(fract(d * 9. - arm * d * 5.) - .5) * 2.;
    float ray = smoothstep(.72, 1., arm) + smoothstep(.55, 1., side) * smoothstep(.1, .8, arm) * .7;
    most = max(most, ray * smoothstep(1.05, .1, d));
  }
  return most;
}

void main() {
  vec2 p = vec2((uv.x - .5) * aspect, uv.y - .5) * zoom;
  float px = sharp;

  // Water: how clear the glass is, how its surface leans, and the drops on it.
  float wet = 0., lean = 0., drop = 0.; vec2 round = vec2(0); float run = 0.;
  for (int i = 0; i < ${DROPS}; i++) {
    vec3 d = drops[i], t = trails[i];
    float dx = p.x - d.x;
    if (abs(dx) > .075 + d.z || d.z <= 0.) continue;
    float x = dx - way(p.y, seeds[i]);
    if (p.y > d.y && p.y < t.x) {
      float w = d.z * mix(.55, 1.05, hash(seeds[i])) * (.36 + .36 * noise(vec2(p.y * 17., seeds[i])) + .16 * noise(vec2(p.y * 60., seeds[i]))) * sqrt(clamp((t.x - p.y) / .02, 0., 1.));
      float old = mix(1., .4, smoothstep(.1, .9, p.y - d.y)) * t.y;
      float on = smoothstep(w + px, w - px * 1.5 - w * .15, abs(x)) * old;
      if (on > wet) wet = on;
      lean += (smoothstep(w * 1.5 + px, w, abs(x)) - smoothstep(w, w * .45, abs(x))) * sign(x) * old;
    }
    vec2 q = vec2(p.x - d.x - way(d.y, seeds[i]), p.y - d.y) / d.z;
    q.x *= 1. + .25 * t.z * max(0., q.y);
    q.y *= q.y > 0. ? mix(.92, .52, t.z) : 1.;
    float r = length(q), on = smoothstep(1. + px / d.z, 1. - px / d.z, r);
    if (on > drop) { drop = on; round = q; run = t.z; }
  }

  // Fog, with the shadow of the glass itself.
  vec3 c = behind(p);
  float grainy = noise(p * 150.) * .5 + noise(p * 320.) * .5 - .5;
  c *= 1. + grainy * .035 * (1. - wet);

  // Soft lights drift between the window and whatever is behind it.
  for (int i = 0; i < 8; i++) {
    float n = float(i), size = mix(.016, .062, pow(hash(n + 2.), 2.));
    vec2 room = vec2(aspect * zoom, zoom) + .16;
    vec2 at = fract(vec2(hash(n + 11.), hash(n + 23.)) + vec2(.0035, .006) * (.5 + hash(n + 5.)) * time) * room - room * .5;
    at.x += .02 * sin(time * .2 + n * 2.);
    float r = length(p - at) / (size * (1. + levels[i] * .22));
    c = mix(c, lamp * 1.04, smoothstep(1., .72, r) * (.1 + .62 * levels[i]) * mix(1., .55, smoothstep(.02, .06, size)));
  }

  // Beads sit in patches. Where water ran there are none.
  float patchy = smoothstep(.34, .72, fbm(p * 2.6 + 7.));
  float dry = (1. - smoothstep(0., .25, wet)) * (1. - drop);
  vec2 b = beads(p, 27., .05 + .2 * patchy) + beads(p + 3.3, 48., .07 + .5 * patchy) + beads(p + 8.1, 86., .1 + .62 * patchy);
  c *= 1. + b.x * .42 * dry;
  c = mix(c, c * .93, min(1., b.y) * dry);

  // A clear streak shows the darker world outside, with light along one side.
  c = mix(c, mix(shade, c, .42) * .93, wet * .62);
  c *= 1. - clamp(lean, -1., 1.) * .13;

  // Drops turn everything behind them upside down.
  if (drop > 0.) {
    float r = min(1., length(round));
    vec3 inside = behind(vec2(p.x, -p.y * .6) - round * .16);
    inside *= .78 + .5 * smoothstep(.5, -.9, round.y) - .42 * smoothstep(.62, 1., r) * smoothstep(-.7, .5, round.y);
    inside += vec3(1) * .85 * smoothstep(.34, .1, length((round - vec2(-.32, mix(.42, .3, run))) * vec2(1., 1.3)));
    inside += vec3(.9, 1, 1) * .34 * smoothstep(.55, .85, r) * smoothstep(.98, .85, r) * smoothstep(-.2, -.8, round.y);
    c = mix(c, inside, drop * .94);
  }

  // Specks of light in the cold air, brighter with the cymbals.
  vec2 s = p * 6.5 + vec2(sin(time * .11) * .6, time * .09), id = floor(s); vec2 h = hash2(id + 40.);
  if (h.x < .42) {
    float r = length(fract(s) - .5 - (hash2(id + 60.) - .5) * .7), size = mix(.012, .045, h.y * h.y);
    float shine = .5 + .5 * sin(time * (.8 + h.y * 2.) + h.x * 40.);
    c += lamp * smoothstep(size + px * 6.5, size * .4, r) * (.16 + .3 * shine + high * .8);
  }

  // Ice comes in from the edges and a little further when it gets loud.
  vec2 rim = vec2(aspect, 1) * zoom * .5 - abs(p);
  float edge = min(rim.x, rim.y) * .72 + min(.3, max(rim.x, rim.y)) * .28;
  edge -= (fbm(p * 4.6 + 20.) - .46) * .2 * min(1., zoom * 1.4);
  float frozen = smoothstep(ice, ice * .1, edge);
  if (frozen > 0.) {
    float n = max(needles(p * 7. + 3.), needles(turn(.7) * p * 13.) * .8) + needles(p * 26.) * .35;
    float white = frozen * (.16 + .74 * n);
    c = mix(c, mix(fog, vec3(1), .8), clamp(white, 0., .92));
  }

  c *= mix(1.04, .72, smoothstep(.25, 1.1, length((uv - .5) * vec2(1.25, 1.3))));
  float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  result = vec4(clamp(c + (grain - .5) / 120., 0., 1.), 1);
}`;

type Drop = { x: number; y: number; size: number; full: number; top: number; wet: number; run: number; speed: number; goal: number; wait: number; seed: number; state: "sits" | "runs" | "dries" };

/** The drops on a window that is this wide and high. */
export function water(room: () => { wide: number; high: number }) {
  let since = 0;
  let turn = 0;
  const some = (from: number, to: number) => from + Math.random() * (to - from);
  function land(drop: Partial<Drop>, i: number): Drop {
    const { wide, high } = room();
    // Each keeps to its own part of the glass, so they don't bunch up.
    const x = ((i * 7 % DROPS + some(.1, .9)) / DROPS - .5) * wide, y = some(-.12, .5) * high;
    return Object.assign(drop, { x, y, top: y, size: 0, full: some(.008, .0185), wet: 0, run: 0, speed: 0, goal: 0, wait: 0, seed: some(0, 400), state: "sits" as const });
  }
  const drops = Array.from({ length: DROPS }, (_, i) => land({}, i));

  function step(dt: number, bass: number, loud: number, kick: boolean) {
    const { high } = room();
    since += dt;
    if (kick && since > .28 || since > 3.4 - loud * 1.6) {
      since = 0;
      const ready = drops.filter(({ state, size, full }) => state === "sits" && size > full * .8);
      const next = ready[turn++ * 5 % Math.max(1, ready.length)];
      if (next) Object.assign(next, { state: "runs", top: next.y, wet: 1 });
    }
    drops.forEach((drop, i) => {
      if (drop.state === "sits") drop.size += (drop.full * (1 + loud * .2) - drop.size) * (1 - Math.exp(-dt * 1.5));
      else if (drop.state === "runs") {
        // It sticks, lets go and sticks again.
        if ((drop.wait -= dt) < 0) { drop.wait = some(.2, .9); drop.goal = Math.random() < .35 ? some(.01, .05) : some(.12, .42); }
        drop.speed += (drop.goal * (1 + bass * 1.1) - drop.speed) * (1 - Math.exp(-dt * 5));
        drop.run += (Math.min(1, drop.speed * 5) - drop.run) * (1 - Math.exp(-dt * 6));
        drop.y -= drop.speed * dt * (.5 + drop.full * 40);
        if (drop.y < -high * .5 - .06) drop.state = "dries";
      } else if ((drop.wet -= dt / 6) <= 0) land(drop, i);
    });
  }
  // Start with a window that has been cold for a while.
  for (let i = 0; i < 420; i++) step(1 / 20, .1, .2, i % 26 === 0);

  return {
    step,
    values: () => ({ drops: drops.flatMap(({ x, y, size }) => [x, y, size]), trails: drops.flatMap(({ top, wet, run }) => [top, wet, run]), seeds: drops.map(({ seed }) => seed) })
  };
}
