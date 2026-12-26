// Abstract pictures to put behind a name. They are painted here instead of
// being kept as files, so they stay sharp at any size and can move a little.
// Each one follows a wallpaper by someone else: "after" names the artist, and
// the README links to the pictures and lists the ones still without a name.
import { TOOLS } from "./glsl";

// Every picture is 2 wide and about 1.1 high, with 0,0 at the upper left.
const thousandth = (value: number) => (value / 1000).toFixed(4);
const spot = (x: number, y: number) => `vec2(${thousandth(x)}, ${thousandth(y)})`;
const pairs = (all: number[]) => all.flatMap((x, i) => i % 2 ? [] : [spot(x, all[i + 1])]);
/** A smooth line through points, for below() and, turned over, for after(). */
const line = (...all: number[]) => `vec2[${all.length / 2}](${pairs(all).join(",")})`;
const tone = (hex: string) => `vec3(${[1, 3, 5].map(at => (parseInt(hex.slice(at, at + 2), 16) / 255).toFixed(3)).join(",")})`;
/** Colors along a value, each one at its place. */
const ramp = (value: string, ...stops: [number, string][]) => stops.slice(1).reduce((all, [at, hex], i) => `mix(${all}, ${tone(hex)}, smoothstep(${stops[i][0].toFixed(3)}, ${at.toFixed(3)}, ${value}))`, tone(stops[0][1]));
/** A flat side with three or four corners, shaded from one point to another. */
const facet = (corners: number[], from: [number, number, string], to: [number, number, string], soft = 0) => {
  const [a, b, c, d = c] = pairs(corners);
  return `c = mix(c, mix(${tone(from[2])}, ${tone(to[2])}, along(p, ${spot(from[0], from[1])}, ${spot(to[0], to[1])})), on(face(p, ${a}, ${b}, ${c}, ${d}), ${soft.toFixed(3)}));`;
};

const bends = [6, 7, 8, 9, 10, 11].map(count => `
vec2 bend(float x, vec2 k[${count}]) {
  int i = 0;
  for (int n = 1; n < ${count - 1}; n++) if (x >= k[n].x) i = n;
  vec2 a = k[i], b = k[i + 1];
  float wide = b.x - a.x, m = (b.y - a.y) / wide;
  float before = i > 0 ? (b.y - k[i - 1].y) / (b.x - k[i - 1].x) : m, next = i < ${count - 2} ? (k[i + 2].y - a.y) / (k[i + 2].x - a.x) : m;
  if (x < a.x) return vec2(a.y + (x - a.x) * before, before);
  if (x > b.x) return vec2(b.y + (x - b.x) * next, next);
  float t = (x - a.x) / wide, u = 1. - t;
  return vec2(a.y * (1. + 2. * t) * u * u + before * wide * t * u * u + b.y * t * t * (3. - 2. * t) - next * wide * t * t * u,
    6. * t * u * m + before * u * (1. - 3. * t) + next * t * (3. * t - 2.));
}
float below(vec2 p, vec2 k[${count}]) { vec2 at = bend(p.x, k); return (p.y - at.x) / sqrt(1. + at.y * at.y); }
float after(vec2 p, vec2 k[${count}]) { vec2 at = bend(p.y, k); return (p.x - at.x) / sqrt(1. + at.y * at.y); }`).join("");

const HEAD = `${TOOLS}
uniform float time;
uniform vec2 corner, size;
${bends}
float on(float d) { float w = fwidth(d) * .8 + 1e-5; return smoothstep(-w, w, d); }
float on(float d, float soft) { float w = fwidth(d) * .8 + soft + 1e-5; return smoothstep(-w, w, d); }
float bump(float x, float wide) { x /= wide; return exp(-x * x); }
/* A line that never gets thinner than the dots of the screen. */
float hair(float x, float wide) { return bump(x, max(wide, fwidth(x) * .75)); }
float glow(vec2 p, vec2 at, vec2 wide) { p = (p - at) / wide; return exp(-dot(p, p)); }
float glow(vec2 p, vec2 at, vec2 wide, float angle) { p = turn(angle) * (p - at) / wide; return exp(-dot(p, p)); }
float along(vec2 p, vec2 a, vec2 b) { b -= a; return clamp(dot(p - a, b) / dot(b, b), 0., 1.); }
// How far inside a shape with four corners. Two of them can be the same.
float side(vec2 p, vec2 a, vec2 b) { vec2 d = b - a; float l = length(d); return l < 1e-4 ? 9. : (d.x * (p.y - a.y) - d.y * (p.x - a.x)) / l; }
float face(vec2 p, vec2 a, vec2 b, vec2 c, vec2 d) {
  float way = sign((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x));
  vec4 s = vec4(side(p, a, b), side(p, b, c), side(p, c, d), side(p, d, a));
  s = mix(s * way, vec4(9), step(vec4(8.9), s));
  return min(min(s.x, s.y), min(s.z, s.w));
}
// Everything drifts a little, as if it were hanging in slow water.
vec2 flow(vec2 p, float n) { return p + .014 * vec2(sin(p.y * 2.7 + time * .21 + n), sin(p.x * 2.3 + time * .26 + n * 1.7)) + .006 * sin(p.yx * 5.1 + time * .17 + n); }
float speck(vec2 p) { p = fract(p * vec2(.1031, .1137)); p += dot(p, p.yx + 33.33); return fract((p.x + p.y) * p.y * 7.13); }
`;

const MAIN = `
void main() {
  vec3 c = paint(corner + vec2(uv.x, 1. - uv.y) * size);
  // A little unevenness keeps the soft parts free of stripes.
  result = vec4(clamp(c + (speck(gl_FragCoord.xy) - .5) / 90., 0., 1.), 1);
}`;

type Painting = { name: string; /** Who made the picture it follows, if known. */ after?: string; /** What stays in view in something wide, down the picture. */ middle: number; /** How much of its height at least, 0 to never squeeze it. */ least: number;
  /** Mirrored, so that the best of it is not behind the name. */ turned?: boolean; /** Shown until it is painted. */ plain: string; paint: string };
