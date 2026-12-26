// Lettering drawn by shaders. The text is painted once and measured, so that
// every point knows how far it is from the edge of a letter.
import { shared, TOOLS } from "./glsl";

const HEAD = `${TOOLS}
uniform sampler2D mask, field, cover;
uniform vec2 size, gaze;
uniform float time, em, dark, own, first, line, count, tall;
uniform vec3 inks[3], text;
// Points are in pixels from the top left. One em is the size of the letters.
float letter(vec2 p) { return texture(mask, p / size).r; }
float inside(vec2 p) { return texture(field, p / size).r; }
// Which way the rounded surface leans, and the same for one with sharp ridges.
vec2 lean(vec2 p) {
  vec2 e = vec2(.022 * em, 0);
  return vec2(texture(field, (p + e.xy) / size).g - texture(field, (p - e.xy) / size).g, texture(field, (p + e.yx) / size).g - texture(field, (p - e.yx) / size).g) / .044;
}
vec2 ridge(vec2 p) {
  vec2 e = vec2(.012 * em, 0);
  return vec2(inside(p + e.xy) - inside(p - e.xy), inside(p + e.yx) - inside(p - e.yx)) / .024;
}
// From 0 at the top of the capitals to 1 at the line they stand on.
float level(vec2 p) {
  float row = clamp(floor((p.y - first + tall * 1.25) / line), 0., count - 1.);
  return (p.y - first - row * line + tall) / tall;
}
// How far up the next letter begins, or 9 if there is none that near.
float above(vec2 q, float most) {
  float t = 0.;
  for (int i = 0; i < 20; i++) {
    float d = inside((q - vec2(0, t)) * em);
    if (d > -.004) return t;
    t += max(.004, -d * .97);
    if (t > most) break;
  }
  return 9.;
}
vec4 solid(vec3 c, float a) { return vec4(clamp(c, 0., 1.) * a, a); }
vec4 over(vec4 top, vec4 under) { return top + under * (1. - top.a); }
vec3 ramp(float t) { t = clamp(t, 0., 1.) * 2.; return t < 1. ? mix(inks[0], inks[1], t) : mix(inks[1], inks[2], t - 1.); }
// The usual color of a material, or one mixed from the listener's own colors.
vec3 made(vec3 usual, vec3 mine) { return mix(usual, mine, own); }
vec3 pale(vec3 c, float t) { return mix(c, vec3(1), t); }
// Little four-pointed glints that come and go.
float glint(vec2 q, float many) {
  vec2 i = floor(q * many), f = fract(q * many) - .5;
  float seed = hash(i), beat = pow(max(0., sin(time * (.5 + seed) + seed * 40.)), 18.);
  f -= (hash2(i + 3.) - .5) * .6;
  return step(.72, seed) * beat * max(0., .012 / (abs(f.x) + .01) * .012 / (abs(f.y) + .01) * 6. - .02) * smoothstep(.45, .1, length(f));
}
`;
const MAIN = `
void main() {
  vec2 p = vec2(uv.x, 1. - uv.y) * size;
  result = paint(p, p / em, letter(p), inside(p));
}`;
const shader = (body: string) => HEAD + body + MAIN;

/** Polished metal under a sky. Dyed, chrome mirrors all three colors and gold
 * is tinted from one to the next along the word. */
const MIRROR = ["inks[0] * .5", "pale(inks[2], .72)", "inks[0] * .16", "pale(inks[1], .3)"];
const TINTED = ["tone * .52", "pale(tone, .74)", "tone * .2", "pale(tone, .2)"];
const METAL = (sky: string, haze: string, land: string, near: string, dye: string[]) => `
vec4 paint(vec2 p, vec2 q, float a, float d) {
  float along = p.x / size.x * 2.;
  vec3 tone = mix(mix(inks[0], inks[1], smoothstep(.2, 1., along)), inks[2], smoothstep(1., 1.8, along));
  vec3 sky = made(${sky}, ${dye[0]}), haze = made(${haze}, ${dye[1]}), land = made(${land}, ${dye[2]}), near = made(${near}, ${dye[3]});
  vec2 n = lean(p);
  float v = level(p);
  float t = v + n.y * .4 + .05 * sin(q.x * 1.5 + time * .5 + gaze.x) + .03 * sin(q.x * 3.7 - time * .33) + gaze.y * .07;
  float below = smoothstep(.535, .565, t);
  vec3 c = mix(mix(sky, haze, pow(clamp(t / .55, 0., 1.), 1.5)), mix(land, near, pow(clamp((t - .55) / .5, 0., 1.), .8)), below);
  // Light runs along the word from time to time.
  float sweep = fract((q.x - v * .35) * .11 - time * .13);
  c += .75 * exp(-pow((sweep - .5) * 26., 2.));
  c = mix(c, haze, (1. - smoothstep(.0, .035, d)) * clamp(.35 - n.y, 0., 1.) * .8);
  c *= 1. - (1. - smoothstep(.0, .05, d)) * clamp(n.y + .1, 0., 1.) * .5;
  vec4 edge = solid(land * .5, smoothstep(-.034, -.014, d) * mix(.9, .4, dark));
  c += glint(q, 1.3) * 1.4;
  return over(solid(c, a), edge);
}`;

