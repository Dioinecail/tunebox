// The painted worlds behind the recaps. Each one draws with three colors at a
// time and hands over to the next three through a shape of its own.
import { TOOLS } from "./glsl";

const HEAD = `${TOOLS}
uniform float time, aspect, change, bass, grain;
uniform int wipe;
uniform vec2 pan;
uniform vec3 from[3], to[3];
// The short side of the window reaches from -.5 to .5, with up being up.
vec2 room;
float fade(float d) { float w = fwidth(d) + .0006; return smoothstep(w, -w, d); }
float band(float x, float share) { float w = fwidth(x) * 1.5 + .001; return smoothstep(share + w, share - w, abs(fract(x) - .5) * 2.); }
// Words stand in the middle, so patterns step back there.
float quiet(vec2 p) { return smoothstep(.34, 1.02, length(p / room * vec2(.92, 1.))); }
// How far out a place is, with 1 all along the edge of the window.
float outer(vec2 p) { vec2 q = p / room; q *= q; return pow(dot(q, q), .25); }
float dot2(vec2 p) { return dot(p, p); }
float heart(vec2 p) {
  p.x = abs(p.x);
  if (p.y + p.x > 1.) return sqrt(dot2(p - vec2(.25, .75))) - .35355;
  return sqrt(min(dot2(p - vec2(0, 1)), dot2(p - .5 * max(p.x + p.y, 0.)))) * sign(p.x - p.y);
}
float bright(vec3 c) { return dot(c, vec3(.3, .59, .11)); }
`;

const MAIN = `
// Below zero where the next colors have arrived.
float gate(vec2 p, float t) {
  float far = length(room) * 1.04, r = length(p), a = atan(p.y, p.x);
  if (wipe == 1) return r - t * far * 1.6 * (.63 + .37 * abs(cos(a * 2.5 + t * 1.6)));
  if (wipe == 2) return r - t * far * 1.7 * (.6 + .4 * abs(fract(a * 14. / 6.2832) * 2. - 1.));
  if (wipe == 3) return dot(p, vec2(.8, .6)) - mix(-far * 1.12, far * 1.12, t) + .07 * sin(dot(p, vec2(-.6, .8)) * 8. + t * 5.);
  if (wipe == 4) { vec2 q = abs(turn(t * .7) * p); return max(q.x, dot(q, vec2(.5, .866))) - t * far * 1.17; }
  if (wipe == 5) { float run = noise(vec2(p.x * 7., 3.)) * .7 + noise(vec2(p.x * 17., 8.)) * .3; return room.y - p.y - t * (room.y * 2. + .62) + .62 * smoothstep(.1, .85, run); }
  if (wipe == 6) { float s = abs(mod(a + 6.2832, 1.0472) - .5236); return r - t * far * 2.1 * (.5 + .5 * pow(s / .5236, 2.) * (.8 + .2 * cos(r * 26.))); }
  if (wipe == 7) { float s = .001 + t * t * 5.; return heart(p / s + vec2(0, .52)) * s; }
  if (wipe == 8) return r - t * far * 2.3 * (.45 + .55 * pow(abs(fract(a * 5. / 6.2832 + .25 + t * .2) * 2. - 1.), 1.4));
  if (wipe == 9) return dot(p, vec2(.94, .342)) - mix(-far * 1.02, far * 1.02, t);
  return r - t * far;
}
void main() {
  room = vec2(aspect, 1.) * .5 / min(aspect, 1.);
  vec2 p = (uv - .5) * 2. * room;
  vec3 c;
  if (change >= 1.) c = paint(p, to[0], to[1], to[2]);
  else if (wipe == 10) c = mix(paint(p, from[0], from[1], from[2]), paint(p, to[0], to[1], to[2]), smoothstep(0., 1., change));
  else {
    float d = gate(p, change), w = fwidth(d) + .001;
    c = d > w ? paint(p, from[0], from[1], from[2]) : paint(p, to[0], to[1], to[2]);
    if (abs(d) <= w) c = mix(paint(p, from[0], from[1], from[2]), c, smoothstep(w, -w, d));
    // The shape has a colored rim that thins out as it opens.
    c = mix(c, to[1], smoothstep(w, -w, abs(d - .02 * (1. - change)) - .022 * (1. - change)));
  }
  c += (hash(uv * 917. + fract(time)) - .5) * .03 * grain;
  result = vec4(clamp(c, 0., 1.), 1);
}`;

const painted = {
  // Rings on thawing water.
  thaw: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  p += pan * .12;
  vec2 one = p - vec2(room.x * .86, -.4), two = p - vec2(-room.x * .92, .44);
  float r = length(one) + .012 * sin(atan(one.y, one.x) * 7. + time * .5), s = length(two) + .01 * sin(atan(two.y, two.x) * 9. - time * .4);
  float x = r * 6.5 - time * .22, y = s * 8. - time * .18;
  vec3 c = mix(bg, bg * .82 + a * .1, smoothstep(.9, 0., r));
  c = mix(c, a, band(x, .52) * smoothstep(.86, .3, r + .1 * hash(floor(x))));
  c = mix(c, b, band(y, .46) * smoothstep(.72, .22, s));
  return c;
}`,
  // Flowers that open at the edges.
  bloom: `
