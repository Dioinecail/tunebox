// Abstract pictures to put behind a name. They are painted here instead of
// being kept as files, so they stay sharp at any size and can move a little.
// Five of them follow a picture by someone else, who allows that: "after" names
// the artist, and the README links to the pictures. The others are our own.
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

type Painting = { name: string; /** Who made the picture it follows, if it follows one. */ after?: string; /** What stays in view in something wide, down the picture. */ middle: number; /** How much of its height at least, 0 to never squeeze it. */ least: number;
  /** Mirrored, so that the best of it is not behind the name. */ turned?: boolean; /** Shown until it is painted. */ plain: string; paint: string };
const paintings = {
  // Satin gathered at a point above, cold on one side and warm on the other.
  silk: { name: "Silk", middle: 520, least: 620, plain: "#0b1220", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 0.);
  vec2 d = p - vec2(1.42, -.2);
  float r = length(d), a = atan(d.x, d.y);
  // The folds spread out from the pin and grow softer on the way down.
  float w = a * 8.5 + .7 * sin(a * 3.7 + 1.1) + (.32 * sin(r * 3.1 - a * 2.6 + time * .16) + 1.5 * (fbm(vec2(a * 1.7 + 3., r * .9 - time * .01)) - .48)) * smoothstep(.1, .9, r);
  float high = sin(w) + .5 * sin(w * 2.3 + r * 1.3 + .8) + .22 * sin(w * 4.7 - r * 2.1);
  float lean = cos(w) + .55 * cos(w * 2.3 + r * 1.3 + .8) + .3 * cos(w * 4.7 - r * 2.1);
  float warm = smoothstep(-.62, .34, a + .1 * sin(r * 4.));
  vec3 deep = mix(${tone("#060a1c")}, ${tone("#170805")}, warm);
  vec3 cloth = ${ramp("warm", [0, "#1d5fc4"], [.3, "#2a3f9c"], [.5, "#33204e"], [.7, "#9a3a16"], [1, "#ee8420"])};
  vec3 shine = ${ramp("warm", [0, "#a8f2ff"], [.35, "#8db4ff"], [.55, "#d79ab8"], [.8, "#ffc48a"], [1, "#fff0c8"])};
  float open = smoothstep(-1.5, 1.1, high), face = .5 + .5 * clamp(lean / 1.35, -1., 1.);
  vec3 c = mix(deep, cloth, open * (.12 + .88 * face * face));
  c += shine * bump(lean - .82, .3) * open * .55;
  c += shine * bump(lean - 1.32, .13) * smoothstep(.2, 1., high) * .6;
  // Light from the other side reaches into the valleys.
  c += mix(${tone("#123a78")}, ${tone("#5a1f38")}, warm) * bump(lean + 1.1, .4) * .5;
  return c * smoothstep(-.1, .5, r) * (1. - .55 * smoothstep(.75, 1.9, r));
}` },

  // A shell of gas around a star that has gone out.
  nebula: { name: "Nebula", middle: 540, least: 640, plain: "#1a0e1e", paint: `