export const effects = {
  plain: { name: "Solid", source: "" },
  gradient: { name: "Gradient", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  float t = p.x / size.x * 1.5 - .25 + .1 * sin(q.y * 1.6 + time * .5) + .09 * sin(time * .37) + gaze.x * .08;
  return solid(ramp(t), a);
}`) },
  neon: { name: "Neon", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec3 tint = mix(inks[1], inks[0], smoothstep(.2, .8, p.x / size.x + .12 * sin(q.y * 2. + time * .3)));
  float hum = .93 + .05 * sin(time * 2.1) + .02 * sin(time * 5.3);
  float away = abs(d - .034);
  float core = smoothstep(.022, .008, away), glow = exp(-away * 17.) * hum;
  float spill = exp(-max(0., .034 - d) * 5.5) * smoothstep(-.46, -.05, d) * .42 * hum;
  vec3 c = mix(tint * 1.1, vec3(1), core * mix(.12, .8, dark));
  float alpha = clamp(max(core, max(glow * .8, spill)) + a * .1, 0., 1.);
  // By day the glass itself has to show.
  vec3 glass = mix(tint * .6, pale(tint, .5), smoothstep(.013, .003, away));
  float tube = max(smoothstep(.034, .022, away), max(glow * .4, spill * .7) + a * .2);
  return mix(solid(glass, tube), solid(c, alpha), dark);
}`) },
  toon: { name: "Toon", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  // Two flat tones, a hard shine, a dark outline and a shadow in the second color.
  vec2 n = lean(p);
  float v = level(p) + .035 * sin(q.x * 3.4 + time * 1.1);
  vec3 c = mix(pale(inks[0], .5), inks[0], smoothstep(-.012, .012, v - .47));
  c = mix(c, vec3(1), smoothstep(.62, .68, dot(n, vec2(.5, .84))) * step(v, .5) * .85);
  vec3 line = mix(inks[1] * .3, inks[1] * .22, dark);
  vec2 drop = p - vec2(.045, .06 + .012 * sin(time * 1.3)) * em;
  vec4 outline = solid(line, smoothstep(-.058, -.044, d));
  vec4 shadow = solid(inks[1], smoothstep(-.058, -.044, inside(drop)));
  return over(over(solid(c, a), outline), shadow);
}`) },
  pop: { name: "Pop", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  // The letters stand on colored blocks that sway a little.
  float deep = .13 + .022 * sin(time * 1.5 - q.x * .9);
  vec2 way = normalize(vec2(.5 + gaze.x * .5 + .16 * sin(time * .6), 1.)) * deep * em;
  float side = 0., far = 0.;
  for (int i = 1; i <= 18; i++) {
    float k = float(i) / 18., s = letter(p - way * k);
    if (s > side) { side = s; far = k; }
  }
  vec3 block = mix(inks[0], inks[1], smoothstep(.45, .55, far));
  vec3 seam = block * mix(.62, .5, dark);
  return over(solid(text, a), solid(mix(block, seam, smoothstep(.02, .0, abs(d + .012)) * .8), side));
}`) },
  gummy: { name: "Gummy", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 n = lean(p);
  float t = p.x / size.x * 2.6 + .35 * sin(q.y * 1.7 + time * .45) + time * .06 + gaze.x * .15;
  vec3 c = pale(ramp(1. - abs(fract(t * .5) * 2. - 1.)), .24);
  // Light passes through the soft edges and bounces off the wet top.
  c = mix(c * .8, c, smoothstep(.0, .085, d));
  c += pale(c, .4) * .3 * smoothstep(-.1, -.75, n.y) * smoothstep(.1, .02, d);
  float wet = smoothstep(.55, .85, dot(n, vec2(.42, .9))) * smoothstep(.012, .03, d);
  c = mix(c, vec3(1), wet * .82);
  return over(solid(c, a), solid(c, exp(min(d, 0.) * 15.) * .3 * smoothstep(-.35, -.05, d)));
}`) },
  prism: { name: "Prism", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 n = lean(p);
  // Each facet bends the rainbow by another amount.
  vec2 w = turn(.62) * q * 1.9;
  float facet = hash(floor(w + .5 * floor(w.yx)));
  float t = q.x * .17 + q.y * .22 + (facet - .5) * .3 + n.x * .12 + time * .07 + gaze.x * .3;
  vec3 light = .56 + .46 * cos(6.28318 * (t + vec3(0., .33, .67)));
  vec3 c = made(light, ramp(1. - abs(fract(t) * 2. - 1.)));
  c = mix(c * .74, pale(c, .35), dark);
  c += .4 * pow(max(0., sin(t * 9. + facet * 6. + time * .6)), 12.);
  c = mix(pale(c, .75), c, smoothstep(.0, .022, d));
  return solid(c, a);
}`) },
  aurora: { name: "Aurora", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 w = q * vec2(.55, 1.1) + gaze * .16;
  float n = fbm(w + vec2(time * .1, -time * .06) + fbm(w * 1.5 - time * .08) * 1.5);
  float m = .5 + .5 * sin(q.x * 1.1 + n * 6. + time * .45);
  vec3 c = mix(inks[0], inks[1], smoothstep(.3, .68, n));
  c = mix(c, inks[2], smoothstep(.6, .98, m) * .9);
  c += (pow(m, 14.) * .3 + .1) * dark;
  return solid(c, a);
}`) },
  chrome: { name: "Chrome", source: shader(METAL("vec3(.2, .29, .44)", "vec3(1)", "vec3(.09, .11, .16)", "vec3(.82, .88, .96)", MIRROR)) },
  gold: { name: "Gold", source: shader(METAL("vec3(.62, .33, .05)", "vec3(1, .95, .72)", "vec3(.3, .13, .02)", "vec3(1, .77, .29)", TINTED)) },
  hologram: { name: "Hologram", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 n = lean(p);
  float sweep = dot(q, vec2(.3, .5)) + n.x * .26 + n.y * .2 + gaze.x * .55 + gaze.y * .3 + fbm(q * .8 + time * .03) * 1.1 + time * .07;
  float lap = fract(sweep) * 3.;
  vec3 loop = mix(mix(inks[0], inks[1], smoothstep(0., 1., lap)), mix(inks[2], inks[0], smoothstep(2., 3., lap)), smoothstep(1., 2., lap));
  vec3 c = made(.5 + .5 * cos(6.2832 * (sweep + vec3(0, .33, .67))), loop);
  c = mix(vec3(.8, .85, .95), c, .68);
  // The fine grooves of real foil, bent across a grid.
  float cell = hash(floor(q * 5.) + 2.);
  float groove = sin(dot(q * turn(cell * 3.), vec2(70, 34)) + time * .6);
  c += (.04 + .12 * pow(.5 + .5 * sin(sweep * 9. + cell * 6.), 6.)) * groove;
  c += .32 * pow(clamp(1. - abs(fract(sweep * .5) - .5) * 5., 0., 1.), 2.);
  c += glint(q, 2.2) * 1.8;
  c *= mix(.62, 1., smoothstep(0., .05, d + .02) * .6 + .4 - n.y * .2);
  return over(solid(c, a), solid(vec3(.1, .08, .22), smoothstep(-.03, -.012, d) * mix(.8, .35, dark)));
}`) },
  gem: { name: "Cut gem", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 cell = cells(q * vec2(2.1, 1.9) + 5.);
  float turned = cell.x * 6.2832;
  vec3 face = normalize(vec3(cos(turned), sin(turned), .9 + cell.x));
  // The rim is ground at an angle and catches the light by itself.
  float rim = 1. - smoothstep(.06, .072, d);
  face = normalize(mix(face, vec3(-ridge(p) * 1.4, .8), rim));
  vec3 light = normalize(vec3(sin(time * .5) * .8 + gaze.x, -.8 + cos(time * .37) * .4 + gaze.y, .9));
  float shine = max(0., dot(face, light));
  float x = (p.x - .5 * em) / (size.x - em);
  vec3 base = ramp(x + (cell.x - .5) * .35);
  vec3 c = base * (.34 + .78 * shine) + pow(shine, 9.) * .7;
  c += (1. - smoothstep(.0, .035, cell.y)) * (1. - rim) * .16;
  c = mix(c, base * .4, step(cell.x, .14) * (1. - rim) * .6);
  c += glint(q + 4., 1.7) * 2.;
  return over(solid(c, a), solid(base * .3, smoothstep(-.03, -.012, d) * .7));
}`) },
  galaxy: { name: "Galaxy", source: shader(`