float flower(vec2 p, float n, float r, float spin) { float t = atan(p.y, p.x) + spin; return fade(length(p) - r * (.56 + .44 * sqrt(abs(cos(t * n * .5))))); }
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  p += pan * .14;
  vec3 c = bg;
  for (int i = 0; i < 7; i++) {
    float k = float(i), side = mod(k, 2.) * 2. - 1., seed = hash(k + 3.);
    vec2 at = vec2(side * room.x * (.72 + .3 * hash(k)), (k / 6. - .5) * room.y * 2.1 + .03 * sin(time * .4 + k));
    float r = (.13 + .17 * seed) * (1. + .05 * sin(time * .7 + k * 2.) + bass * .1), spin = time * .1 * side + k, n = 5. + mod(k, 3.);
    vec2 q = p - at;
    vec3 petal = mod(k, 3.) < 1.5 ? a : b, core = mod(k, 3.) < 1.5 ? b : a;
    c = mix(c, petal, flower(q, n, r, spin));
    c = mix(c, core, flower(q, n, r * .56, spin + .5));
    c = mix(c, bg, fade(length(q) - r * .17));
  }
  return c;
}`,
  // Sun rays that shimmer in the heat.
  heat: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  p += pan * .1;
  vec2 q = p - vec2(-room.x * .78, -room.y * .84);
  float r = length(q), t = atan(q.y, q.x) + .035 * sin(r * 15. - time * 1.3) + .02 * sin(r * 31. - time * 2.);
  float ray = band(t * 4.4 + time * .05, .48);
  vec3 c = mix(bg, mix(bg, a, .85), ray * mix(.2, 1., quiet(p)));
  float sun = .29 + bass * .02;
  c = mix(c, b, fade(r - sun - .012 * sin(atan(q.y, q.x) * 18. + time)));
  c = mix(c, a, fade(r - sun * .72));
  vec2 z = p - vec2(room.x * .9, room.y * .8);
  float w = z.y + .035 * sin(z.x * 12. + time * .9);
  c = mix(c, b, band(w * 11., .4) * smoothstep(.42, .1, length(z)));
  return c;
}`,
  // Hills cut from paper, one behind the other.
  dusk: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float day = smoothstep(.45, .6, bright(bg));
  vec3 c = mix(bg, mix(bg, a, mix(.28, .08, day)), smoothstep(.5, -.4, p.y));
  float sun = length(p + pan * .05 - vec2(room.x * .5, .16));
  c = mix(c, mix(bg, b, .32), fade(sun - .2) * .8);
  for (int i = 0; i < 6; i++) {
    float k = float(i);
    vec2 q = p + pan * (.06 + .05 * k);
    float x = q.x * (1.6 + k * .5) + k * 2.4 + time * (.03 + .014 * k);
    float top = -.285 - k * .043 + .042 * sin(x) + .02 * sin(x * 2.3 + k) - bass * .012 * k;
    float d = p.y - top;
    c *= 1. - mix(.3, .1, day) * smoothstep(.07, 0., d) * step(0., d);
    c = mix(c, mix(mix(bg, a, mix(.9, .2 + .13 * k, day)), b, k / 5. * mix(1., .75, day)), fade(d));
  }
  float high = .4 + .04 * sin(p.x * 3. - time * .07 + pan.x);
  c = mix(c, a, fade(high - p.y));
  c = mix(c, b, fade(high + .05 + .025 * sin(p.x * 5. + time * .1) - p.y));
  return c;
}`,
  // The inside of a gem.
  year: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  vec2 q = turn(time * .014) * (p + pan * .16) * 3.7 + 7., i = floor(q), f = fract(q), id, near; float best = 9., edge = 9.;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 g = vec2(x, y), r = g + .5 + .4 * sin(time * .11 + hash2(i + g) * 6.2832) - f; float d = dot2(r);
    if (d < best) { best = d; near = r; id = i + g; }
  }
  for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
    vec2 g = vec2(x, y), r = g + .5 + .4 * sin(time * .11 + hash2(i + g) * 6.2832) - f;
    if (dot2(r - near) > .0001) edge = min(edge, dot((near + r) * .5, normalize(r - near)));
  }
  // A facet belongs to the frame as a whole, or not at all.
  vec2 middle = (turn(-time * .014) * ((q + near - 7.) / 3.7)) - pan * .16;
  float seed = hash(id + .3), frame = smoothstep(.8, .92, outer(middle) + (seed - .5) * .14);
  float light = .5 + .5 * sin(seed * 20. + time * .5 + dot(near, vec2(1.6, 2.2)));
  vec3 stone = mix(mix(a, b, step(.5, hash(id + 5.))), bg, .1 + .55 * light * light);
  stone += pow(light, 12.) * .35 * (1. + bass);
  vec3 c = mix(bg, bg * .92 + a * .05, light * .6);
  c = mix(c, stone, frame);
  c = mix(c, bg, smoothstep(.88, .66, outer(p)) * .8);
  return mix(c, mix(c, vec3(1), .3), smoothstep(.03, .0, edge) * frame * .7);
}`,
  // A moon, fog and somewhere to get lost.
  spooky: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float day = smoothstep(.3, .5, bright(bg));
  vec2 m = p + pan * .004 - room * vec2(.8, .55);
  float far = length(m);
  vec3 c = mix(bg * mix(1.25, 1.04, day), bg * .72, smoothstep(-.1, .6, p.y));
  c += mix(a, b, .2) * exp(-far * 5.5) * .34 * (1. - day);
  float pits = smoothstep(.42, .7, fbm(m * 9. + 3.));
  vec3 moon = mix(mix(vec3(1, .95, .8), a, .28), mix(a, bg, .45), pits * .55);
  c = mix(c, mix(moon, bg * .16, day), fade(far - .125));
  vec2 s = p * 13. + pan; float star = hash(floor(s));
  c += step(.93, star) * smoothstep(.09, 0., length(fract(s) - .5)) * (.5 + .5 * sin(time * star * 2. + star * 90.)) * (1. - day) * .8;
  for (int i = 0; i < 3; i++) {
    float k = float(i); vec2 q = p + pan * (.08 + k * .07);
    float x = q.x * (2.3 - k * .4) + k * 4.;
    float hill = -.24 - k * .085 + .05 * sin(x) + .03 * sin(x * 2.7 + 1.) + .011 * noise(vec2(q.x * 40., k));
    c = mix(c, mix(bg, vec3(.02, .0, .03), mix(.55 + .2 * k, .1 + .07 * k, day)), fade(p.y - hill));
    float fog = smoothstep(.38, .86, fbm(vec2(q.x * 1.9 + time * (.05 + .03 * k) * (k == 1. ? -1. : 1.), q.y * 4.2 + k * 3. - time * .02)));
    c = mix(c, mix(a, b, k * .5), fog * smoothstep(.02, -.28, p.y) * smoothstep(-.62, -.36, p.y) * mix(.46, .3, day));
  }
  return c;
}`,
  // Snow over the pines.
  holidays: `