float dust(vec2 p, float many, float much) {
  vec2 g = p * many, i = floor(g); float n = hash(i + 3.1);
  vec2 at = .2 + .6 * hash2(i + 9.);
  return smoothstep(.16, .02, length(fract(g) - at)) * step(1. - much, n) * (.35 + .65 * hash(i + 20.)) * (.75 + .25 * sin(time * (.5 + n) + n * 90.));
}
vec3 paint(vec2 p) {
  float t = time * .012;
  vec2 q = turn(.42) * (p - vec2(1.34, .54)) * vec2(1., 1.28);
  float r = length(q); vec2 way = q / max(r, .001);
  float cloud = fbm(q * 3.2 + vec2(t, -t) + 2.) - .48, rays = fbm(way * 3. + q * 2.6 + 7.) - .48, fine = fbm(way * 5. + q * 11. - t * 3.) - .48;
  float s = r + cloud * .2 + rays * .13 + fine * .035;
  vec3 c = mix(${tone("#07070d")}, ${tone("#22102c")}, smoothstep(1.35, .3, r + cloud * .5));
  c += ${tone("#5b1f4a")} * smoothstep(.95, .42, s) * (.45 + rays);
  // Red outside, orange, then the pale edge of the hollow.
  float veil = 1. + fine * 1.7;
  c = mix(c, ${tone("#c22c4c")}, bump(s - .47, .12) * .8 * veil);
  c = mix(c, ${tone("#ff6a24")}, bump(s - .385, .07) * .95 * veil);
  c = mix(c, ${tone("#ffc49a")}, bump(s - .325, .034) * (.75 + rays * 1.6));
  float inside = smoothstep(.34, .22, s);
  vec3 hollow = mix(${tone("#0b3f56")}, ${tone("#1fa9c8")}, smoothstep(.05, .3, s) * (.8 + cloud * 1.6));
  c = mix(c, hollow, inside * .92);
  c += ${tone("#52e0d8")} * bump(s - .275, .035) * (.55 + fine * 1.4);
  // Threads that were thrown further than the rest.
  float thread = smoothstep(.1, .3, rays + fine * .4) * smoothstep(.95, .5, r) * smoothstep(.38, .52, r);
  c += ${tone("#ff5a4c")} * thread * .4 + ${tone("#1c8f98")} * smoothstep(.08, .26, -rays) * bump(r - .72, .2) * .4;
  c += ${tone("#e8fbff")} * (glow(p, vec2(1.34, .54), vec2(.008, .01)) + glow(p, vec2(1.34, .54), vec2(.034, .042)) * .3);
  float far = smoothstep(.25, .7, r);
  return c + ${tone("#cfdcff")} * (dust(p, 60., .05 * far) * .9 + dust(p + 3.7, 120., .12 * far + .02) * .6 + dust(p + 8.1, 34., .03 * far));
}` },

  // The edge of a planet, just after the sun went behind it.
  afterglow: { name: "Afterglow", middle: 500, least: 620, plain: "#151d23", paint: `