float stars(vec2 q, float many, float deep) {
  q = q * many + gaze * deep + vec2(time * .02 * deep, 0);
  vec2 i = floor(q), f = fract(q) - .5 - (hash2(i) - .5) * .7;
  float seed = hash(i + 9.);
  return step(.6, seed) * (.55 + .45 * sin(time * (1. + seed * 2.) + seed * 60.)) * smoothstep(.1 * seed, 0., length(f));
}
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 w = q * .8 + gaze * .1 + time * .014;
  float n = fbm(w * 1.3 + fbm(w * 2.4 + 3.) * 1.6), m = fbm(w * 1.9 + 11. - n);
  vec3 c = mix(vec3(.05, .03, .15), inks[0] * .9, smoothstep(.34, .8, n));
  c = mix(c, inks[1], smoothstep(.46, .82, m) * .8);
  c += inks[2] * pow(smoothstep(.45, .95, n * m * 2.4), 2.) * .8;
  c += stars(q, 9., .5) + stars(q + 4., 5., 1.) * 1.3 + glint(q, 2.) * 2.;
  float rim = 1. - smoothstep(.012, .034, d);
  c = mix(c, mix(inks[0], vec3(1), .62), rim * dark * .9);
  vec3 halo = ramp(p.x / size.x);
  return over(solid(c, a), solid(halo, exp(min(d, 0.) * 11.) * .5 * smoothstep(-.4, -.1, d)));
}`) },
  tide: { name: "Tide", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  float v = level(p);
  float top = .46 + .06 * sin(q.x * 1.9 + time * 1.2) + .035 * sin(q.x * 4.3 - time * 1.7) + gaze.x * .08 * sin(q.x * .6);
  float back = .43 + .06 * sin(q.x * 1.6 - time * .9 + 2.) + .03 * sin(q.x * 3.6 + time * 1.3);
  float deep = (v - top) * 1.4;
  vec2 w = q * vec2(2.2, 3.) + vec2(time * .16, -time * .1);
  float net = 1. - abs(2. * fbm(w + fbm(w * 1.3 - time * .12)) - 1.);
  vec3 water = mix(inks[0], inks[0] * .5 + inks[1] * .14, clamp(deep, 0., 1.));
  water += pow(net, 9.) * .55 * (1.1 - clamp(deep, 0., 1.));
  water = mix(water, vec3(1), smoothstep(.055, .0, abs(v - top - .02)) * .8);
  vec3 c = mix(text, mix(text, inks[0], .5), smoothstep(-.008, .008, v - back));
  c = mix(c, water, smoothstep(-.008, .008, v - top));
  return solid(c, a);
}`) },
  frost: { name: "Frost", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 cell = cells(q * 3.4 + fbm(q * 3.) * .7);
  vec2 n = lean(p);
  float feather = pow(1. - smoothstep(0., .3, cell.y), 3.);
  vec3 c = mix(made(vec3(.45, .7, .93), pale(inks[0], .3)), made(vec3(.82, .94, 1), pale(inks[1], .66)), .5 + .5 * sin(cell.x * 20. + gaze.x * 2. + time * .3));
  c = mix(c, vec3(1), feather * .7);
  c *= .84 + .22 * clamp(-n.y - n.x * .5 + .5, 0., 1.);
  c = mix(c, vec3(1), 1. - smoothstep(.0, .045, d));
  // Deeper ice, where the background is light already.
  c *= mix(made(vec3(.42, .68, .9), vec3(.66)), vec3(1), dark);
  c += glint(q, 2.6) * 1.6;
  // Icicles hang where something is above them.
  float ice = 0., wide = .085, id = floor(q.x / wide), middle = (id + .5 + (hash(id) - .5) * .5) * wide;
  float reach = .08 + .3 * pow(hash(id + 4.), 2.2), hang = above(vec2(middle, q.y), reach);
  if (hang < reach) ice = smoothstep(.012, 0., abs(q.x - middle) - .032 * (1. - hang / reach));
  float bloom = smoothstep(-.1 - .05 * noise(q * 14.), .01, d - .06 * noise(q * 26.));
  vec4 rime = solid(mix(made(vec3(.4, .66, .88), inks[0] * .8), made(vec3(.86, .95, 1), pale(inks[0], .72)), dark), max(ice * .85, bloom * mix(.55, .3, dark)));
  vec4 edge = solid(made(vec3(.1, .3, .5), inks[0] * .4), smoothstep(-.03, -.01, d) * (1. - dark) * .9);
  return over(solid(c, a), over(edge, rime));
}`) },
  molten: { name: "Molten", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 w = q * 2.5 + vec2(time * .05, 0) + (fbm(q * 2.2 + time * .07) - .5) * 1.1;
  vec2 cell = cells(w);
  float heat = exp(-cell.y * 8.) * (.75 + .25 * sin(time * .8 + cell.x * 20.));
  heat = max(heat, smoothstep(.55, 1.25, level(p) + fbm(q * 3. - vec2(0, time * .15)) * .5));
  heat = max(heat, (1. - smoothstep(.0, .045, d)) * .8);
  vec3 crust = vec3(.12, .07, .07) + .1 * noise(q * 16.) + vec3(.16, .02, 0) * (1. - cell.y);
  vec3 lava = mix(made(vec3(.75, .07, .02), inks[0] * .72), made(vec3(1, .5, .06), inks[1]), smoothstep(.25, .7, heat));
  lava = mix(lava, made(vec3(1, .93, .55), pale(inks[2], .45)), smoothstep(.72, 1.05, heat));
  vec3 c = mix(crust, lava, smoothstep(.16, .5, heat));
  return over(solid(c, a), solid(made(vec3(1, .3, .04), inks[0]), exp(min(d, 0.) * 10.) * .5 * smoothstep(-.42, -.1, d)));
}`) },
  flame: { name: "Flame", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  // Every point looks down for the letter it burns from. How high the fire
  // gets there wanders along the word.
  float fire = 0.;
  for (int i = 0; i < 20; i++) {
    float h = (float(i) + .5) / 20. * .56;
    float x = q.x + (noise(vec2(q.x * 3.2, q.y * 2.6 + time * 1.5)) - .5) * h * 1.5 + (noise(vec2(q.x * 9., q.y * 6. + time * 2.7)) - .5) * h * .55;
    float high = .1 + .52 * pow(noise(vec2(x * 5.5, time * .9)), 1.4) + .12 * noise(vec2(x * 15., time * 2.));
    fire = max(fire, smoothstep(-.075, .01, inside(vec2(x, q.y + h) * em)) * (1. - h / high));
  }
  float lick = fbm(vec2(q.x * 5., q.y * 3.4 + time * 1.8));
  fire = clamp(fire * 1.35 - .34 * lick, 0., 1.);
  vec3 low = made(vec3(.8, .08, .02), inks[0]), mid = made(vec3(1, .45, .04), inks[1]), hot = made(vec3(1, .86, .36), pale(inks[2], .4));
  vec3 c = mix(low, mid, smoothstep(.1, .5, fire));
  c = mix(c, hot, smoothstep(.55, 1., fire));
  float v = level(p) + (lick - .5) * .5;
  vec3 body = mix(mix(mid, hot, .5), pale(hot, .8), smoothstep(-.1, .7, v));
  body = mix(mix(mid, low, .35), body, mix(.4, 1., dark));
  body = mix(body, mid, (1. - smoothstep(0., .05, d)) * .7);
  vec4 edge = solid(low * .34, smoothstep(-.05, -.012, d) * .8);
  return over(over(solid(body, a), edge), solid(c, smoothstep(.03, .3, fire)));
}`) },
  slime: { name: "Slime", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  // Drops run down from the letters, each with its own length and pace.
  float drip = 0., bead = 0., tip = 0.;
  for (int k = -1; k <= 1; k++) {
    float wide = .23, id = floor(q.x / wide) + float(k), seed = hash(id + 2.);
    float middle = (id + .5 + (hash(id + 8.) - .5) * .6) * wide, x = q.x - middle;
    float reach = (.05 + .36 * seed * seed) * (.7 + .3 * sin(time * (.3 + .4 * seed) + seed * 30.));
    float hang = above(vec2(middle, q.y), .5);
    if (hang > 1.) continue;
    float thick = .026 + .016 * seed;
    // Wide where it leaves the letter, thin in the middle and round at the end.
    float side = abs(x) - thick - .075 * exp(-hang * 20.) - .012 * smoothstep(reach - .12, reach, hang);
    float shape = max(side, hang - reach), end = length(vec2(x, hang - reach)) - thick * 1.42;
    float t = clamp(.5 + .5 * (end - shape) / .03, 0., 1.);
    shape = mix(end, shape, t) - .03 * t * (1. - t);
    float here = smoothstep(.007, -.007, shape);
    if (here > drip) { drip = here; bead = x / (thick * 1.42); tip = (hang - reach) / thick; }
  }
  vec2 n = lean(p);
  float goo = noise(q * 2.4 + vec2(time * .12, -time * .22));
  vec3 low = made(vec3(.12, .42, .04), inks[0] * .4), high = made(vec3(.62, 1, .16), mix(inks[0], inks[2], .3) * 1.1);
  vec3 c = mix(low, high, clamp(.42 - n.y * .7 - n.x * .3 + goo * .4, 0., 1.));
  c += pow(clamp(-n.y * .8 - n.x * .5 + .1, 0., 1.), 5.) * .9;
  vec3 e = mix(low, high, clamp(.75 - abs(bead) * .55, 0., 1.)) + smoothstep(.34, .12, length(vec2(bead + .34, (tip + .4) * .5))) * .75;
  float full = max(a, drip);
  return over(solid(mix(e, c, a), full), solid(made(vec3(.3, .9, .1), inks[0]), exp(min(d, 0.) * 12.) * .3 * smoothstep(-.4, -.1, d)));
}`) },
  glitch: { name: "Glitch", source: shader(`
vec4 paint(vec2 p, vec2 q, float a, float d) {
  float row = floor(level(p) * 7. + 20.), step_ = floor(time * .9 + hash(row) * 3.), at = fract(time * .9 + hash(row) * 3.);
  // Some strips slip aside for a moment and glide back.
  float slip = step(.74, hash(vec2(row, step_))) * smoothstep(0., .08, at) * smoothstep(.42, .2, at) * (hash(vec2(step_, row)) - .5) * .34;
  float split = .016 + .01 * sin(time * .7) + abs(slip) * .2 + gaze.x * .012;
  vec2 to = p + vec2(slip * em, 0), by = vec2(split * em, 0);
  vec3 c = vec3(letter(to + by), letter(to), letter(to - by));
  float alpha = max(c.r, max(c.g, c.b));
  c /= max(alpha, .001);
  // Dyed, the strips that stick out have the listener's colors.
  vec3 dyed = clamp(c.r * inks[0] + c.g * inks[1] * .5 + c.b * inks[2], 0., 1.);
  float whole = min(c.r, min(c.g, c.b));
  c = made(mix(1. - c, c, dark), mix(dyed, mix(vec3(.07), vec3(1), dark), whole));
  c *= 1. - .16 * dark * (.5 + .5 * sin(p.y / em * 150. + time * 3.));
  c = mix(c, inks[0], .22 * step(.01, abs(slip)));
  return solid(c, alpha);
}`) },
  cover: { name: "Cover art", source: shader(`
vec3 art(vec2 at) { return texture(cover, abs(fract(at * .5) * 2. - 1.)).rgb; }
vec4 paint(vec2 p, vec2 q, float a, float d) {
  vec2 n = lean(p);
  vec2 at = (p - size * .5) / em * .21 + .5 + vec2(sin(time * .11), cos(time * .09)) * .16 + gaze * .05;
  at += (vec2(fbm(q + time * .05), fbm(q + 7. - time * .06)) - .5) * .16 + n * .03;
  vec3 c = art(at);
  float light = dot(c, vec3(.3, .55, .15));
  c = mix(vec3(light), c, 1.35);
  // Dark covers are lifted on dark pages and light ones lowered on light pages.
  c = dark > .5 ? c * max(1., .5 / max(light, .06)) + max(0., .3 - light) * .7 : c * min(1., .46 / max(light, .06));
  c += (1. - smoothstep(0., .04, d)) * clamp(.3 - n.y, 0., 1.) * .5;
  return solid(c, a);
}`) }
};
export type Effect = keyof typeof effects;
export const isEffect = (value: unknown): value is Effect => typeof value === "string" && Object.hasOwn(effects, value);