float snow(vec2 p, float many, float fall, float seed) {
  p.x += .03 * sin(p.y * 6. + time * .6 + seed);
  p = p * many + vec2(seed, time * fall * many);
  vec2 i = floor(p), f = fract(p) - .5 - (hash2(i + seed) - .5) * .6;
  float size = .05 + .13 * hash(i + seed + 2.);
  return smoothstep(size, size * .45, length(f)) * step(.35, hash(i + seed + 5.));
}
float pines(vec2 p, float wide, float base, float high, float seed) {
  float id = floor(p.x / wide), k = hash(id + seed), x = abs(fract(p.x / wide) - .5 - (k - .5) * .3) * wide;
  float t = (p.y - base) / (high * (.6 + .4 * k));
  return max(x - wide * .46 * (1. - t) * (.62 + .38 * (1. - fract(t * 4.5))), -max(-t, t - 1.) * -1.);
}
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float day = smoothstep(.45, .6, bright(bg));
  vec3 c = mix(bg * 1.12, bg * .84, smoothstep(-.3, .55, p.y));
  float veil = fbm(vec2(p.x * 1.4 + time * .03, time * .05)), ribbon = p.y - .16 - veil * .34;
  c = mix(c, mix(a, b, veil), smoothstep(-.02, .06, ribbon) * smoothstep(.4, .04, ribbon) * (.24 + .12 * sin(p.x * 26. + veil * 20.)) * (1. - day));
  vec3 flake = mix(vec3(1), mix(bg, a, .5), day);
  c = mix(c, flake, snow(p + pan * .06, 15., .035, 3.) * .5);
  c = mix(c, mix(bg, vec3(0), mix(.32, .14, day)), fade(pines(p + pan * .09, .17, -.44, .3, 2.)));
  c = mix(c, mix(bg, vec3(0), mix(.56, .26, day)), fade(pines(p + pan * .15 + .06, .25, -.54, .36, 9.)));
  float drift = -.4 + .03 * sin(p.x * 3. + pan.x) + .015 * sin(p.x * 7.);
  c = mix(c, mix(vec3(.94, .97, 1), a, day * .85 + .06), fade(p.y - drift));
  c = mix(c, flake, snow(p + pan * .15, 8., .06, 7.) * .75);
  c = mix(c, flake, snow(p + pan * .3, 4.2, .1, 13.) * .8 * quiet(p));
  return c;
}`,
  // Hearts on their way up.
  valentine: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  vec3 c = mix(bg, mix(bg, a, .22), smoothstep(.2, .9, length(p / room)));
  for (int i = 0; i < 4; i++) {
    float k = float(i), many = 5.4 - k * 1.05;
    vec2 q = (p + pan * (.05 + k * .06)) * many + vec2(k * 3.7, -time * (.1 + .05 * k));
    q.x += .5 * mod(floor(q.y), 2.);
    vec2 id = floor(q), f = fract(q) - .5; float seed = hash(id + k * 7.);
    if (seed < .42) continue;
    f -= (hash2(id + 2.) - .5) * .3;
    f = turn((seed - .7) * 1.1 + .16 * sin(time * .7 + seed * 40.)) * f;
    float size = (.24 + .22 * seed) * (1. + bass * .12 + .04 * sin(time * 2. + seed * 20.)), d = heart(f / size + vec2(0, .52)) * size;
    float soft = .012 + .09 * abs(k - 1.6) / 2.4;
    vec3 tint = seed > .74 ? b : a;
    c = mix(c, tint, smoothstep(soft, -soft, d) * mix(.12, .92, quiet(p)) * (k > 2.5 ? .55 : 1.));
    c = mix(c, vec3(1), smoothstep(.03, 0., length((f - vec2(-.11, .1) * size * 2.) * vec2(1., 1.5)) - .035 * size) * .5 * quiet(p) * step(k, 2.));
  }
  return c;
}`,
  // Midnight over the city.
  newyear: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float day = smoothstep(.45, .6, bright(bg));
  vec3 c = mix(bg * 1.2, bg * .8, smoothstep(-.4, .5, p.y));
  for (int i = 0; i < 5; i++) {
    float k = float(i), clock = time * .3 + k * .37, turn_ = floor(clock), t = fract(clock);
    vec2 at = vec2((hash(turn_ + k * 9.) - .5) * 1.8 * room.x, .06 + .34 * hash(turn_ * 3. + k)) - pan * .08;
    if (abs(at.x) < room.x * .36) at.x += sign(at.x + .001) * room.x * .4;
    float open = .27 * (1. - exp(-t * 4.5)) * (.7 + .6 * hash(k + turn_));
    vec2 q = p - at; q.y += t * t * .12;
    if (length(q) > open + .09) continue;
    vec3 tint = mix(a, b, step(.5, hash(turn_ + k * 5.)));
    float glow = 0.;
    for (int j = 0; j < 24; j++) {
      float s = float(j), r = open * (mod(s, 2.) < 1. ? 1. : .62), angle = s / 24. * 6.2832 + k;
      vec2 e = q - vec2(cos(angle), sin(angle)) * r;
      glow += .000035 / (dot2(e) + .00002) * (.6 + .4 * sin(time * 9. + s * 3.));
    }
    glow = min(glow, 1.6) * pow(1. - t, 1.5) * smoothstep(0., .04, t);
    c = mix(c, day > .5 ? tint * .8 : tint + .25, clamp(glow, 0., 1.));
  }
  for (int i = 0; i < 2; i++) {
    float k = float(i); vec2 q = p + pan * (.07 + .08 * k);
    float wide = .075 + .035 * k, id = floor(q.x / wide + k * .5), tall = -.45 + .2 * hash(id + k * 40.) - k * .06;
    float tower = fade(p.y - tall);
    vec3 wall = mix(bg, vec3(0), .42 + .3 * k);
    vec2 pane = vec2(fract(q.x / wide + k * .5) * 4., (p.y - tall) * 42.);
    float lit = step(.55, hash(floor(pane) + id * 3.)) * step(.22, fract(pane.x)) * step(.35, fract(pane.y)) * step(pane.y, -1.);
    c = mix(c, mix(wall, a, lit * .75), tower);
  }
  return c;
}`,
  // Lanterns cut from paper, with a string of flags.
  patch: `