const paintings = {
  // A sheet of colored glass that swings from cold to warm above a wet floor.
  silk: { name: "Silk", after: "xebelion on ArtStation", middle: 600, least: 860, plain: "#0b1220", paint: `
vec3 paint(vec2 p) {
  float wet = on(p.y - .945);
  if (p.y > .945) p.y = 1.89 - p.y;
  p = flow(p, 0.);
  vec3 c = vec3(.006, .006, .012);
  float top = below(p, ${line(0, 0, 200, 110, 450, 300, 650, 470, 850, 580, 1020, 607, 1200, 575, 1400, 420, 1560, 220, 1720, -20)});
  float low = -below(p, ${line(0, 570, 100, 680, 250, 800, 450, 885, 650, 921, 850, 904, 1100, 815, 1300, 650, 1500, 430, 1700, 240)});
  float u = top / max(top + low, .02), cold = 1. - smoothstep(.05, 1.15, p.x);
  vec3 sheet = ${ramp("u", [0, "#1d2636"], [.12, "#1a1719"], [.2, "#33291f"], [.33, "#2b3b52"], [.46, "#07071a"], [.58, "#0f1450"], [.72, "#2450a4"], [.86, "#4f9fe4"], [.95, "#8df4ff"], [1, "#2f86cc"])};
  sheet *= mix(.3, 1.12, cold) * (.8 + .3 * sin(u * 9. - p.x * 5. + 1.));
  sheet += vec3(.6, 1., 1.) * bump(u - .9, .05) * bump(p.x - .1, .3) * .7;
  sheet += ${tone("#33465a")} * bump(u - .72, .24) * smoothstep(.5, 1., p.x) * .9;
  sheet += ${tone("#2f8fb4")} * bump(top - .006, .016) * bump(p.x - 1., .42) + ${tone("#7a2f1c")} * bump(top - .045, .03) * bump(p.x - .72, .42) + ${tone("#7a5024")} * bump(top - .118, .012) * bump(p.x - 1., .4) * .9;
  sheet += ${tone("#16324c")} * bump(top - .03, .06) * smoothstep(1.1, 1.5, p.x);
  c = mix(c, sheet, on(top) * on(low));
  // The warm half.
  float rim = below(p, ${line(450, 885, 650, 921, 850, 904, 1100, 815, 1300, 650, 1500, 430, 1700, 240, 1850, 140, 2000, 85)});
  float fold = below(p, ${line(900, 900, 1100, 800, 1250, 710, 1450, 615, 1700, 530, 2000, 430)});
  float fan = below(p, ${line(900, 950, 1200, 945, 1400, 925, 1600, 868, 1750, 790, 1870, 705, 2000, 590)});
  vec3 warm = ${tone("#0b090d")} + ${tone("#6a2a10")} * glow(p, vec2(1.98, .2), vec2(.3, .16)) + ${tone("#5c4210")} * glow(p, vec2(1.72, .4), vec2(.26, .13), .4) + ${tone("#7a2c10")} * glow(p, vec2(2.05, .3), vec2(.2, .3)) * .6;
  warm = mix(warm, ${tone("#0c0b16")} + ${tone("#4a6480")} * exp(-max(fold, 0.) * 5.) * (1. - smoothstep(1., 2.1, p.x)) + ${tone("#3a2f44")} * exp(-max(fold, 0.) * 9.) * .8, on(fold, .012));
  warm += ${tone("#6a7a4a")} * glow(p, vec2(1., .86), vec2(.12, .06)) * .6;
  warm += ${tone("#e07c34")} * bump(rim - .024, .022) * bump(p.x - 1.42, .36) * .9 + ${tone("#2f68b0")} * bump(rim - .006, .012) * smoothstep(1.55, 1.8, p.x);
  warm += ${tone("#fff0e4")} * hair(rim - .002, .0035) * bump(p.x - 1.15, .42) * .85;
  c = mix(c, warm, on(rim) * smoothstep(.45, .8, p.x));
  vec3 fire = ${ramp("fan", [0, "#241008"], [.03, "#5c2a14"], [.07, "#b8603c"], [.12, "#f0a070"], [.18, "#ff9a1c"], [.34, "#ff8a00"])};
  c = mix(c, fire * smoothstep(1.02, 1.8, p.x), on(fan, .004) * smoothstep(.95, 1.1, p.x));
  return c * mix(1., .58, wet);
}` },

  // Warm and cold clouds on either side of a dusting of stars.
  nebula: { name: "Nebula", middle: 560, least: 760, plain: "#3a1626", paint: `
float dust(vec2 p, float many, float much) {
  vec2 g = p * many, i = floor(g); float n = hash(i + 3.1);
  vec2 at = .2 + .6 * hash2(i + 9.);
  return smoothstep(.16, .02, length(fract(g) - at)) * step(1. - much, n) * (.35 + .65 * hash(i + 20.)) * (.75 + .25 * sin(time * (.5 + n) + n * 90.));
}
vec3 paint(vec2 p) {
  vec2 q = turn(-.95) * p;
  float t = time * .012;
  float wisp = fbm(vec2(q.x * 1.6 + t, q.y * 5.) + 4.) - .48, cloud = fbm(p * 2.2 + vec2(t, -t)) - .48, fine = fbm(vec2(q.x * 30., q.y * 11.) + cloud * 3.) - .48;
  vec3 c = ${tone("#0a0a10")};
  float warm = .9 - .7 * p.y - .04 * p.y * p.y - p.x + wisp * .2 + cloud * .2;
  float dusk = smoothstep(-.42, .12, warm);
  c = mix(c, ${tone("#4a1c38")}, dusk * .85);
  vec3 fire = ${ramp("p.y + cloud * .35", [0, "#c22c4c"], [.24, "#e23c52"], [.42, "#f4503e"], [.6, "#ff6a24"], [.82, "#ff9a4c"], [1.05, "#d8707a"])};
  fire = mix(fire, ${tone("#ff4e14")}, glow(p, vec2(.37, .48), vec2(.12, .15)) * .8);
  fire = mix(fire, ${tone("#ffb48a")}, smoothstep(.12, -.05, p.x + cloud * .3) * .8);
  c = mix(c, fire * (1. + fine * .2), smoothstep(-.1, .24, warm));
  float cold = below(p, ${line(300, 1400, 700, 1080, 900, 900, 1100, 700, 1350, 540, 1650, 400, 2000, 180)}) + wisp * .16 + cloud * .12;
  c = mix(c, ${tone("#0b3f56")}, smoothstep(-.12, .2, cold));
  c = mix(c, ${tone("#0e6f80")}, smoothstep(.06, .34, cold) * (.8 + wisp));
  float ridge = below(p, ${line(780, 1250, 880, 1080, 1000, 920, 1200, 780, 1400, 700, 1650, 640, 2000, 560)}) + wisp * .1;
  c = mix(c, ${tone("#1fa9c8")}, bump(ridge - .03, .1) * smoothstep(1.95, 1.35, p.x) * .95);
  c = mix(c, ${tone("#52d0d8")}, bump(ridge - .02, .045) * glow(p, vec2(1.25, .8), vec2(.36, .2)) * .7);
  c = mix(c, ${tone("#17a08a")}, glow(p, vec2(1.98, .92), vec2(.34, .22)) * .8);
  c = mix(c, ${tone("#062c3c")}, glow(p, vec2(1.42, 1.12), vec2(.42, .1)) * .85);
  c = mix(c, ${tone("#5b4b96")}, glow(p, vec2(.62, 1.12), vec2(.24, .16)) * .75);
  float lane = below(p, ${line(150, 1050, 500, 880, 900, 660, 1200, 520, 1500, 380, 2000, 200)});
  float near = bump(lane, .16) * smoothstep(.1, .5, p.x), wide = smoothstep(.2, -.35, lane) * smoothstep(.1, -.35, warm);
  c += ${tone("#bcd2ff")} * (dust(p, 95., near * .3 + wide * .035) * .8 + dust(p + 3.7, 150., near * .62 + wide * .08) * .7 + dust(p + 8.1, 46., wide * .02) * .9);
  return c * (1. + fine * .1);
}` },

  // Soft lights in the dark, with two edges where they pass behind something.
  afterglow: { name: "Afterglow", turned: true, middle: 640, least: 860, plain: "#151d23", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 2.);
  float breath = .5 + .5 * sin(time * .33);
  vec3 c = mix(${tone("#131c22")}, ${tone("#1f222b")}, .5 + .5 * sin(p.x * 3.1 + p.y * 4. + 1.));
  c = mix(c, ${tone("#66777a")}, glow(p, vec2(.1, .06), vec2(.42, .15), -.1) * .8);
  c = mix(c, ${tone("#7c8c9f")}, glow(p, vec2(1.98, .43), vec2(.44, .15 + .01 * breath)) * .95);
  c = mix(c, ${tone("#45292d")}, glow(p, vec2(2., .02), vec2(.3, .2)) * .8);
  c = mix(c, ${tone("#80492c")}, glow(p, vec2(-.02, .74), vec2(.13, .09)) * .9);
  c = mix(c, ${tone("#50363f")}, glow(p, vec2(.5, .42), vec2(.16, .13), .7) * .8);
  vec2 rise = bend(p.x, ${line(0, 655, 250, 672, 450, 664, 600, 640, 750, 572, 880, 518, 1000, 501, 1200, 520, 1500, 600)});
  float lip = (p.y - rise.x) / sqrt(1. + rise.y * rise.y);
  // The pink light rises from behind the line.
  float warm = p.x + .3 * (p.y - .75);
  vec3 rose = mix(${tone("#3c646c")}, ${tone("#6c7389")}, smoothstep(.42, .8, warm));
  rose = mix(rose, ${tone("#f97a90")}, smoothstep(.68, 1.1, warm));
  rose = mix(rose, ${tone("#c4683f")}, smoothstep(1.1, 1.46, warm));
  float open = mix(.003, .17, smoothstep(.92, 1.35, p.x));
  float body = glow(p, vec2(1.06, .78), vec2(.38, .19), -.1) * 1.05 + glow(p, vec2(1.36, .84), vec2(.26, .12), -.15) * .4 + glow(p, vec2(.7, .67), vec2(.24, .13), .5) * .5;
  body = 1. - exp(-body * body * 2.2 - body * .5);
  float cut = below(p, ${line(900, 1010, 1100, 985, 1250, 890, 1400, 922, 1550, 948, 1800, 955)});
  c = mix(c, rose, body * smoothstep(-open, open, lip - open * .6) * (1. - on(cut, mix(.09, .002, smoothstep(1.12, 1.36, p.x)))));
  // The blue one ends at it.
  float roof = below(p, ${line(0, 330, 200, 365, 340, 430, 450, 540, 560, 625, 700, 640)});
  float blue = smoothstep(-.08, .06, roof) * (1. - smoothstep(mix(-.05, -.004, smoothstep(.2, .6, p.x)), mix(.045, .004, smoothstep(.2, .6, p.x)), lip)) * (1. - smoothstep(.36, .74, p.x));
  c = mix(c, ${tone("#8ae4ec")}, blue * (.94 + .06 * breath));
  c = mix(c, ${tone("#2f6a72")}, (1. - smoothstep(0., .14, lip)) * step(0., lip) * smoothstep(.05, .4, p.x) * (1. - smoothstep(.5, .75, p.x)) * .5);
  return c;
}` },

  // Rows of square glass tubes that go off into the mist.
  glass: { name: "Glass", after: "Thorium on Unsplash", middle: 440, least: 0, plain: "#5c5c5c", paint: `