type Face = {
  name: string;
  /** Soulgem's own font without one. */
  family?: string;
  /** How wide the letters are. Canvases only know the steps, which that font
   *  has at 125, 100 and 62.5 percent. */
  step: string; width: string; spacing: string;
  /** From the lightest to the heaviest. */
  weights: readonly [number, number];
  /** Some fonts look smaller or larger than others at the same size, and some
   *  reach further up and down. */
  size?: number; line?: number;
};
const own = (name: string, step: string, width: string, spacing: string): Face => ({ name, step, width, spacing, weights: [300, 900] });
const face = (name: string, family: string, weights: Face["weights"], rest: { spacing?: string; size?: number; line?: number } = {}): Face =>
  ({ name, family, step: "normal", width: "100%", spacing: "0em", line: 1.2, weights, ...rest });
/** What a name can be written in. */
export const shapes = {
  wide: own("Wide", "expanded", "125%", "-.045em"), normal: own("Regular", "normal", "100%", "-.03em"), tall: own("Tall", "extra-condensed", "62.5%", "0em"),
  round: face("Round", "Fredoka Variable", [300, 700], { spacing: "-.01em", size: 1.04 }),
  bubble: face("Bubble", "Cherry Bomb One", [400, 400], { line: 1.25 }),
  comic: face("Comic", "Bangers", [400, 400], { spacing: ".02em", size: 1.12, line: 1.15 }),
  loop: face("Loop", "MuseoModerno Variable", [100, 900], { spacing: "-.03em", line: 1.3 }),
  pixel: face("Pixel", "Pixelify Sans Variable", [400, 700], { size: 1.06 }),
  serif: face("Serif", "Playfair Display Variable", [400, 900], { spacing: "-.015em", line: 1.25 }),
  gothic: face("Gothic", "Grenze Gotisch Variable", [100, 900], { size: 1.24, line: 1.15 }),
  tech: face("Tech", "Orbitron Variable", [400, 900], { spacing: "-.01em", size: .88, line: 1.15 }),
  marker: face("Marker", "Permanent Marker", [400, 400], { spacing: "-.01em", line: 1.3 })
} satisfies Record<string, Face> as Record<"wide" | "normal" | "tall" | "round" | "bubble" | "comic" | "loop" | "pixel" | "serif" | "gothic" | "tech" | "marker", Face>;
/** How the letters of a font are set, as styles of the element around them. */
export function setting(shape: Shape, weight?: number) {
  const { family, width, spacing, weights, size, line } = shapes[shape];
  return [
    family && `font-family:"${family}",var(--font)`, `font-stretch:${width}`, `letter-spacing:${spacing}`, size && `font-size:${size}em`, line && `line-height:${line}`,
    weight !== undefined && `font-weight:${Math.max(weights[0], Math.min(weights[1], weight))}`
  ].filter(Boolean).join(";");
}
export type Shape = keyof typeof shapes;
export const isShape = (value: unknown): value is Shape => typeof value === "string" && Object.hasOwn(shapes, value);