void lantern(inout vec3 c, vec2 q, float r, vec3 body, float id) {
  q /= r;
  if (abs(q.x) > 1.4 || abs(q.y) > 1.1) return;
  vec3 deep = body * .3;
  vec2 s = q - vec2(.03, .7);
  c = mix(c, mix(deep, body, .2), fade(max(abs(s.x - s.y * s.y * .9) - .1 + s.y * .1, abs(s.y) - .22) * r));
  for (int i = 4; i >= 0; i--) {
    float k = float((i + 1) / 2) * (i % 2 == 0 ? 1. : -1.);
    vec2 size = vec2(.43 - .03 * abs(k), .66 - .045 * abs(k));
    float d = (length((q - vec2(k * .36, 0)) / size) - 1.) * size.x;
    c = mix(c, mix(body, deep, .09 * abs(k) + .34 * smoothstep(-.17, .02, d) + .16 * smoothstep(.1, -.6, q.y)), fade(d * r));
  }
  vec2 e = vec2(abs(q.x) - .31, q.y - .13);
  float face = max(-.1 - e.y, e.y + 1.5 * abs(e.x) - .18) * .55;
  face = min(face, max(-.1 - q.y, q.y + 1.7 * abs(q.x) + .0) * .5);
  float high = -.2 + .35 * q.x * q.x, low = -.5 + .78 * q.x * q.x, mouth = max(q.y - high, low - q.y) * .7;
  mouth = max(mouth, -max(abs(q.x + .2) - .075, abs(q.y - high) - .1));
  mouth = max(mouth, -max(abs(q.x - .16) - .075, abs(q.y - low) - .1));
  face = min(face, mouth);
  float flame = .86 + .14 * noise(vec2(time * 2.4, id * 9.));
  c = mix(c, deep, fade((face - .035) * r));
  c = mix(c, mix(vec3(1, .62, .16), vec3(1, .95, .62), smoothstep(-.5, .3, q.y)) * flame, fade(face * r));
}
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float day = smoothstep(.36, .55, bright(bg));
  vec2 q = p - vec2(0, -.62);
  vec3 c = mix(bg, mix(bg, a, .16), band(atan(q.x, q.y) * 3.5 + time * .012, .5) * mix(.25, 1., quiet(p)));
  for (int i = 0; i < 2; i++) {
    float k = float(i), x = p.x * (2. + k) + k * 2. + pan.x * (.2 + k * .2);
    float hill = -.355 - k * .055 + .025 * sin(x) + .012 * sin(x * 2.7);
    c *= 1. - .16 * smoothstep(.05, 0., p.y - hill) * step(hill, p.y);
    c = mix(c, mix(bg, day > .5 ? a * .55 : vec3(.03, 0, .04), .34 + .24 * k), fade(p.y - hill));
  }
  float glow = 0.;
  for (int i = 0; i < 6; i++) {
    float k = float(i), side = mod(k, 2.) * 2. - 1., rank = floor(k / 2.);
    float r = .175 - rank * .045 + .012 * hash(k), sway = .012 * sin(time * .5 + k * 2.) + bass * .008;
    vec2 at = vec2(side * room.x * (.88 - rank * .25), -room.y + .095 - rank * .018) + vec2(pan.x * -.004, sway * .4);
    c += vec3(1, .5, .12) * exp(-length(p - at) * 9.) * .3 * (1. - day);
    lantern(c, turn(side * .07 + sway) * (p - at), r, rank == 1. && day < .5 ? mix(a, b, .5) : a, k);
  }
  float u = p.x * 9. + pan.x * .3, id = floor(u), sag = .05 * (1. - pow(abs(fract(p.x * 1.6) * 2. - 1.), 2.)), line = room.y - .012 - sag;
  vec3 flag = mod(id, 3.) < 1. ? a : mod(id, 3.) < 2. ? b : mix(a, bg, .4);
  c = mix(c, flag, fade(max(p.y - line, ((line - p.y) / .075 + abs(fract(u) - .5) * 2.2 - 1.) * .05)));
  return mix(c, mix(b, bg, .2), fade(abs(p.y - line) - .0022));
}`,
  // A worn tape of a door that should be shut.
  tape: `