vec3 paint(vec2 p) {
  float breath = .5 + .5 * sin(time * .3);
  vec2 d = p - vec2(.78, 2.56);
  float up = length(d) - 1.94, a = atan(d.x, -d.y);
  // The sun is under this place of the edge.
  float near = a - .36 + .05 * sin(time * .06), sun = exp(-near * near / .035), wide = exp(-near * near / .2);
  float air = max(up, 0.), haze = fbm(vec2(a * 4. + time * .012 + 9., up * 26. + a * 3.)) - .48;
  vec3 c = mix(${tone("#070b10")}, ${tone("#13222c")}, smoothstep(.62, .05, up));
  c = mix(c, ${tone("#2f6a78")}, exp(-air * 5.) * (.75 + .3 * haze) * (1. - wide * .75));
  c = mix(c, ${tone("#8ae4ec")}, exp(-air * 15.) * (.72 - .6 * wide) * (1. + haze * .5));
  c = mix(c, ${tone("#c4683f")}, exp(-air * 5.6) * wide * .62 * (1. + haze));
  c = mix(c, ${tone("#f97a90")}, exp(-air * 9.) * (sun * .9 + wide * .42));
  c = mix(c, ${tone("#ffc9b0")}, exp(-air * 24.) * (sun * .9 + wide * .2) * (.92 + .08 * breath));
  c += ${tone("#fff2ea")} * hair(up - .004, .007) * (.25 + 1.1 * sun);
  // Thin clouds lie in the light.
  c *= 1. - .3 * smoothstep(-.02, .24, haze) * bump(up - .11, .07);
  vec3 ground = mix(${tone("#090d12")}, ${tone("#1c2a34")}, exp(min(up, 0.) * 7.) * (.5 + .5 * wide));
  ground += ${tone("#7a3444")} * exp(min(up, 0.) * 22.) * sun * .8;
  c = mix(ground, c, on(up, .0015));
  vec2 g = p * 52., i = floor(g); float star = hash(i + 4.);
  c += .7 * step(.955, star) * smoothstep(.09, .02, length(fract(g) - .2 - .6 * hash2(i))) * smoothstep(.16, .5, up) * (.5 + .5 * sin(time * star + star * 80.));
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

  // A dark pane, struck once.
  shards: { name: "Shards", middle: 520, least: 620, plain: "#101416", paint: `
float crack(float i) { return i + .62 * (hash(mod(i, 19.) + .5) - .5); }
float ring(float k, float n) { return .034 * exp2(k * .82 + 1.1 * hash(n * 7.3 + k * 3.1)); }
vec3 paint(vec2 p) {
  vec2 d = p - vec2(1.33, .47);
  float r = length(d), a = (atan(d.y, d.x) / 6.28318 + .5) * 19.;
  float n = floor(a);
  if (a < crack(n)) n--; else if (a > crack(n + 1.)) n++;
  float from = crack(n), to = crack(n + 1.), id = mod(n, 19.);
  float middle = ((from + to) * .5 / 19. - .5) * 6.28318, off = (a / 19. - .5) * 6.28318 - middle;
  // Straight across the wedge, a little askew.
  float s = r * cos(off) * (1. + off * 1.6 * (hash(id + 40.) - .5));
  float k = -1.; for (int j = 0; j < 9; j++) if (s > ring(float(j), id)) k = float(j);
  float edge = min(r * sin(min(a - from, to - a) / 19. * 6.28318), min(k < 0. ? 9. : s - ring(k, id), ring(k + 1., id) - s));
  float who = hash(vec2(id, k) + 11.), tilt = hash(vec2(id, k) + 47.);
  // Every piece leans its own way and mirrors another part of the room.
  vec2 lean = vec2(cos(who * 6.28318), sin(who * 6.28318));
  float room = dot(d, lean) * (1.4 + tilt * 2.4) + tilt * 3.1 + dot(vec2(cos(middle), sin(middle)), vec2(.62, -.55)) * .9 + time * .035;
  float light = pow(.5 + .5 * sin(room * 2.4), 3.) * (.25 + .9 * tilt * tilt);
  vec3 c = ${ramp("light", [0, "#0a0c0f"], [.12, "#171c20"], [.34, "#333d42"], [.6, "#7d898e"], [.95, "#e8eded"])};
  c *= .3 + .7 * smoothstep(1.05, .2, r);
  // The broken edges catch the light, and the gaps are black.
  float rim = bump(edge - .006, .0045) * smoothstep(.02, .12, r);
  c += ${tone("#c4d2d6")} * rim * (.1 + .75 * pow(.5 + .5 * sin(who * 40. + middle * 2.), 2.));
  c *= smoothstep(.0002, .0028 + fwidth(edge) * .6, edge);
  c = mix(c, ${tone("#dfe8ea")}, exp(-r * r / .0011) * .75);
  float pass = p.x * .62 + p.y * .78 - mod(time * .14, 3.4) + .5;
  return c * (1. + .55 * bump(pass, .16));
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

  // A cut and polished stone, with its bands around a hollow.
  onyx: { name: "Onyx", middle: 520, least: 640, plain: "#0c0c0c", paint: `
vec3 paint(vec2 p) {
  p = flow(p, 5.);
  vec2 d = turn(-.28) * (p - vec2(1.42, .5));
  float f = length(d * vec2(.82, 1.3)) + .34 * (fbm(p * 1.5 + 4.) - .48) + .045 * (fbm(p * 5.) - .48);
  float b = f * 17. + .9 * sin(f * 19. + 1.) + 1., cloud = fbm(p * 7. + 2.);
  float i = floor(b), x = b - i, wide = fwidth(b);
  float now = hash(i + .7), next = hash(i + 1.7), last = hash(i - .3);
  // Dark layers, each a little lighter toward its outer side.
  float tint = mix(mix(last, now, .5), mix(now, next, .5), x) * .35 + now * .65;
  float gray = .01 + .1 * tint * tint * (.7 + .6 * cloud) + .05 * x * now;
  vec3 c = vec3(gray) * vec3(1., .99, .97);
  // A few are nearly white, and have finer ones beside them.
  float vein = step(.7, hash(i * 1.7 + 5.2));
  float line = smoothstep(.02, .02 + max(wide * 1.3, .07), x) * smoothstep(.34 + max(wide, .05), .3, x);
  float fine = bump(x - .56, max(.035, wide * .7)) * .5 + bump(x - .74, max(.025, wide * .7)) * .3;
  // They let some light through, so they are never evenly white.
  float milk = smoothstep(.25, .7, fbm(p * 3.1 + i * 2.7)) * (.35 + .65 * x);
  c = mix(c, vec3(.86, .83, .79) * (.34 + .8 * milk), line * vein * (.55 + .45 * milk));
  c += vec3(.42, .4, .38) * fine * vein * (.3 + milk);
  c += vec3(.11, .105, .1) * bump(x - .02, max(.03, wide)) * (1. - vein);
  // The hollow, with crystals in it.
  float hole = smoothstep(.115, .075, f);
  vec2 cell = cells(d * 62.);
  vec3 druse = vec3(.02) + vec3(.34, .35, .38) * pow(cell.x, 5.) * (.5 + .5 * sin(time * .7 + cell.x * 60.)) + .1 * cell.x * smoothstep(0., .2, cell.y);
  c = mix(c, druse, hole);
  // The polish mirrors a window.
  float gleam = d.x * .5 + d.y * .85 + .05 * sin(p.x * 3.);
  c += vec3(.075, .08, .088) * smoothstep(-.42, -.3, gleam) * smoothstep(-.02, -.16, gleam) * smoothstep(1.3, .1, length(d));
  return c;
}` },

  // Columns of colored light, like the picture of a chord.
  spectrum: { name: "Spectrum", middle: 560, least: 640, plain: "#2a1440", paint: `
vec3 hue(float x) { return ${ramp("x", [0, "#2b1f9e"], [.18, "#6a2cf0"], [.38, "#d62fb4"], [.56, "#ff3f5e"], [.74, "#ff8a2a"], [.88, "#ffd04a"], [1, "#6fe0c8"])}; }
float level(float i, float n) {
  float t = time * .09;
  return .2 + .52 * noise(vec2(i * .34 + n * 9., t + n)) + .3 * noise(vec2(i * .93 + n, t * 1.7 + 5.));
}
vec3 row(vec3 c, vec2 p, float many, float n, float soft, float much) {
  float x = p.x * many + n * .37, i = floor(x), u = (fract(x) - .5) / many, half_ = .5 / many - .0045;
  float top = 1.12 - level(i, n), w = min(half_, .034);
  // Rounded above, and without an end below.
  vec2 q = vec2(max(abs(u) - half_ + w, 0.), min(p.y - top - w, 0.));
  float d = w - length(q), in_ = smoothstep(-soft, soft, d);
  if (p.y > top + w) in_ = smoothstep(-soft, soft, half_ - abs(u));
  float down = max(p.y - top, 0.);
  vec3 k = hue(clamp((i + .5 - n * .37) / many / 2. + .04 * sin(i * 2.3 + n), 0., 1.));
  float lit = .16 + .9 * exp(-down * 5.2) + .16 * u / half_;
  c = mix(c, k * lit, in_ * much);
  // Its head glows.
  c += mix(k, vec3(1), .45) * in_ * exp(-down * 30.) * .5 * much;
  // So does the air around it, which its neighbors share.
  for (float n_ = -1.; n_ < 1.5; n_++) c += hue(clamp((i + n_ + .5 - n * .37) / many / 2., 0., 1.)) * glow(vec2(u - n_ / many, p.y), vec2(0, 1.14 - level(i + n_, n)), vec2(.42 / many, .06)) * .17 * much;
  return c;
}
vec3 paint(vec2 p) {
  float x = p.x * .5;
  vec3 c = mix(${tone("#0b0716")}, hue(clamp(x, 0., 1.)) * .3, smoothstep(.1, 1.3, p.y));
  c = row(c, p, 5.5, 2., .02, .5);
  c = row(c, p, 9., 1., .006, .62);
  return row(c, p, 15., 0., .0015, .86);
}` },

  // A town by a river, from the window of a plane.
  lights: { name: "City lights", middle: 560, least: 640, plain: "#0a0610", paint: `
float road(float x, float wide, float w) { return exp(-x * x / (wide * wide + w * w)) * wide / sqrt(wide * wide + w * w); }
float lamps(vec2 g, float gap, float seed, vec2 w) {
  float i = floor(g.x / gap); vec2 d = vec2(g.x - (i + .5) * gap, g.y);
  float s = .011 + .7 * max(w.x, w.y);
  return exp(-dot(d, d) / (s * s)) * min(1., .011 * 2.2 / s) * step(.12, hash(vec2(i, seed)));
}
vec3 paint(vec2 p) {
  // The ground, seen at a slant.
  float far = 1. / (p.y + .42);
  vec2 q = vec2((p.x - 1.) * far, far * 1.6) * 1.75;
  q = turn(.44) * q + 7. + vec2(.4 * sin(time * .012), 0);
  q += .05 * sin(q.yx * 1.3 + 1.);
  float busy = smoothstep(.2, .72, fbm(q * .9 + 3.));
  float bank = q.x * .36 - q.y + 7.0 + .3 * sin(q.x * 1.5) + .1 * sin(q.x * 3.7 + 1.), river = smoothstep(.2, .17, abs(bank));
  vec3 c = mix(${tone("#07050c")}, ${tone("#1c0a0c")}, busy);
  // Blocks of windows between the streets.
  vec2 s = q * 2.6, sharp = fwidth(q);
  vec2 m = q * 15.6, j = floor(m); float home = hash(j + 2.);
  vec2 spot_ = fract(m) - .5; float size = .15 + .6 * max(fwidth(m.x), fwidth(m.y));
  vec3 kind = home > .9 ? ${tone("#ff4420")} : home > .82 ? ${tone("#d8e87a")} : ${tone("#ff9a3c")};
  c += kind * exp(-dot(spot_, spot_) / (size * size)) * min(1., .03 / (size * size)) * step(.62, home) * (.12 + .7 * busy);
  // Streets with lamps, and two avenues with cars on them.
  vec2 g = (s - floor(s + .5)) / 2.6;
  float small = road(g.x, .011, sharp.x) + road(g.y, .011, sharp.y);
  c += ${tone("#ff7a26")} * small * (.12 + .4 * busy);
  c += ${tone("#ffd08a")} * (lamps(vec2(q.x, g.y), .064, floor(s.y + .5), sharp) + lamps(vec2(q.y, g.x), .064, floor(s.x + .5) + 50., sharp.yx)) * (.35 + .9 * busy);
  vec2 big = q * .867 + vec2(.3, .5), way = (fract(big) - .5) / .867;
  c += ${tone("#ff5a1c")} * (road(way.x, .017, sharp.x) + road(way.y, .017, sharp.y)) * .85 + ${tone("#ff8a3c")} * (road(way.x, .07, sharp.x) + road(way.y, .07, sharp.y)) * .16;
  vec2 lane = vec2(q.y * 9. - time * .3 * sign(way.x), q.x * 9. + time * .3 * sign(way.y));
  c += ${tone("#fff0d0")} * (road(way.x - .007, .005, sharp.x) * smoothstep(.55, .8, noise(vec2(lane.x, 3.))) + road(way.y - .007, .005, sharp.y) * smoothstep(.55, .8, noise(vec2(lane.y, 8.)))) * 1.3;
  c += ${tone("#ff2010")} * (road(way.x + .007, .005, sharp.x) * smoothstep(.55, .8, noise(vec2(lane.x, 13.))) + road(way.y + .007, .005, sharp.y) * smoothstep(.55, .8, noise(vec2(lane.y, 18.)))) * 1.6;
  // Only the bridges cross the water, which mirrors the shore.
  float cross_ = max(road(way.x, .02, sharp.x), road(way.y, .02, sharp.y) * .6);
  vec3 water = ${tone("#05060d")} + ${tone("#a84a1c")} * exp(-(.2 - abs(bank)) * 13.) * (.12 + .75 * pow(noise(vec2(q.x * 26., bank * 9. + time * .1)), 2.)) * 1.5;
  c = mix(c, water, river * (1. - .85 * min(1., cross_)));
  c += ${tone("#ff8a40")} * road(abs(bank) - .195, .008, fwidth(bank)) * .6;
  // Haze toward the horizon.
  c = mix(c, ${tone("#5a2214")}, 0.62 * smoothstep(1.2, 2.45, far));
  return c * (.8 + .35 * smoothstep(.2, 1.5, p.x));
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

  // A sheet of dark paper that is still flat on the left and folded on the right.
  fold: { name: "Fold", middle: 520, least: 640, plain: "#1c1c1c", paint: `
vec3 paint(vec2 p) {
  vec2 q = turn(.2) * (p - vec2(1., .55));
  float up = smoothstep(-.95, .75, q.x + .13 * sin(time * .16)), sway = .03 * sin(time * .17 + q.x * 2.);
  float u = q.x * 5.2 + 40.5, i = floor(u), x = u - i, side_ = mod(i, 2.);
  float zig = abs(fract(u * .5) * 2. - 1.);
  float v = q.y * 5.6 + zig * (.95 * up) + sway * 3. + 20., j = floor(v), y = v - j, row = mod(j, 2.);
  // Four kinds of faces, and only one of them looks at the lamp.
  float light = side_ < .5 ? (row < .5 ? .3 : .115) : (row < .5 ? .15 : .045);
  float flat_ = .115 + .03 * q.x;
  // Darker where two faces meet in a valley.
  float valley = side_ < .5 ? x : 1. - x, dip = row < .5 ? 1. - y : y;
  light *= .68 + .42 * smoothstep(0., .75, valley) + .16 * smoothstep(0., .5, dip);
  float gray = mix(flat_, light, up * .92);
  float ridge = side_ < .5 ? 1. - x : x, crest = row < .5 ? y : 1. - y;
  gray += (hair(ridge, .012) * .16 + hair(crest, .012) * .1) * up;
  gray -= (hair(valley, .02) * .06 + hair(dip, .02) * .05) * up;
  // The first creases are only just pressed in.
  gray += (hair(min(x, 1. - x), .012) * .035 + hair(min(y, 1. - y), .012) * .03) * smoothstep(0., .12, up) * (1. - up);
  gray *= .72 + .5 * exp(-dot(p - vec2(1.55, .3), p - vec2(1.55, .3)) * 1.1);
  gray += (fbm(p * 60.) - .48) * .012;
  return max(gray, .01) * vec3(1., .995, .98);
}` },

  // An open-air theater at night, from above. Only the stage is lit.
  steps: { name: "Steps", middle: 560, least: 620, plain: "#262c33", paint: `
vec3 paint(vec2 p) {
  // Looking down into it at a slant: every row lies higher, and so further up.
  const vec2 UP = vec2(.06, -.36);
  vec2 d = (p - vec2(1.4, .7)) * vec2(1., 1.3);
  float in_ = dot(d, UP), k = 1. - dot(UP, UP);
  float r = (sqrt(in_ * in_ + k * dot(d, d)) - in_) / k, breath = .5 + .5 * sin(time * .35);
  vec2 way = d / max(r, .001) - UP;
  const float W = .088;
  float a = atan(way.y, way.x), sharp = fwidth(r) / W;
  // Stairs lead up between the seats, with two steps for each row.
  float part = 1.0472, n = floor(a / part), off = r * abs(sin(a - (n + .5) * part));
  float aisle = 1. - on(off - .024), high = max(0., (r - .17) / W), rows = high * (aisle > .5 ? 3. : 1.);
  float i = floor(rows), x = rows - i, tall = clamp(.3 - .34 * way.y, .1, .6), soft = sharp * (aisle > .5 ? 3. : 1.);
  float facing = dot(-way, vec2(-.62, .78));
  float slope = clamp(high / 13., 0., 1.);
  vec3 tread = ${ramp("slope", [0, "#101418"], [.3, "#20272e"], [.7, "#38434c"], [1, "#4a5660"])};
  // The top of a row, worn a little lighter toward its front.
  vec3 c = tread * (.78 + .34 * smoothstep(1., tall, x)) * (.93 + .14 * noise(vec2(a * 40., i)));
  float front = 1. - smoothstep(tall - soft, tall + soft * .2, x);
  c = mix(c, tread * (.5 + .42 * facing), front * (1. - .45 * aisle));
  c *= 1. - .5 * smoothstep(.72, 1., x) * (.6 - .4 * facing);
  float lip = bump(x - tall - soft * .6, max(.045, soft));
  c += vec3(.3, .35, .4) * lip * (.32 + .3 * facing) * (.35 + .65 * slope);
  c = mix(c, c * 1.25 + .006, aisle);
  // Warm light from the middle climbs the rows.
  float fire = exp(-high * .42) * (.9 + .1 * breath) * (1. + .3 * sin(high * .8 - time * .5));
  c += ${tone("#ff5a24")} * fire * (front * .85 * (1. - .4 * aisle) + .1) + ${tone("#ff9a60")} * lip * fire * .6;
  vec2 e = d / .17;
  vec3 floor_ = mix(${tone("#ffc08a")}, ${tone("#b83a18")}, smoothstep(0., 1.15, length(e - vec2(-.15, .1)))) * (.92 + .08 * breath);
  floor_ *= .9 + .1 * on(sin((e.x * .8 + e.y * .6) * 26.), .35);
  return mix(floor_, c, on(r - .17));
}` },

  // A cut gem, which breaks the light behind it into colors.
  facets: { name: "Facets", middle: 540, least: 620, plain: "#7c7a8c", paint: `
vec3 stone(float n) {
  return n < .16 ? ${tone("#a9bccb")} : n < .3 ? ${tone("#5c7694")} : n < .42 ? ${tone("#14b4f4")} : n < .56 ? ${tone("#ff9a18")} : n < .66 ? ${tone("#ff4a24")} : n < .78 ? ${tone("#a03c98")} : n < .9 ? ${tone("#4a2a78")} : ${tone("#d8cfd8")};
}
/* One face: its color, a second one it runs into, and which way. */
vec3 gleam(vec2 q, float id, float bright) {
  float a = hash(id + 3.) * 6.28318;
  float x = .5 + .5 * sin(dot(q, vec2(cos(a), sin(a))) * 2.6 + hash(id) * 6. + time * .12 * (hash(id + 9.) - .3));
  vec3 k = mix(stone(hash(id + 1.)), stone(hash(id + 2.)), smoothstep(.15, .85, x));
  // Violet in the shade, nearly white where it mirrors the lamp.
  k = mix(k * vec3(.5, .4, .72) + vec3(.03, .02, .07), k, smoothstep(0., .6, x));
  return mix(k, vec3(.97, .96, 1.), .55 * smoothstep(.8, 1., x)) * bright;
}
vec3 paint(vec2 p) {
  const float P8 = .392699;
  vec2 d = p - vec2(1.4, .62);
  vec3 c = ${ramp("p.x * .5 + p.y * .18", [0, "#8d9cac"], [.4, "#8a8798"], [.75, "#77718a"], [1.1, "#5c5472"])};
  // Colors that fell through it onto the table.
  vec2 s = turn(.5) * (p - vec2(.36, .8));
  float beams = .5 + .5 * sin(s.y * 17. + sin(s.x * 3.) * 1.5 + time * .1);
  c = mix(c, stone(fract(floor(s.y * 5.4 + 20.) * .37)), .34 * beams * exp(-dot(s * vec2(1.25, 2.6), s * vec2(1.25, 2.6))));
  c *= 1. - .5 * smoothstep(1.12, .8, length(d - vec2(-.06, .07)));
  vec2 q = turn(.17 + .05 * sin(time * .11)) * d / .92;
  float r = length(q), a = atan(q.y, q.x), n = floor(a / (2. * P8) + .5), b = a - n * 2. * P8;
  vec2 f = r * vec2(cos(b), abs(sin(b)));
  const vec2 V0 = vec2(.54, 0), V1 = vec2(.7206, .2985), V2 = vec2(1.02, 0), M = vec2(.92388, .38268);
  float table = .54 * M.x - dot(f, M), star = side(f, V0, V1), kite = side(f, V2, V1), half_ = floor(a / P8), between = floor(a / (2. * P8));
  float edge; vec3 g;
  if (table > 0.) {
    // Through the top you see the back of the stone.
    float back = r * cos(b) , turned_ = mod(floor(a / P8), 2.);
    float inner = side(f, vec2(.2, 0), vec2(.44, .182));
    g = inner > 0. ? gleam(q, half_ + 60., .82 + .36 * turned_) : gleam(q, n + 90., 1.05);
    g = mix(g, ${tone("#f4f1f4")}, .2 + .35 * bump(q.x * .7 + q.y * .7 + .16 + .02 * sin(time * .2), .09));
    edge = min(table, min(abs(inner), f.y + step(inner, 0.)));
  } else if (star > 0.) { g = gleam(q, mod(between, 8.) + 20., 1.08); edge = min(-table, star); }
  else if (kite > 0.) { g = gleam(q, mod(n, 8.) + 40., .95); edge = min(-star, kite); }
  else { g = gleam(q, mod(half_, 16.) + 130., .72); edge = min(-kite, r * sin(P8 - abs(b))); }
  float lit = .82 + .34 * dot(q / max(r, .001), normalize(vec2(-.5, -.8)));
  g = g * mix(1., lit, smoothstep(.45, .7, r)) + vec3(.9, .92, 1.) * hair(edge, .0022) * .42;
  // The outline has corners too.
  float rim = r * cos(a - (half_ + .5) * P8) - .985;
  float body = 1. - on(rim);
  g += vec3(.8) * bump(rim + .008, .007) * .5;
  return mix(c, g, body);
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