/** Room around the letters for flames, drops and glow, in em. */
export const ROOM = .5;

type Line = { text: string; x: number; y: number };
export type Script = { lines: Line[]; em: number; line: number; width: number; height: number; scale: number; font: string; stretch: string; spacing: string; /** How high its capitals are, in em. */ tall: number };

const FAR = 1e20;
/** The squared distance to the nearest marked point along one row or column. */
function pass(grid: Float64Array, offset: number, stride: number, length: number, f: Float64Array, v: Uint16Array, z: Float64Array) {
  v[0] = 0; z[0] = -FAR; z[1] = FAR; f[0] = grid[offset];
  for (let q = 1, k = 0, s = 0; q < length; q++) {
    f[q] = grid[offset + q * stride];
    const square = q * q;
    do {
      const r = v[k];
      s = (f[q] - f[r] + square - r * r) / (q - r) / 2;
    } while (s <= z[k] && --k > -1);
    k++; v[k] = q; z[k] = s; z[k + 1] = FAR;
  }
  for (let q = 0, k = 0; q < length; q++) {
    while (z[k + 1] < q) k++;
    const r = v[k];
    grid[offset + q * stride] = f[r] + (q - r) * (q - r);
  }
}
function spread(grid: Float64Array, width: number, height: number) {
  const most = Math.max(width, height);
  const f = new Float64Array(most), z = new Float64Array(most + 1), v = new Uint16Array(most);
  for (let x = 0; x < width; x++) pass(grid, x, width, height, f, v, z);
  for (let y = 0; y < height; y++) pass(grid, y * width, 1, width, f, v, z);
}