vec3 paint(vec2 p) {
  float murk = fbm(p * vec2(3., 5.) + 2.);
  float sky = mix(.36, .62, smoothstep(0., 1.1, p.x + .3 * p.y)) * (.92 + .16 * murk);
  float c = mix(sky, .1, smoothstep(.48, .92, p.y + (murk - .5) * .3 - .05 * p.x));
  for (int r = 0; r < 12; r++) {
    float deep = 1.4 * pow(1.062, float(r)), y = deep - 1.35, wide = deep * .092, high = wide * (.3 + .2 * y), gap = wide * 3.12;
    float n = p.x / gap + .5 * float(r & 1) + time * .0022, i = floor(n);
    vec2 q = vec2((fract(n) - .5) * gap / wide, (p.y - y) / high);
    float away = abs(y - .5), soft = .012 + .3 * smoothstep(.12, .7, away), mist = smoothstep(.45, .02, y);
    float ink = mix(.075, sky * .72, mist * .9), a = abs(q.x);
    float d = a + abs(q.y), drop = (q.y - (1. - a)) * high;
    // The two sides in front, seen through each other.
    float wall = step(0., q.y) * smoothstep(-soft * .1, soft * .1, q.y - 1. + a) * smoothstep(1. + soft * .3, 1. - soft * .3, a);
    float shine = .5 + .5 * sin(q.x * 7. + hash(i + float(r) * 7.) * 30.);
    c = mix(c, mix(c * .84, sky, .1 + .16 * shine), wall * .75 * exp(-drop * 1.5));
    float seam = max(bump(a - 1., .035 + soft * .3), bump(q.x, .022 + soft * .3) * .75) * step(0., q.y + 1. - a) * step(1. - a, q.y + .1);
    c = mix(c, ink, seam * wall * .8 * exp(-drop * 3.));
    // The open end, with its far corner showing through.
    float mouth = smoothstep(1. + soft, 1. - soft, d);
    c = mix(c, mix(c, sky, .28) * (.95 + .1 * shine), mouth * .8);
    c = mix(c, ink, mouth * bump(q.x, .012 + soft * .2) * step(q.y, .3) * .45);
    c = mix(c, ink, smoothstep(.085 + soft, .05 - soft * .3, abs(d - .95)) * mix(1., .75, mist));
    c += .5 * smoothstep(.05 + soft, .0, abs(d - .97)) * step(q.y, 0.) * step(0., q.x) * step(.8, hash(i * 1.7 + float(r))) * (.3 + .7 * noise(p * 90.)) * mist;
  }
  // Whatever they stand in swallows the light.
  c *= 1. - .74 * smoothstep(.5, .95, p.y + (murk - .5) * .3 - .07 * p.x);
  return vec3(c) * vec3(1., 1., 1.01);
}` },

  // Blades of polished steel.
  shards: { name: "Shards", middle: 560, least: 760, plain: "#101416", paint: `