float door(vec2 p) { vec2 d = abs(p - vec2(0, .01)) - vec2(.105, .29); return max(d.x, d.y); }
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float roll = fract(time * .045) * 1.5 - .75, near = exp(-pow((p.y - roll) * 13., 2.));
  p.x += near * .02 * sin(p.y * 90. + time * 3.) + .0016 * sin(p.y * 40. + time * 1.7);
  float day = smoothstep(.14, .3, bright(bg));
  float floor_ = -.28, seam = p.y - floor_;
  vec3 c = bg * mix(1.12, .8, smoothstep(.1, 1.1, length(p / room)));
  c = mix(c, c * .62, fade(seam));
  // Old wallpaper.
  c *= 1. + .09 * (1. - 2. * step(.5, fract(p.x * 9.))) * step(0., seam);
  vec2 q = p - vec2(room.x * .8, 0) + vec2(pan.x * .003, 0);
  vec3 light = mix(a, bg * .5, day);
  float d = door(q);
  c += light * exp(-max(d, 0.) * 5.) * .4 * (.85 + .15 * noise(vec2(time * .7, 1.)));
  float spill = (floor_ - p.y), beam = abs(q.x + spill * 1.7) - .105 - spill * .55;
  c = mix(c, light, smoothstep(.05, -.05, beam) * step(p.y, floor_) * smoothstep(.45, 0., spill) * .7);
  // Colors sit beside each other on tape that has been played too often.
  float gap = .0045 + near * .012;
  vec3 open = vec3(fade(door(q + vec2(gap, 0))), fade(d), fade(door(q - vec2(gap, 0))));
  c = mix(c, mix(light, vec3(1), .28 * (1. - day)) * (1.05 - .35 * smoothstep(-.3, .3, p.y)), open);
  // Somebody stands there now and then.
  float here = smoothstep(.1, .5, sin(time * .21 + 1.2));
  vec2 man = q - vec2(.012 * sin(time * .3), 0);
  float who = min(length((man - vec2(0, .075)) * vec2(1.15, 1.)) - .034, max(length((man - vec2(0, -.17)) * vec2(1., .42)) - .088, -man.y - .28));
  who = min(who, max(abs(man.x) - .05, abs(man.y + .2) - .085));
  c = mix(c, bg * .1, smoothstep(.006, -.006, who) * here);
  c += near * (.05 + .08 * noise(vec2(p.x * 40. + time * 9., p.y * 120.))) * mix(vec3(1), b, .5);
  c *= .93 + .07 * sin(p.y * 440.);
  return c;
}`,
  // A present, with a tag for the words.
  wrap: `