/** Paints the letters and measures the distance to their edges. */
export function carve(script: Script) {
  const press = shared();
  if (!press) return;
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(script.width * script.scale));
  canvas.height = Math.max(1, Math.round(script.height * script.scale));
  const paint = (context: CanvasRenderingContext2D, scale: number) => {
    context.scale(scale, scale);
    context.font = script.font;
    context.fontStretch = script.stretch as CanvasFontStretch;
    context.letterSpacing = script.spacing;
    context.fillStyle = "#fff";
    for (const { text, x, y } of script.lines) context.fillText(text, x, y);
  };
  paint(canvas.getContext("2d")!, script.scale);
  // Distances change slowly, so large words get by with half as many points.
  const share = canvas.width * canvas.height > 420_000 ? .5 : 1;
  const half = document.createElement("canvas");
  const width = half.width = Math.max(1, Math.round(canvas.width * share));
  const height = half.height = Math.max(1, Math.round(canvas.height * share));
  const context = half.getContext("2d", { willReadFrequently: true })!;
  paint(context, script.scale * share);
  const { data } = context.getImageData(0, 0, width, height);
  const outer = new Float64Array(width * height), inner = new Float64Array(width * height);
  for (let i = 0; i < outer.length; i++) {
    const at = data[i * 4 + 3] / 255;
    outer[i] = at === 1 ? 0 : at === 0 ? FAR : Math.max(0, .5 - at) ** 2;
    inner[i] = at === 1 ? FAR : at === 0 ? 0 : Math.max(0, at - .5) ** 2;
  }
  spread(outer, width, height);
  spread(inner, width, height);
  const em = script.em * script.scale * share;
  const depth = new Float32Array(width * height);
  for (let i = 0; i < depth.length; i++) depth[i] = Math.max(-1, Math.min(1, (Math.sqrt(inner[i]) - Math.sqrt(outer[i])) / em));
  // The rounded surface: a flat top that bends down towards the edges.
  let round = depth.map(d => { const t = Math.max(0, Math.min(1, (d + .02) / .13)); return .13 * (1 - (1 - t) ** 2); });
  const reach = Math.max(1, Math.round(em * .018));
  for (let turn = 0; turn < 4; turn++) {
    const next = new Float32Array(round.length);
    const [stride, length, rows, jump] = turn % 2 ? [width, height, width, 1] : [1, width, height, width];
    for (let row = 0; row < rows; row++) {
      let sum = 0;
      const at = (i: number) => round[row * jump + Math.max(0, Math.min(length - 1, i)) * stride];
      for (let i = -reach; i <= reach; i++) sum += at(i);
      for (let i = 0; i < length; i++) { next[row * jump + i * stride] = sum / (reach * 2 + 1); sum += at(i + reach + 1) - at(i - reach); }
    }
    round = next;
  }
  const pairs = new Float32Array(width * height * 2);
  for (let i = 0; i < depth.length; i++) { pairs[i * 2] = depth[i]; pairs[i * 2 + 1] = round[i]; }
  const { gl } = press;
  const mask = press.texture(canvas);
  const field = press.texture({ pairs, width, height });
  return {
    width: canvas.width, height: canvas.height,
    values: {
      mask, field, size: [canvas.width, canvas.height], em: script.em * script.scale,
      first: script.lines[0].y * script.scale, line: script.line * script.scale, count: script.lines.length, tall: script.em * script.tall * script.scale
    },
    alive: () => !gl.isContextLost(),
    destroy() { gl.deleteTexture(mask); gl.deleteTexture(field); }
  };
}
export type Carved = NonNullable<ReturnType<typeof carve>>;