vec3 paint(vec2 p) {
  vec3 c = vec3(0);
  ${facet([420, 130, 1050, 392, 340, 450], [380, 200, "#0a0c0f"], [900, 380, "#1c2024"])}
  ${facet([0, 100, 200, 110, 400, 340, 0, 300], [0, 200, "#0a0a08"], [400, 300, "#0d1016"])}
  ${facet([418, 48, 430, -20, 560, -20, 662, 126], [430, 40, "#0c0f16"], [640, 110, "#1d2026"])}
  ${facet([200, 110, 418, 130, 340, 450, 240, 520], [220, 200, "#080a0f"], [400, 300, "#10141b"])}
  ${facet([0, 462, 340, 455, 552, 512, 250, 536], [0, 470, "#060709"], [520, 510, "#15181c"])}
  ${facet([0, 672, 680, 630, 420, 745, 140, 880], [0, 700, "#0a0b0f"], [600, 640, "#15171a"])}
  ${facet([680, 630, 1500, 470, 1080, 690, 540, 787], [700, 650, "#101214"], [1300, 540, "#0a0b0c"])}
  ${facet([410, 745, 1078, 687, 542, 788], [420, 750, "#1a1a1b"], [900, 700, "#4e4d4b"])}
  ${facet([540, 790, 1000, 730, 770, 877, 420, 893], [500, 850, "#0a0b0b"], [900, 760, "#1d1f20"])}
  ${facet([300, 820, 542, 788, 140, 878], [150, 870, "#0c0d0e"], [540, 790, "#2f2f30"])}
  ${facet([0, 1010, 415, 895, 0, 1082], [0, 1040, "#17181b"], [400, 900, "#2b2b2c"])}
  ${facet([232, 1036, 772, 877, 625, 968, 400, 1050], [240, 1030, "#151514"], [640, 920, "#6a675c"])}
  ${facet([130, 1130, 240, 1040, 420, 1050, 265, 1130], [130, 1120, "#0d0e0f"], [400, 1050, "#2a2b2b"])}
  ${facet([265, 1130, 625, 968, 560, 1010, 380, 1130], [280, 1120, "#1b1c1c"], [600, 980, "#454440"])}
  ${facet([375, 1130, 1652, 328, 1280, 740, 528, 1130], [450, 1100, "#26343a"], [1560, 420, "#8d989b"])}
  ${facet([1652, 328, 1880, 256, 1280, 740], [1330, 700, "#8b989d"], [1700, 330, "#eef2f2"])}
  ${facet([528, 1130, 1275, 742, 1090, 900, 810, 1130], [600, 1100, "#0e1315"], [1230, 770, "#22292a"])}
  ${facet([828, 1130, 2010, 190, 2010, 382, 1190, 1130], [1000, 1050, "#4a5355"], [1720, 480, "#f1f3f1"])}
  ${facet([1500, 660, 1920, 262, 1270, 780], [1300, 760, "#8b9599"], [1820, 360, "#c9cdcd"])}
  ${facet([828, 1130, 1262, 780, 1487, 698, 1110, 1130], [860, 1100, "#1f2829"], [1420, 730, "#565e5f"])}
  ${facet([1245, 845, 1487, 698, 1312, 795], [1250, 840, "#6b7475"], [1480, 700, "#9aa2a3"])}
  ${facet([1110, 1130, 1470, 742, 1182, 1130], [1130, 1110, "#5a6163"], [1460, 750, "#a4abad"])}
  ${facet([1185, 1130, 2010, 380, 2010, 735, 1408, 1130], [1300, 1100, "#202927"], [1980, 480, "#414848"])}
  ${facet([1408, 1130, 2010, 735, 2010, 890, 1702, 1130], [1450, 1110, "#454f51"], [1980, 800, "#727c7e"])}
  ${facet([1702, 1130, 2010, 890, 2010, 1010, 1893, 1130], [1720, 1110, "#1b2220"], [2000, 920, "#343d3c"])}
  ${facet([1893, 1130, 2010, 1010, 2010, 1130], [1900, 1120, "#a5acaf"], [2000, 1040, "#dfe2e3"])}
  ${facet([1724, 158, 2010, -10, 1900, 90], [1740, 150, "#b9b8b4"], [1980, 10, "#5e5c58"])}
  ${facet([1898, 88, 1882, 256, 1851, 254, 1874, 118], [1890, 100, "#75736f"], [1865, 250, "#dcdbd8"])}
  // Light runs along the steel now and then.
  float pass = p.x * .62 + p.y * .78 - mod(time * .14, 3.4) + .5;
  return c * (1. + .5 * bump(pass, .16)) * (.94 + .12 * noise(p * 3.));
}` },

  // Broad bands that loop over each other, lit from within.
  ribbons: { name: "Ribbons", after: "Martin Martz on Unsplash", middle: 640, least: 1000, plain: "#0a2424", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 1.);
  vec3 c = ${tone("#010509")} + ${tone("#0f3234")} * (glow(p, vec2(1.15, .38), vec2(.36, .4)) + glow(p, vec2(1.62, .18), vec2(.3, .5)) * .8);
  float arch = below(p, ${line(-50, 340, 120, 238, 290, 192, 420, 240, 520, 370, 575, 510, 600, 640)});
  c = mix(c, ${tone("#02070b")} + ${tone("#15282b")} * smoothstep(.3, .62, p.y) , on(arch) * on(.61 - p.x) * step(p.y, .66));
  // The one at the back.
  float right = -after(p, ${line(-20, 740, 130, 800, 270, 832, 430, 900, 550, 1002, 620, 1100, 680, 1165)});
  float back = min(right, max(-arch, p.x - .6));
  vec3 one = ${tone("#010809")} + ${tone("#1c4c48")} * bump(right - .06, .3) * smoothstep(-.1, .2, p.y + .1) * (1. - smoothstep(.35, .62, p.y) * .7);
  one = mix(one, ${tone("#5c7472")}, glow(p, vec2(.82, .3), vec2(.13, .16)) * .8);
  one = mix(one, ${tone("#6d6540")}, glow(p, vec2(.88, .52), vec2(.16, .13)) * .85);
  one = mix(one, ${tone("#d6593a")}, glow(p, vec2(1.09, .69), vec2(.2, .14)));
  one += ${tone("#8c8c6c")} * bump(right - .003, .005) * smoothstep(.02, .4, p.y);
  c = mix(c, one, on(back));
  // The one that comes in from the left.
  float roof = below(p, ${line(-50, 565, 200, 538, 400, 560, 600, 625, 760, 725, 950, 787, 1080, 750, 1165, 665, 1215, 570, 1245, 440)});
  float foot = -below(p, ${line(0, 1277, 200, 1110, 350, 1030, 480, 1006, 600, 1035, 760, 1145, 900, 1228, 1040, 1258, 1200, 1215, 1400, 1000)});
  float mid = min(min(roof, foot), 1.42 - p.x);
  c *= 1. - .75 * on(roof + .05, .05) * (1. - on(roof)) * smoothstep(.55, .9, p.x);
  vec3 two = ${tone("#061a1c")} + ${tone("#1b4642")} * (glow(p, vec2(.88, .84), vec2(.3, .13), .35) + glow(p, vec2(.3, .58), vec2(.5, .1)) * .7) + ${tone("#24383c")} * glow(p, vec2(.55, .85), vec2(.4, .25));
  two = mix(two, ${tone("#7a693f")}, glow(p, vec2(.24, .94), vec2(.34, .15), -.35) * .95);
  two = mix(two, ${tone("#5a6664")}, glow(p, vec2(.64, 1.03), vec2(.2, .1), .5) * .6);
  two = mix(two, ${tone("#dc6446")}, glow(p, vec2(.02, 1.09), vec2(.26, .2)));
  two *= 1. - .85 * smoothstep(1.06, 1.36, p.x);
  two += ${tone("#48685a")} * bump(foot - .003, .0055) * smoothstep(.05, .4, p.x) * (1. - smoothstep(.95, 1.2, p.x));
  c = mix(c, two, on(mid));
  // And the one in front.
  float left = after(p, ${line(-20, 922, 150, 985, 310, 1080, 490, 1235, 600, 1345, 720, 1402, 830, 1416, 960, 1388, 1110, 1330, 1340, 1215)});
  float far = -after(p, ${line(-20, 1430, 200, 1452, 340, 1530, 470, 1660, 640, 1782, 850, 1868, 1060, 1897, 1340, 1853)});
  c *= 1. - .6 * exp(-max(-left, 0.) * 14.) * smoothstep(.45, .7, p.y);
  c *= 1. - .5 * exp(-max(-far, 0.) * 9.) * (1. - on(far));
  vec3 three = ${tone("#04191b")} + ${tone("#123c3a")} * (glow(p, vec2(1.52, .5), vec2(.24, .22), .6) + glow(p, vec2(1.6, .8), vec2(.3, .3)) * .45);
  three = mix(three, ${tone("#5a7472")}, glow(p, vec2(1.42, .2), vec2(.13, .26)) * .85);
  three = mix(three, ${tone("#75663c")}, glow(p, vec2(1.2, .2), vec2(.17, .28), .35) * .95);
  three = mix(three, ${tone("#d8805a")}, glow(p, vec2(.98, .08), vec2(.19, .24), .45));
  three += ${tone("#4c5e42")} * bump(left - .003, .0055) * (1. - smoothstep(.75, 1.1, p.y)) * .9;
  c = mix(c, three, on(min(left, far)));
  return c * (1. + (speck(gl_FragCoord.xy + 7.) - .5) * .1);
}` },

  // Dark cubes with cold light behind them.
  prisms: { name: "Prisms", after: "Pawel Czerwinski on Unsplash", middle: 520, least: 800, plain: "#07202a", paint: `
vec3 paint(vec2 p) {
  float sway = .5 + .5 * sin(time * .3);
  vec3 teal = ${tone("#1c7f96")}, pale = ${tone("#7cc0ce")};
  vec3 c = mix(${tone("#010406")}, teal, glow(p, vec2(.78, .28), vec2(.36, .3)) * .9);
  c = mix(c, pale, glow(p, vec2(.78 + .03 * sway, .42), vec2(.24, .24)) * .95);
  // A wall crosses behind them.
  float wall = side(p, ${spot(1030, 0)}, ${spot(842, 540)});
  c = mix(c, vec3(.004, .008, .01), on(-wall));
  c = mix(c, ${tone("#04191f")} + teal * glow(p, vec2(2.05, .55), vec2(.22, .4)) * .7 + teal * glow(p, vec2(2., .0), vec2(.3, .1)) * .5, on(-side(p, ${spot(1605, 0)}, ${spot(1390, 620)})));
  c += ${tone("#9fc4cc")} * hair(wall + .003, .003) * step(p.y, .56) * smoothstep(.6, .0, p.y) * .8;
  c = mix(c, teal * .9, glow(p, vec2(1.75, 1.2), vec2(.4, .16)) * step(1.09, p.y + (p.x - 1.475) * .22));
  // The slab under the right one.
  ${facet([918, 595, 1660, 420, 2200, 810, 1475, 1093], [1300, 960, "#7d8f99"], [1660, 640, "#0c2f38"])}
  c = mix(c, ${tone("#8fd0da")}, on(face(p, ${spot(918, 595)}, ${spot(1660, 420)}, ${spot(2200, 810)}, ${spot(1475, 1093)})) * glow(p, vec2(2.02, .93), vec2(.16, .08)) * .8);
  float cube = face(p, ${spot(443, 257)}, ${spot(980, 640)}, ${spot(780, 1230)}, ${spot(220, 915)});
  vec3 skin = ${tone("#03181f")} + ${tone("#07303c")} * glow(p, vec2(.5, .75), vec2(.3, .25));
  float lit = side(p, ${spot(443, 257)}, ${spot(980, 640)});
  skin = mix(skin, ${tone("#1a7d95")}, bump(lit - .03, .06) * glow(p, vec2(.6, .4), vec2(.32, .3)) * 1.1);
  skin = mix(skin, vec3(.003, .005, .006), glow(p, vec2(.93, .68), vec2(.24, .13)) * .96);
  skin = mix(skin, pale * .85, glow(p, vec2(.86, 1.06), vec2(.09, .26), -.33) * .9);
  c = mix(c, skin, on(cube));
  ${facet([-120, 382, 443, 257, 220, 915, -120, 992], [0, 700, "#010202"], [430, 280, "#0a2730"])}
  ${facet([-120, 992, 220, 915, 620, 1200, -120, 1300], [0, 1000, "#06242b"], [150, 1130, "#0b3a44"])}
  c += ${tone("#e8f6f8")} * hair(side(p, ${spot(-120, 382)}, ${spot(443, 257)}) - .001, .0018) * step(p.x, .443);
  // The right one.
  float room = face(p, ${spot(1420, 183)}, ${spot(1735, 410)}, ${spot(1603, 800)}, ${spot(1287, 575)});
  skin = ${tone("#041c24")} + ${tone("#08303e")} * glow(p, vec2(1.42, .5), vec2(.16, .16));
  skin = mix(skin, ${tone("#3f9db0")}, glow(p, vec2(1.53, .31), vec2(.17, .055), -.62) * 1.05);
  skin = mix(skin, vec3(.004, .007, .008), glow(p, vec2(1.65, .43), vec2(.12, .1)) * .95);
  skin = mix(skin, ${tone("#86cbd8")}, glow(p, vec2(1.67, .64), vec2(.05, .19 + .02 * sway), -.33));
  c = mix(c, skin, on(room));
  ${facet([1120, 250, 1420, 183, 1287, 575, 987, 640], [1150, 450, "#010202"], [1410, 200, "#0a2a33"])}
  ${facet([987, 640, 1287, 575, 1603, 800, 1303, 867], [1270, 800, "#7d8b92"], [1340, 640, "#0a262d"])}
  c = mix(c, ${tone("#6fb9c6")}, on(face(p, ${spot(987, 640)}, ${spot(1287, 575)}, ${spot(1603, 800)}, ${spot(1303, 867)})) * glow(p, vec2(1.58, .79), vec2(.1, .05)) * .9);
  float rim = max(hair(side(p, ${spot(1120, 250)}, ${spot(1420, 183)}) - .001, .0017) * step(1.12, p.x) * step(p.x, 1.42), hair(side(p, ${spot(987, 640)}, ${spot(1120, 250)}) - .001, .0012) * step(.25, p.y) * step(p.y, .64) * .6);
  c += ${tone("#e8f6f8")} * rim;
  return c;
}` },

  // Low light over sand.
  dunes: { name: "Dunes", after: "Martin Martz on Unsplash", turned: true, middle: 560, least: 860, plain: "#1c1916", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 3.);
  vec3 c = ${tone("#0a0a07")};
  float crest = after(p, ${line(-60, 1648, 40, 1652, 130, 1620, 210, 1540, 280, 1410, 380, 1100, 500, 830, 640, 650, 850, 545, 1130, 514)});
  float slope = below(p, ${line(560, 735, 730, 714, 900, 738, 1100, 820, 1280, 945, 1420, 1008, 1530, 1016, 1620, 930, 1740, 745, 1880, 650, 2000, 629)});
  // The valley between them.
  c = mix(c, ${ramp("p.x", [.56, "#cfc5ba"], [.68, "#ada196"], [.84, "#786859"], [1, "#4c4035"], [1.18, "#3a322c"], [1.42, "#1f1c17"], [1.8, "#0b0b08"])}, on(crest));
  vec3 near = ${tone("#0f0d0a")} + ${tone("#2e2622")} * exp(-max(slope, 0.) * 5.) * smoothstep(.52, .74, p.x) + ${tone("#2a221e")} * smoothstep(.7, 1.6, p.x);
  near = mix(near, ${tone("#6e5d4c")}, glow(p, vec2(1.74, .8), vec2(.24, .16), .7) * .95);
  near = mix(near, ${tone("#4d443b")}, smoothstep(1.55, 2., p.x) * .7);
  near *= .3 + .7 * smoothstep(0., .1, crest);
  c = mix(c, near, on(slope) * on(crest));
  vec3 far = ${tone("#0c0c08")} + ${tone("#3a302a")} * exp(-max(-crest, 0.) * 2.6) + ${tone("#2e2621")} * exp(-max(-crest, 0.) * 7.) * smoothstep(.3, .7, p.y);
  far = mix(far, ${tone("#52473b")}, glow(p, vec2(1.55, .16), vec2(.36, .22), .6) * .8);
  c = mix(c, far, on(-crest));
  return c * (1. + (speck(gl_FragCoord.xy + 7.) - .5) * .16);
}` },

  // Black satin.
  onyx: { name: "Onyx", middle: 520, least: 760, plain: "#0c0c0c", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 4.);
  vec3 c = vec3(.012), warm = vec3(1., .97, .93);
  float d, pass = .5 + .5 * sin(p.x * 1.7 - time * .28);
  // Each fold lies over the one before it: what it shows, and its bright edge.
  #define FOLD(k, near, wide, base, light, edge) d = below(p, k); c *= 1. - .6 * exp(-max(-d, 0.) * 34.); c = mix(c, warm * (base + light * exp(-max(d, 0.) / wide)) , on(d)); c += warm * edge * bump(d - .0025, .003) * near;
  FOLD(${line(0, 30, 150, 72, 320, 81, 500, 68, 750, 28, 1100, -5, 2000, -60)}, smoothstep(1.1, .3, p.x), .5, .012, .11 * bump(p.x - .1, .6), .22)
  c += warm * .24 * glow(p, vec2(.1, .1), vec2(.36, .045), -.28) * step(below(p, ${line(0, 103, 200, 170, 400, 208, 600, 212, 800, 185, 950, 150, 1300, 0)}), 0.);
  FOLD(${line(0, 103, 200, 170, 400, 208, 600, 212, 800, 185, 950, 150, 1300, 0)}, smoothstep(.95, .3, p.x), .05, .006, .015, .42)
  FOLD(${line(0, 148, 200, 203, 400, 238, 600, 243, 800, 205, 950, 150, 1300, -5)}, smoothstep(.95, .4, p.x), .2, .02, .05 * bump(p.x - .3, .6), .4)
  c += warm * .13 * glow(p, vec2(.62, .27), vec2(.4, .035), .28);
  FOLD(${line(0, 455, 300, 385, 600, 306, 850, 210, 1100, 95, 1330, 0, 2000, -300)}, smoothstep(1.35, .5, p.x), .03, .01, .01, .3)
  FOLD(${line(0, 650, 200, 550, 500, 432, 800, 315, 1100, 190, 1400, 50, 2000, -260)}, smoothstep(1.5, .3, p.x) * .5, .25, .004, .03, .22)
  float swell = below(p, ${line(0, 960, 250, 850, 500, 730, 750, 595, 1000, 435, 1250, 285, 1600, 145, 2000, -10)});
  c += warm * (.15 * exp(-max(-swell, 0.) * 13.) * bump(p.x - .42, .5)) * step(swell, 0.);
  FOLD(${line(0, 960, 250, 850, 500, 730, 750, 595, 1000, 435, 1250, 285, 1600, 145, 2000, -10)}, 1., .1, .085 + .05 * pass, .13 * bump(p.x - 1.25, .4), .36)
  FOLD(${line(0, 1062, 250, 965, 500, 830, 750, 640, 1000, 440, 1220, 345, 1600, 295, 2000, 230)}, .0, .1, .002, .0, .0)
  float hollow = below(p, ${line(300, 1130, 600, 900, 850, 680, 1080, 500, 1300, 425, 1550, 411, 1800, 425, 2000, 442)});
  c += warm * .12 * exp(-max(-hollow, 0.) * 14.) * step(hollow, 0.) * smoothstep(.75, 1.6, p.x);
  FOLD(${line(300, 1130, 600, 900, 850, 680, 1080, 500, 1300, 425, 1550, 411, 1800, 425, 2000, 442)}, .0, .1, .002, .0, .0)
  float trough = below(p, ${line(250, 1130, 600, 905, 900, 690, 1150, 545, 1350, 485, 1550, 478, 1800, 505, 2000, 540)});
  c += warm * .13 * exp(-max(-trough, 0.) * 20.) * step(trough, 0.) * smoothstep(.5, 1.2, p.x);
  FOLD(${line(250, 1130, 600, 905, 900, 690, 1150, 545, 1350, 485, 1550, 478, 1800, 505, 2000, 540)}, .3, .05, .003, .0, .3)
  float dip = below(p, ${line(200, 1250, 700, 930, 1000, 735, 1250, 600, 1450, 562, 1600, 566, 1800, 610, 2000, 660)});
  c += warm * .1 * exp(-max(-dip, 0.) * 22.) * step(dip, 0.) * smoothstep(.8, 1.4, p.x);
  FOLD(${line(400, 1160, 700, 1000, 1000, 805, 1200, 690, 1380, 625, 1560, 606, 1800, 640, 2000, 690)}, bump(p.x - 1.05, .5), .03, .004, .03, .42)
  c += warm * .13 * glow(p, vec2(1.42, .6), vec2(.3, .035), .2) * step(below(p, ${line(400, 1160, 700, 1000, 1000, 805, 1200, 690, 1380, 625, 1560, 606, 1800, 640, 2000, 690)}), 0.);
  float last = below(p, ${line(800, 1220, 1000, 1125, 1250, 1005, 1500, 900, 1750, 830, 2000, 804)});
  c += warm * .2 * exp(-max(-last, 0.) * 11.) * step(last, 0.) * bump(p.x - 1.12, .42);
  FOLD(${line(800, 1220, 1000, 1125, 1250, 1005, 1500, 900, 1750, 830, 2000, 804)}, .35, .3, .005, .012, .3)
  return c * 1.45;
}` },

  // Sheets of colored paper, blue on one side and red on the other.
  spectrum: { name: "Spectrum", middle: 520, least: 900, plain: "#2a1440", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 5.);
  float t = p.x + (.5 - p.y) * .32 + .03 * sin(time * .2);
  vec3 hue = ${ramp("t", [.55, "#1f64b8"], [.78, "#2a55a8"], [.95, "#4a3486"], [1.12, "#8a1a66"], [1.3, "#c01038"], [1.6, "#da1c26"], [1.85, "#e2352a"])};
  vec3 low = ${ramp("p.x", [.62, "#1f64b8"], [.95, "#2c4c9c"], [1.15, "#432f84"], [1.35, "#6e1c72"], [1.62, "#9a1272"], [1.9, "#c01274"])};
  vec3 c = mix(${tone("#0e0e0e")}, vec3(0), glow(p, vec2(1.75, .82), vec2(.5, .1)));
  float d = -below(p, ${line(500, 1230, 700, 1125, 900, 1000, 1100, 862, 1300, 770, 1520, 729, 1700, 755, 1870, 773, 2000, 773)});
  c *= .35 + .65 * smoothstep(0., .16, -d);
  c = mix(c, low, on(d));
  // From here on every sheet lies over the last, and its shadow falls downwards.
  float a = -below(p, ${line(200, 1260, 480, 1125, 800, 930, 1050, 740, 1230, 627, 1400, 553, 1600, 532, 1850, 547, 2000, 530)});
  float b = -below(p, ${line(100, 1200, 450, 1070, 800, 865, 1050, 705, 1250, 560, 1450, 478, 1700, 432, 2000, 386)});
  vec3 back = mix(hue, ${tone("#a80c40")}, smoothstep(1.2, 1.7, p.x));
  c = mix(c, back * (.16 + .6 * smoothstep(0., .12, -b)), on(a));
  float e = -below(p, ${line(0, 1034, 300, 975, 600, 860, 850, 710, 1100, 540, 1350, 385, 1600, 265, 1800, 145, 1980, -20)});
  c = mix(c, back * (.14 + .82 * smoothstep(-.01, .14, -e)), on(b));
  c += hue * .35 * bump(b - .014, .004) * smoothstep(.9, 1.6, p.x);
  float g = -below(p, ${line(0, 917, 300, 894, 600, 806, 850, 685, 1100, 500, 1350, 300, 1520, 180, 1600, 85, 1645, -20)});
  c = mix(c, hue * (.2 + .76 * smoothstep(0., .1, -g)), on(e));
  c = mix(c, hue * 1.04, on(g));
  c += hue * .4 * bump(g - .002, .003);
  float h = -below(p, ${line(0, 570, 200, 663, 390, 690, 650, 645, 900, 538, 1100, 392, 1300, 195, 1490, -15)});
  c = mix(c, ${tone("#0a0a0a")}, on(h));
  float i = -below(p, ${line(0, 432, 200, 578, 420, 621, 700, 550, 950, 375, 1120, 190, 1240, -15)});
  c = mix(c, ${tone("#0b0b0b")}, on(i));
  c += .07 * bump(i + .006, .008) * smoothstep(.5, 1., p.x);
  float j = -below(p, ${line(0, 420, 150, 528, 330, 553, 550, 515, 780, 390, 950, 195, 1050, -15)});
  c = mix(c * smoothstep(0., .12, -j), ${tone("#101010")}, on(j));
  return c;
}` },

  // A city out of focus, with its lights drawn out.
  lights: { name: "City lights", middle: 520, least: 960, plain: "#0a0610", paint: `