float tag(vec2 p, vec2 size, float r) { vec2 d = abs(p) - size + r; return length(max(d, 0.)) + min(max(d.x, d.y), 0.) - r; }
float loop_(vec2 p, float side) { p = turn(side * .5) * p; p.x = p.x * side - .062; return length(p * vec2(1., 1.9 - p.x * 5.)) - .062; }
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  vec2 q = p + vec2(pan.x * .1, pan.y * .06);
  float day = smoothstep(.45, .6, bright(bg));
  float slant = dot(q, vec2(.7071)) + time * .006;
  vec3 paper = mix(mix(bg, a, .92), a, .5), other = mix(bg, vec3(0), .12);
  vec3 c = mix(other, paper, band(slant * 6., .5));
  c = mix(c, b, band(slant * 6. + .5, .1));
  // Little stars printed on the stripes.
  vec2 cell = turn(-.7854) * q * 12., f = fract(cell) - .5;
  float star = length(f) * (1. + .5 * cos(atan(f.y, f.x) * 5. + hash(floor(cell)) * 6.));
  c = mix(c, mix(b, vec3(1), .25), smoothstep(.17, .13, star) * step(.55, hash(floor(cell) + 3.)));
  vec3 silk = b;
  float x = p.x - room.x * .62, y = p.y + room.y * .02;
  for (int i = 0; i < 2; i++) {
    float s = i == 0 ? y : x;
    c *= 1. - .3 * smoothstep(.055, .034, abs(s));
    c = mix(c, silk * (.82 + .24 * cos(s * 70.) + .12 * sin(s * 300.)), fade(abs(s) - .034));
  }
  vec2 size = vec2(room.x - mix(.026, .089, smoothstep(.5, .72, room.x)), room.y * .8);
  float d = tag(p, size, .06) + .0065 * cos(p.x * 74.) * cos(p.y * 74.);
  c *= 1. - .42 * smoothstep(.045, -.01, tag(p + vec2(0, .014), size, .06));
  c = mix(c, bg, fade(d));
  c = mix(c, mix(bg, a, .85), fade(abs(d + .03) - .0022));
  // The bow holds a corner of the tag.
  vec2 at = turn(.3) * (p - vec2(-size.x + .025, -size.y + .03)) / 1.25;
  float bow = min(loop_(at, 1.), loop_(at, -1.)), tails = max(abs(abs(at.x) + at.y * .55) - .016, abs(at.y + .075) - .07);
  c *= 1. - .3 * smoothstep(.03, 0., min(bow, tails));
  c = mix(c, silk * .84, fade(tails * 1.25));
  c = mix(c, silk * (.94 + 2.4 * abs(at.y)), fade(bow * 1.25));
  c = mix(c, silk * .7, fade((bow + .026) * 1.25) * .8);
  c = mix(c, silk * 1.08, fade((length(at * vec2(1., 1.15)) - .024) * 1.25));
  return c;
}`,
  // A sweater, stitch by stitch.
  knit: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  p.y += .004 * sin(p.x * 5. + time * .5);
  p += vec2(pan.x * .1, 0);
  const float W = .0125, H = .0108;
  vec2 g = vec2(p.x / W, p.y / H);
  float u = fract(g.x) - .5, col = floor(g.x), rise = g.y - abs(u) * 1.25, row = floor(rise), v = fract(rise);
  // Rows are counted from the nearer edge.
  float from_ = min(floor(room.y / H) - row, row + floor(room.y / H)) - 1.;
  float drift = floor(time * .35), x = col + drift, over = 0.;
  if (from_ == 1. || from_ == 13.) over = 1.;
  if (from_ == 2. || from_ == 12.) over = 2. * mod(x, 2.);
  if (from_ >= 4. && from_ <= 10.) {
    vec2 m = vec2(mod(x, 10.) - 4., from_ - 7.), k = abs(m);
    if (k.x < 4.) over = k.x == k.y || k.x * k.y == 0. ? 1. : k.x + k.y == 3. ? 2. : 0.;
    else over = k.y == 0. ? 2. : 0.;
  }
  vec3 yarn = over > 1.5 ? b : over > .5 ? a : bg;
  if (from_ > 15.) yarn = mix(bg, a, .5 * step(.982, hash(vec2(col, row))) * quiet(p));
  // Two strands lean on each other in every stitch.
  float strand = abs(abs(u) - .25) * 4., fluff = noise(vec2(p.x * 900., p.y * 500.));
  float light = 1. - .26 * strand * strand - .17 * pow(abs(v * 2. - 1.), 3.) + .1 * (fluff - .5) + .05 * sin((rise + u * 3.) * 14.);
  light = mix(mix(.97, light, .5), light, quiet(p));
  return yarn * light * (1.03 - .1 * smoothstep(.5, 1.2, length(p / room)));
}`,
  // Stationery with a stamp and a seal.
  letter: `
float box(vec2 p, vec2 size) { vec2 d = abs(p) - size; return length(max(d, 0.)) + min(max(d.x, d.y), 0.); }
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  vec3 c = bg * (1. + .05 * (fbm(p * 7. + 2.) - .5) + .04 * (noise(p * vec2(300., 40.)) - .5));
  float line = abs(fract((p.y + .5) * 13.) - .5) / 13.;
  c = mix(c, mix(bg, a, .5), fade(line - .0009) * .42);
  // The striped edge of an airmail envelope.
  vec2 far = room - abs(p);
  float edge = min(far.x, far.y), s = fract((p.x + p.y) * 7. + pan.x * .3 + time * .015);
  vec3 stripe = s < .3 ? a : s > .5 && s < .8 ? b : mix(bg, vec3(1), .3);
  c = mix(c, stripe, fade(edge - .024));
  // A stamp and the marks across it.
  vec2 q = turn(-.13) * (p - room * vec2(.82, .52));
  float holes = .0045 * cos(q.x * 190.) * cos(q.y * 190.), stamp = box(q, vec2(.085, .105)) + holes;
  c *= 1. - .22 * smoothstep(.03, 0., box(q + vec2(.004, .01), vec2(.085, .105)));
  c = mix(c, mix(bg, vec3(1), .72), fade(stamp));
  c = mix(c, a, fade(box(q, vec2(.066, .086))));
  c = mix(c, mix(bg, vec3(1), .5), fade(heart((q + vec2(0, .052)) / .098) * .098));
  vec2 m = p - room * vec2(.82, .52) + vec2(.12, .05);
  float marks = min(abs(length(m) - .07), abs(length(m) - .053)), wave = abs(fract((m.y + .006 * sin(m.x * 55.)) * 38.) - .5) / 38.;
  if (m.x < -.075 && m.x > -.17 && abs(m.y) < .052) marks = min(marks, wave);
  c = mix(c, mix(a, vec3(.1, .02, .06), .45), fade(marks - .0016) * .42);
  // Sealing wax with a heart pressed into it.
  vec2 w = p - room * vec2(-.86, -.74) - vec2(pan.x * -.003, 0);
  float t = atan(w.y, w.x), r = .098 + .008 * sin(t * 5. + 1.) + .005 * sin(t * 9.), wax = length(w) - r;
  float press = heart((w + vec2(0, .052)) / .1) * .1;
  float tilt = dot(normalize(w + 1e-4), vec2(-.55, .83));
  vec3 red = mix(a, vec3(.45, .0, .08), .35);
  c *= 1. - .3 * smoothstep(.04, 0., length(w + vec2(-.004, .012)) - r);
  vec3 seal = red * (1. + .5 * tilt * (smoothstep(-.026, -.004, wax) - smoothstep(-.03, -.016, length(w) - .082) * step(length(w), .082)));
  seal *= 1. - .3 * smoothstep(.004, -.004, press);
  seal += .3 * smoothstep(.006, 0., abs(press)) * max(0., -tilt);
  return mix(c, seal, fade(wax));
}`,
  // Neon tubes bent into hearts.
  neon: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  p += vec2(pan.x * .004, 0);
  vec3 c = bg * (1.1 - .5 * smoothstep(.2, 1.3, length(p / room)));
  float low = -.27, y = low - p.y;
  if (y > 0.) {
    // A floor of light, far into the distance.
    float z = .06 / (y + .012), x = p.x * z * 5. + pan.x * .5, run = z * 2.2 + time * .22;
    float w = fwidth(run) + .001, cut = abs(fract(run) - .5) - .5, side = abs(fract(x) - .5) - .5;
    float lines = smoothstep(w * 2., 0., -cut) + smoothstep(fwidth(x) * 2., 0., -side);
    c = mix(c, mix(bg, b, .85), clamp(lines, 0., 1.) * smoothstep(0., .1, y) * .8);
    c += a * .16 * exp(-y * 9.);
  }
  for (int i = 0; i < 6; i++) {
    float k = fract((float(i) + time * .11) / 6.), s = .34 * exp(k * 2.5);
    float d = abs(heart((p - vec2(0, -.04)) / s + vec2(0, .52)) * s), on = smoothstep(.3, .62, k) * (.82 + bass * .5);
    float w = .002 + .0045 * s;
    vec3 tube = mod(float(i), 2.) < 1. ? a : b;
    c += tube * (.012 * s / (d + .012 * s)) * .85 * on * on;
    c = mix(c, mix(tube, vec3(1), .5), smoothstep(w, w * .35, d) * on);
  }
  return c;
}`,
  // A ballroom of the twenties.
  deco: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float day = smoothstep(.45, .6, bright(bg));
  vec3 c = bg, gold = a * (1. + .3 * sin(p.x * 5. + p.y * 7. + time * .4) * (1. - day));
  // Rays rise from below and leave the middle to the words.
  vec2 q = p - vec2(0, -room.y - .1);
  float t = atan(q.x, q.y), ray = min(abs(fract(t * 7.64 + .5) - .5) / 7.64 * length(q), 9.);
  c = mix(c, gold, fade(ray - .0014) * mix(.08, .8, smoothstep(.55, 1.05, outer(p))));
  float beam = band(t * 1.91 + .25, .5);
  c = mix(c, mix(bg, a, .2), beam * .5 * smoothstep(.2, .9, outer(p)));
  // Fans, one over the other.
  vec2 g = (p + vec2(pan.x * .05, 0)) / .19; float frame = 0.; vec3 fan = bg;
  for (int i = 0; i < 6; i++) {
    float row = ceil((g.y - .5) / .25) + float(i), odd = mod(row, 2.) * .5;
    vec2 at = vec2(floor(g.x + odd) + .5 - odd, row * .25);
    float l = length(g - at);
    if (l > .5) continue;
    vec2 middle = at * .19;
    frame = step(.0, .035 - (min(room.x - abs(middle.x), room.y + middle.y)));
    float ring = abs(fract(l * 8.) - .5) * 2.;
    fan = mix(mix(bg, vec3(0), day > .5 ? .0 : .35), gold, smoothstep(.5, .3, ring) * .95);
    if (l < .13) fan = b;
    break;
  }
  c = mix(c, fan, frame);
  for (int i = 0; i < 2; i++) {
    float k = float(i); vec2 z = p * (9. + k * 5.) + vec2(k * 3.3 + pan.x * (.2 + k * .2), -time * (.32 + k * .12));
    vec2 id = floor(z), f = fract(z) - .5; float seed = hash(id + k * 9.);
    f.x -= (seed - .5) * .5 + .06 * sin(time + seed * 30.);
    float r = .07 + .12 * hash(id + 4.), l = length(f);
    c = mix(c, mix(gold, vec3(1), .3), step(.6, seed) * (smoothstep(.045, 0., abs(l - r)) * .75 + smoothstep(.05, .01, length(f - vec2(-.35, .35) * r))) * smoothstep(.6, 1., outer(p)));
  }
  return c;
}`,
  // Light from a mirror ball, all over the room.
  disco: `
vec3 paint(vec2 p, vec3 bg, vec3 a, vec3 b) {
  float day = smoothstep(.4, .55, bright(bg));
  vec2 ball = vec2(room.x * .8, .235), q = p - ball;
  float r = length(q), t = atan(q.y, q.x);
  vec3 c = bg * mix(1.12, .82, smoothstep(.1, 1.4, r));
  for (int i = 0; i < 4; i++) {
    float k = float(i), angle = -2.5 + k * .62 + .22 * sin(time * .23 + k * 2.), off = abs(mod(t - angle + 3.1416, 6.2832) - 3.1416);
    c = mix(c, i % 2 == 0 ? a : b, smoothstep(.13, .02, off) * smoothstep(1.6, .15, r) * mix(.3, .24, day));
  }
  // Spots wander over the walls as the ball turns.
  vec2 g = vec2(t * 5.093 + time * .16, log(r + .02) * 5.2), id = floor(g), f = fract(g) - .5;
  float seed = hash(vec2(mod(id.x, 32.), id.y)), lit = step(.42, seed) * (.55 + .45 * sin(time * .8 + seed * 40.));
  vec3 spot = seed > .8 ? a : seed > .62 ? b : mix(vec3(1), bg, day * .3);
  c = mix(c, spot, smoothstep(.27, .16, length(f * vec2(1., 1.25))) * lit * mix(.1, .74, quiet(p)) * smoothstep(.16, .3, r));
  // The dance floor.
  float y = -.345 - p.y + pan.y * .003;
  if (y > 0.) {
    float z = .1 / (y + .045); vec2 tile = vec2(p.x * z * 3.4 + pan.x * .4, z * 4.2), k = floor(tile), e = abs(fract(tile) - .5);
    float glow = .5 + .5 * sin(time * (.5 + hash(k)) + hash(k + 2.) * 30.);
    vec3 pane = mix(mix(bg, vec3(0), .35), hash(k + 5.) > .5 ? a : b, glow * glow * .85 + bass * .1);
    vec2 w = fwidth(tile);
    pane = mix(pane, mix(bg, vec3(0), .6), max(smoothstep(.46 - w.x, .48, e.x), smoothstep(.45 - w.y, .48, e.y)));
    c = mix(c, pane, smoothstep(0., .012, y));
  }
  float R = .115;
  c += mix(a, vec3(1), .5) * exp(-max(r - R, 0.) * 13.) * .28 * (1. - day);
  c = mix(c, mix(bg, vec3(1), .5), fade(max(abs(q.x) - .0016, -q.y)));
  if (r < R) {
    vec3 n = vec3(q / R, sqrt(max(0., 1. - r * r / R / R)));
    vec2 m = vec2(atan(n.x, n.z) * 5.4 + time * .32, asin(n.y) * 6.2), k = floor(m), e = abs(fract(m) - .5);
    float flash = hash(vec2(mod(k.x, 34.), k.y)), shine = pow(.5 + .5 * sin(flash * 40. + time * .9), 3.);
    vec3 glass = mix(mix(bg, vec3(.12, .12, .2), .5), flash > .6 ? a : flash > .3 ? b : vec3(1), .25 + .6 * shine);
    glass = mix(glass, vec3(1), smoothstep(.8, 1., shine) * .8) * (.62 + .5 * dot(n, vec3(-.4, .6, .6)));
    glass *= 1. - .6 * max(smoothstep(.42, .48, e.x), smoothstep(.42, .48, e.y));
    c = mix(c, glass, fade(r - R));
  }
  return c;
}`
};

export type Backdrop = keyof typeof painted;
export const backdrops = Object.fromEntries(Object.entries(painted).map(([id, body]) => [id, HEAD + body + MAIN])) as Record<Backdrop, string>;
/** How one page opens into the next. The numbers are the ones in gate(). */
export const wipes = { circle: 0, flower: 1, burst: 2, wave: 3, gem: 4, drip: 5, snow: 6, heart: 7, star: 8, slash: 9, fade: 10 };
export type Wipe = keyof typeof wipes;