vec3 paint(vec2 p) {
  vec3 c = ${tone("#04050e")};
  float t = time * .25;
  // The street.
  c += ${tone("#a81c08")} * bump(p.y - .765, .06) * (.35 + .65 * fbm(vec2(p.x * 3. + t * .05, 2.))) * .8;
  for (int n = 0; n < 44; n++) {
    float i = float(n), x = fract(i * .618 + t * .004 * (hash(i + 5.) - .5)) * 2.1 - .05, up = step(.62, hash(i + 11.));
    float r = mix(.022, .044, hash(i + 2.)), y = .79 + (hash(i + 3.) - .5) * .06 - up * .13;
    vec2 q = (p - vec2(x, y)) / vec2(r * (1. + .8 * hash(i + 6.)), r);
    float disc = smoothstep(1.25, .55, length(q)) * (.3 + .7 * hash(i + 4.)) * (.8 + .2 * sin(t * (1. + hash(i + 8.) * 2.) + i));
    c += mix(${tone("#ff4412")}, up > 0. ? ${tone("#8a1010")} : ${tone("#ff7a24")}, hash(i + 7.)) * disc * mix(.56, .42, up);
  }
  for (int n = 0; n < 22; n++) {
    float i = float(n) + 90., x = fract(i * .618 + .2) * 1.95, wide = mix(.05, .2, hash(i + 2.)), y = .73 + (hash(i + 3.) - .5) * .075, tilt = (hash(i + 4.) - .55) * .22;
    vec2 q = p - vec2(x, y); q.y -= q.x * tilt;
    float l = smoothstep(wide, wide * .55, abs(q.x)) * bump(q.y, mix(.003, .013, pow(hash(i + 5.), 2.)));
    c += mix(${tone("#ff1808")}, ${tone("#ff6a20")}, hash(i + 6.)) * l * (.7 + .3 * sin(t + i));
  }
  // Two head lights.
  vec2 q = p - vec2(1.04, .711); q.y -= q.x * .085;
  c += ${tone("#fff2c0")} * (bump(length(q * vec2(.6, 1.)), .014) * 1.1 + smoothstep(.31, .0, q.x) * step(0., q.x) * bump(q.y, .008 * (1.1 - q.x * 3.)));
  q = p - vec2(1., .768); c += ${tone("#ffe48a")} * smoothstep(1.2, .5, length(q / vec2(.055, .016)));
  // A tower of windows, shaken sideways.
  float tall = smoothstep(.05, .2, p.y) * smoothstep(.68, .42, p.y), wide = smoothstep(1.06, 1.24, p.x + .05 * noise(vec2(p.y * 9., 1.))) * smoothstep(1.54, 1.52, p.x);
  float rows = noise(vec2(p.x * 2.4 + p.y * 2., p.y * 46. - p.x * 5.)) * .6 + noise(vec2(p.x * 5., p.y * 110. - p.x * 9.)) * .4;
  c += mix(${tone("#7a2408")}, ${tone("#ff6a18")}, smoothstep(.62, .22, p.y)) * tall * wide * (.42 + .8 * smoothstep(.3, .85, rows)) * (.75 + .5 * fbm(p * vec2(6., 9.)));
  for (int n = 0; n < 5; n++) {
    float i = float(n) + 70., y = .29 + float(n) * .034 + hash(i) * .03, x = mix(1.2, 1.42, hash(i + 1.)), k = (p.x - x) / (1.53 - x);
    float bow = y + .006 * sin(k * 4. + i * 2. + t * .4) + (hash(i + 3.) - .6) * .05 * k;
    c += mix(${tone("#ffb020")}, ${tone("#ffe860")}, hash(i + 4.)) * bump(p.y - bow, .0032 + .0045 * (1. - clamp(k, 0., 1.))) * smoothstep(-.03, .02, k) * smoothstep(1.02, .96, k) * .95;
  }
  // One light was moved about while the picture was taken.
  float near = 9.; vec2 was = vec2(0);
  for (int n = 0; n <= 52; n++) {
    float k = float(n) * .26, slow = t * .05;
    vec2 at = vec2(1.38, .205) + vec2(.062 * sin(k * 1.03 + slow) + .036 * sin(k * 1.71 + 1.), .026 * sin(k * .39 + .6 + slow) + .011 * cos(k * 2.2));
    at.y += (at.x - 1.38) * .24;
    if (n > 0) { vec2 d = at - was; near = min(near, length(p - was - d * clamp(dot(p - was, d) / dot(d, d), 0., 1.))); }
    was = at;
  }
  c += ${tone("#ffd848")} * (bump(near, .0036) + .22 * bump(near, .012)) * .95;
  float bar = bump(p.x - 1.531, .0105);
  c += ${tone("#ff8a30")} * bar * smoothstep(.06, .1, p.y) * smoothstep(.62, .4, p.y) * 1.15;
  c += ${tone("#ffe050")} * bar * (bump(p.y - .31, .02) + bump(p.y - .365, .01) + bump(p.y - .42, .008)) * .8;
  c += ${tone("#9ab070")} * bar * smoothstep(.45, .6, p.y) * smoothstep(1.3, .7, p.y) * smoothstep(.3, .7, sin(p.y * 210.)) * .75;
  c += ${tone("#c8c850")} * bump(p.x - 1.181, .018) * (.12 + .9 * bump(p.y - .6, .13) + .7 * bump(p.y - .33, .16)) * smoothstep(.12, .3, p.y);
  c += ${tone("#fff06a")} * bump(length(p - vec2(1.181, .362)), .026) * 1.1;
  c += ${tone("#3c5a3c")} * bump(p.x - 1.043, .012) * smoothstep(.76, .82, p.y) * .55 * (.7 + .3 * sin(p.y * 190.));
  c += ${tone("#4a6a5a")} * (glow(p, vec2(1.54, .67), vec2(.09, .05)) + glow(p, vec2(1.41, .68), vec2(.03, .035))) * .55;
  return c;
}` },

  // Folds of black paper around a copper lining.
  copper: { name: "Copper", after: "Philip Oroni on Unsplash", turned: true, middle: 510, least: 980, plain: "#141110", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 6.);
  vec3 c = ${tone("#131313")};
  float d;
  // A loose leaf at the top.
  d = min(below(p, ${line(1100, -20, 1200, 20, 1350, 48, 1500, 92, 1600, 108, 1680, 85, 1730, -30)}) * -1., p.x - 1.1);
  c = mix(c, vec3(.035 + .13 * exp(-max(d, 0.) * 22.)), on(d));
  // Leaves that open to the right, one inside the other.
  vec2 inner = bend(p.y, ${line(-20, 1160, 150, 1152, 300, 1138, 450, 1140, 600, 1105, 750, 1040, 900, 920, 1000, 800, 1130, 560)});
  vec2 outer = bend(p.y, ${line(-20, 1190, 80, 1330, 200, 1478, 330, 1520, 470, 1527, 620, 1495, 780, 1425, 950, 1290, 1130, 1030)});
  for (int n = 4; n >= 0; n--) {
    float k = float(n) / 4.; k = pow(k, .88) + .02 * sin(p.y * 5. + float(n) * 2. + time * .2) * step(.1, k);
    float g = mix(inner.x, outer.x, k), m = mix(inner.y, outer.y, k), step_ = (outer.x - inner.x) * .25;
    d = (g - p.x) / sqrt(1. + m * m);
    float s = clamp((g - p.x) / max(step_, .03), 0., 1.);
    c *= 1. - .55 * exp(-max(-d, 0.) * 30.);
    float sheen = mix(.25, .025, smoothstep(.12, .95, s)) * (.5 + .65 * bump(p.y - .5, .4));
    c = mix(c, vec3(sheen) * vec3(1., 1., 1.01) + .06 * bump(d - .004, .006), on(d));
  }
  // The folds underneath.
  d = inner.x - p.x;
  c = mix(c, vec3(.02 + .12 * glow(p, vec2(.66, 1.02), vec2(.34, .15), .35) + .05 * glow(p, vec2(.1, .95), vec2(.24, .1))), on(d - .02, .012) * smoothstep(.62, .84, p.y));
  float skirt = below(p, ${line(-20, 985, 150, 992, 320, 960, 430, 1010, 560, 1072, 700, 1088, 850, 1040, 1000, 940)});
  c = mix(c, vec3(.018 + .05 * exp(-max(skirt, 0.) * 14.)), on(skirt, .002) * on(d - .02, .012));
  // The dark inside.
  c = mix(c, mix(vec3(.014), ${tone("#2c1206")}, glow(p, vec2(1.02, .62), vec2(.1, .16))), on(inner.x - .055 - p.x, .04) * smoothstep(.86, .72, p.y));
  c = mix(c, ${tone("#2a2422")} * smoothstep(.55, 1.12, p.x) + .01, on(min(inner.x - .012 - p.x, .26 - p.y + (p.x - 1.) * .25), .004) * step(.55, p.x));
  // Copper, above and below.
  float over = below(p, ${line(560, -30, 640, 12, 750, 72, 860, 128, 940, 165, 1010, 216)}), under = -below(p, ${line(400, -20, 480, 40, 580, 92, 700, 132, 830, 158, 930, 182, 1010, 217)});
  c = mix(c, ${ramp("over", [0, "#6e3210"], [.03, "#a05a2a"], [.07, "#dd9a68"], [.12, "#eab488"])} * (.9 + .1 * smoothstep(.4, .9, p.x)), on(min(over, under)));
  d = -below(p, ${line(-60, 660, 0, 722, 100, 820, 230, 873, 450, 897, 620, 885, 780, 830, 910, 740, 1000, 620, 1045, 440)});
  float lip = below(p, ${line(150, 895, 250, 868, 420, 828, 600, 768, 760, 695, 880, 620, 960, 540, 1000, 470)});
  vec3 lining = mix(${tone("#b8703f")}, ${tone("#5a260a")}, smoothstep(.1, .85, p.x + (p.y - .75) * .6)) * (.85 + .3 * smoothstep(.62, .84, p.y));
  vec3 strip = mix(${tone("#cf8a5a")}, ${tone("#a45e30")}, smoothstep(0., .12, lip)) * (.86 + .22 * bump(p.x - .84, .2));
  strip = mix(strip, ${tone("#4a1e08")}, smoothstep(.93, 1.04, p.x + (p.y - .6) * .35));
  c = mix(c, mix(lining, strip, on(lip)) + ${tone("#ffd2a8")} * .22 * bump(lip, .004) * bump(p.x - .45, .5), on(min(d, p.y - .4)));
  // Black folds in front of it.
  float brim = -below(p, ${line(-20, 632, 120, 678, 260, 712, 400, 722, 560, 710, 720, 672, 850, 625, 960, 560, 1050, 470, 1120, 350)});
  c *= 1. - .5 * exp(-max(-brim, 0.) * 26.) * step(.45, p.y) * smoothstep(.98, .78, p.x);
  c = mix(c, vec3(.03 + .07 * smoothstep(.09, .0, brim) * bump(p.x - .35, .5)), on(min(brim, p.y - .5)));
  float ring = -below(p, ${line(-20, 606, 250, 615, 480, 621, 650, 634, 800, 620, 930, 575, 1030, 505, 1095, 420, 1136, 290)});
  float crown = below(p, ${line(500, 190, 650, 203, 800, 215, 950, 213, 1050, 222, 1110, 250, 1140, 310)});
  d = min(ring, max(crown, min(.62 - p.x, p.y - .2)));
  vec3 fold = vec3(.035 + .16 * exp(-max(min(ring, 1.14 - p.x), 0.) * 7.5) * smoothstep(.45, 1.02, p.x) + .035 * bump(ring - .004, .006));
  fold = mix(fold, vec3(.006), glow(p, vec2(.8, .37), vec2(.17, .13), .35) * 1.);
  fold += .06 * bump(crown - .003, .005) * smoothstep(.6, .8, p.x);
  c = mix(c, fold, on(d) * step(p.x, 1.14));
  // The rolled leaf at the left: what it stands on, the hollow behind it, and the roll.
  float sill = below(p, ${line(-20, 332, 120, 358, 280, 374, 420, 378, 540, 366, 630, 340, 690, 296, 740, 230)});
  float cuff = min(sill, -below(p, ${line(-20, 480, 150, 540, 320, 572, 480, 575, 620, 548, 720, 470, 790, 330, 830, 200)}));
  c = mix(c, vec3(.03 + .13 * exp(-max(sill, 0.) * 8.)) * (.6 + .5 * smoothstep(.0, .5, p.x)), on(cuff, .003) * smoothstep(.8, .6, p.x));
  float crease = -below(p, ${line(-20, -110, 100, -15, 250, 100, 400, 205, 520, 290, 610, 350, 700, 400)});
  float cap = below(p, ${line(300, -45, 420, 20, 520, 78, 600, 135, 660, 200, 690, 250, 706, 330)});
  c = mix(c, vec3(.004 + .025 * smoothstep(.0, .3, p.y) * smoothstep(.5, .0, p.x)), on(min(min(-crease, -sill), cap)));
  c = mix(c, vec3(.05 + .12 * smoothstep(.17, .0, cap)) * (.75 + .4 * smoothstep(.1, .6, p.x)) + .05 * bump(cap - .003, .005) * smoothstep(.35, .6, p.x), on(min(min(crease, cap), -sill)));
  return c;
}` },

  // One sheet, folded twice.
  fold: { name: "Fold", middle: 460, least: 700, plain: "#1c1c1c", paint: `
vec3 paint(vec2 p) {
  p.x += .02 * sin(time * .2);
  vec3 c = vec3(.121);
  float edge = side(p, ${spot(1310, 0)}, ${spot(2000, 512)}), turn_ = atan(p.y, p.x - 1.31);
  // The shadow opens like a fan from the corner.
  c *= mix(.0, 1., smoothstep(.62, 1.75 + .06 * sin(time * .25), turn_) * .9 + .1 * smoothstep(0., .5, edge)) ;
  c = mix(c, vec3(.121), smoothstep(.45, 1.1, p.y - (p.x - 1.) * .25) * .5);
  float lid = -side(p, ${spot(1310, 0)}, ${spot(2000, 405)});
  c = mix(c, vec3(.022 + .035 * smoothstep(1.3, 2.05, p.x)), on(-edge));
  c = mix(c, vec3(.112), on(lid));
  c += .035 * bump(lid - .0015, .002) * on(lid);
  float strip = min(side(p, ${spot(0, 578)}, ${spot(805, 1125)}), -side(p, ${spot(0, 866)}, ${spot(805, 1125)}));
  c = mix(c, vec3(.096 - .02 * smoothstep(.8, 1.2, p.y)), on(side(p, ${spot(0, 866)}, ${spot(805, 1125)})));
  c = mix(c, vec3(.158 - .035 * smoothstep(.1, .8, p.x)), on(strip));
  c += .03 * bump(side(p, ${spot(0, 578)}, ${spot(805, 1125)}) - .0015, .002) * step(p.x, .8);
  return c * 1.12;
}` },

  // Slate steps, some with an ember along the edge.
  steps: { name: "Steps", middle: 560, least: 0, plain: "#262c33", paint: `
vec3 paint(vec2 p) {
  // Measured along the two directions of a step, all lines are the same one moved over.
  vec2 q = p - vec2(.363, 1.14);
  float a = (q.x * -.5 - .235 * q.y) / -.2412, b = (.52 * q.y + .08 * q.x) / -.2412;
  float v = (a + b) * .5, u = a - b;
  float zig = asin(.94 * cos(6.2832 * v)) / asin(.94) * .5;
  float n = (u + .5 + zig) / .779, i = floor(n), f = n - i, w = fwidth(n);
  if (w > .5) w = .02;
  float shade = clamp((i + 7.) / 13., 0., 1.);
  vec3 dark = ${ramp("shade", [0, "#0b0d0e"], [.2, "#171b1f"], [.4, "#262a34"], [.6, "#343c45"], [.8, "#444c58"], [1, "#56616b"])};
  vec3 c = dark * (1. + .05 * (hash(i + 30.) - .5));
  c = mix(${ramp("shade - .077", [0, "#0b0d0e"], [.2, "#171b1f"], [.4, "#262a34"], [.6, "#343c45"], [.8, "#444c58"], [1, "#56616b"])}, c, smoothstep(0., w * 1.4, f));
  c *= 1. - .05 * exp(-f * 9.);
  // The ember sits on every fifth edge and glows upwards.
  float m = mod(i, 5.), up = m == 4. ? 1. - f : 9., near = min(up, m == 0. ? f : 9.);
  float steep = smoothstep(.3, -.3, sin(6.2832 * v)), run = .72 + .28 * sin(v * 6.2832 * .5 - time * .6);
  c = mix(c, ${tone("#a83a1e")}, exp(-up * 4.2) * mix(.52, .3, steep) * run * smoothstep(1., .55, up));
  c = mix(c, ${tone("#ff4218")}, smoothstep(w * 1.5, w * .4, near) * (.12 + .88 * steep) * run);
  return c * (.97 + .06 * noise(p * vec2(160., 160.)));
}` },

  // Panes of frosted light that meet at a corner.
  facets: { name: "Facets", after: "Hk3ToN", turned: true, middle: 660, least: 860, plain: "#7c7a8c", paint: `
vec3 paint(vec2 p) {
  p += .008 * vec2(sin(time * .2), cos(time * .17));
  float breath = .5 + .5 * sin(time * .4);
  vec2 o = p - vec2(.355, .795);
  // Which side of the two lines that cross.
  float x = (o.x * .795 + o.y * .775) / 1.11;
  float u = (o.x - o.y * 1.03) * .7, v = (o.x + o.y * 1.03) * .7;
  // Behind everything: grey that turns pink.
  vec3 c = mix(${tone("#a9a8ae")}, ${tone("#75738a")}, smoothstep(1.3, 2.05, p.x));
  c = mix(c, ${tone("#ab8ea0")}, glow(p, vec2(1.6, .75), vec2(.5, .26)) * .7);
  c = mix(c, ${tone("#c0719f")}, glow(p, vec2(1.5, 1.1), vec2(.36, .24)) * .95);
  c = mix(c, ${tone("#a03c98")}, glow(p, vec2(1.24, 1.14), vec2(.24, .16)) * .85);
  c = mix(c, ${tone("#4a1a5e")}, glow(p, vec2(.9, 1.02), vec2(.36, .26)) * .98);
  c = mix(c, ${tone("#5d5672")}, glow(p, vec2(1.18, .74), vec2(.24, .16)) * .7);
  // The dark pane.
  float deep = p.y + .1 * sin(p.x * 7. + p.y * 3.) - .1 * (p.x - .8);
  float edge = side(p, ${spot(695, 1125)}, ${spot(1240, 595)});
  vec3 pane = ${ramp("deep", [.1, "#aaacb4"], [.3, "#8a93a4"], [.56, "#565a76"], [.84, "#1c1c26"], [1.1, "#101018"])};
  pane = mix(pane, ${tone("#2a3140")}, glow(p, vec2(.6, .56), vec2(.08, .07)) * .8);
  pane = mix(pane, ${tone("#6e7ea0")}, glow(p, vec2(.6, .66), vec2(.06, .1)) * .6);
  pane = mix(pane, ${tone("#4448a0")}, glow(p, vec2(.58, .94), vec2(.09, .13)) * .9);
  float bead = smoothstep(.235, .185, length((p - vec2(.36, .775)) * vec2(1., .82)));
  pane = mix(pane, mix(${tone("#06a0ff")}, ${tone("#00d2f8")}, smoothstep(.36, .52, p.x)) * (.92 + .1 * breath), bead);
  pane = mix(pane, ${tone("#0a72c8")}, bead * smoothstep(.82, .95, p.y) * .8);
  float fade_ = smoothstep(1.32, .98, p.x + .2 * (.6 - p.y));
  c = mix(c, pane, on(-edge, mix(.003, .06, smoothstep(.98, 1.26, p.x))) * mix(fade_, 1., smoothstep(.62, .9, p.y)));
  // Left of the crossing.
  vec3 slate = mix(${tone("#5c7694")}, ${tone("#6a6a86")}, smoothstep(.55, .95, p.y));
  vec3 fire = ${ramp("p.x + (p.y - .95) * .35", [.02, "#a85a34"], [.16, "#e08a2c"], [.32, "#fbb010"], [.46, "#ff8a10"], [.58, "#ff5a18"], [.68, "#ff2a1c"])};
  vec3 pearl = ${ramp("p.x + .18 * (p.y - .3)", [0, "#6a92b4"], [.14, "#7fa0c2"], [.3, "#a2b6c0"], [.52, "#bcbcc0"], [.82, "#c9c4ca"])};
  c = mix(c, fire, on(-u, .001) * on(v, .012));
  c = mix(c, slate, on(-u, .012) * on(-v, .014));
  c = mix(c, pearl, mix(on(-x, .001), on(u, .012), step(p.x, .355)));
  return c;
}` }
} satisfies Record<string, Painting>;

export type Scene = keyof typeof paintings;
const scenes: Record<Scene, Painting> = paintings;
export const scenery = (Object.keys(scenes) as Scene[]).map(id => [id, scenes[id].name] as const);
export const isScene = (id: string): id is Scene => Object.hasOwn(scenes, id);
/** Who made the picture it follows. Some artists are still unknown. */
export const afterOf = (id: Scene) => scenes[id].after;
export const plainOf = (id: Scene) => scenes[id].plain;
export const sourceOf = (id: Scene) => HEAD + scenes[id].paint + MAIN;
/** The part of a picture that fills a space. Something very wide squeezes it a
 *  little, so that more of it stays in view. */
export function viewOf(id: Scene, width: number, height: number) {
  const { middle, least, turned } = scenes[id];
  const tall = Math.max(2 * height / width, least / 1000);
  const top = Math.max(0, middle / 1000 - tall / 2);
  return turned ? { corner: [2, top], size: [-2, tall] } : { corner: [0, top], size: [2, tall] };
}
