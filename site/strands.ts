// Riff for the page. The app strokes its strands one after the other, which is a
// lot of work next to a page that scrolls. Here the graphics card draws them. They
// move by the app's own code and are layered the same way.
import { measure } from "../src/lib/canvas";
import type { Painter } from "../src/lib/painters";
import { down, motion, PIECES, THICK } from "../src/lib/riff";
import type { music } from "./sound";

const COVER = `#version 300 es
out vec2 uv;
void main() { uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(uv * 2. - 1., 0, 1); }`;
// Every piece is a box around two points, with room for the thickest layer.
const PIECE = `#version 300 es
layout(location = 0) in vec2 from; layout(location = 1) in vec2 to;
uniform vec2 size; uniform float reach;
flat out vec2 a, b; out vec2 p;
void main() {
  vec2 along = to - from; along = length(along) > .001 ? normalize(along) : vec2(0, 1);
  vec2 side = vec2(-along.y, along.x), corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.;
  p = (corner.x < 0. ? from - along * reach : to + along * reach) + side * corner.y * reach;
  a = from; b = to;
  gl_Position = vec4(vec2(p.x, size.y - p.y) / size * 2. - 1., 0, 1);
}`;
// How near the strand is, from 0 at the edge of the box to 1 on the strand.
const NEAR = `#version 300 es
precision highp float;
flat in vec2 a, b; in vec2 p; out vec4 result; uniform float reach; uniform vec4 channel;
void main() {
  vec2 d = b - a; float t = clamp(dot(p - a, d) / max(dot(d, d), 1e-4), 0., 1.);
  result = channel * max(0., 1. - distance(p, a + d * t) / reach);
}`;
// Strands of one color add up in the glow, so they come from two pictures.
const LIGHT = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result; uniform sampler2D one, two; uniform vec3 tones[3]; uniform float reach, line;
void main() {
  vec3 lit = clamp(line * .75 - (1. - texture(one, uv).rgb) * reach + .5, 0., 1.) + clamp(line * .75 - (1. - texture(two, uv).rgb) * reach + .5, 0., 1.);
  lit *= .8;
  result = vec4(tones[0] * lit.r + tones[1] * lit.g + tones[2] * lit.b, lit.r + lit.g + lit.b);
}`;
const BLUR = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result; uniform sampler2D one; uniform vec2 way; uniform float sigma;
void main() {
  vec4 sum = texture(one, uv); float whole = 1.;
  int last = int(ceil(sigma * 2.6));
  for (int i = 1; i <= last; i++) {
    float weight = exp(-float(i * i) / (2. * sigma * sigma)); vec2 step = way * float(i);
    sum += (texture(one, uv + step) + texture(one, uv - step)) * weight; whole += 2. * weight;
  }
  result = sum / whole;
}`;
const SHOW = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result;
uniform sampler2D one, two, haze; uniform vec3 tones[3]; uniform float reach, line, strength;
vec3 off;
vec3 cover(float size) { return clamp(line * size * .5 - off + .5, 0., 1.); }
void main() {
  vec4 c = min(texture(two, uv) * .8 + texture(haze, uv), 1.) * strength;
  off = (1. - texture(one, uv).rgb) * reach;
  vec3 wide = cover(2.3) * .16 + cover(1.6) * .3;
  c = min(c + vec4(tones[0] * wide.r + tones[1] * wide.g + tones[2] * wide.b, wide.r + wide.g + wide.b), 1.);
  vec3 solid = cover(1.);
  for (int i = 0; i < 3; i++) c = c * (1. - solid[i]) + vec4(tones[i], 1) * solid[i];
  // The middle is almost white, as if it burned.
  vec3 hot = 1. - (1. - cover(.72) * .18) * (1. - cover(.46) * .22) * (1. - cover(.24) * .3);
  for (int i = 0; i < 3; i++) c = c * (1. - hot[i]) + hot[i];
  // Fine grain, or the haze would show steps.
  float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - .5;
  result = clamp(c + grain / 255. * step(.002, c.a), 0., 1.);
}`;

type Picture = { texture: WebGLTexture; buffer: WebGLFramebuffer; width: number; height: number };
/** The glow is soft, so it is worked out this many times smaller. */
const SHRINK = 8;
const COUNT = 6;

export function paintStrands(canvas: HTMLCanvasElement, sound: typeof music): Painter {
  const gl = canvas.getContext("webgl2", { alpha: true, antialias: false, depth: false })!;
  if (!gl) throw new Error("WebGL is unavailable");
  const fine = !!gl.getExtension("EXT_color_buffer_float") || !!gl.getExtension("EXT_color_buffer_half_float");
  const link = (vertex: string, fragment: string) => {
    const program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "Program failed");
    const places = new Map<string, WebGLUniformLocation | null>();
    return (values: Record<string, number | number[]>, pictures: Record<string, Picture> = {}) => {
      gl.useProgram(program);
      const place = (key: string) => { if (!places.has(key)) places.set(key, gl.getUniformLocation(program, key)); return places.get(key)!; };
      for (const [key, value] of Object.entries(values)) {
        if (typeof value === "number") gl.uniform1f(place(key), value);
        else if (value.length === 2) gl.uniform2fv(place(key), value);
        else if (value.length === 4) gl.uniform4fv(place(key), value);
        else gl.uniform3fv(place(key), value);
      }
      Object.entries(pictures).forEach(([key, { texture }], i) => {
        gl.activeTexture(gl.TEXTURE0 + i);
        gl.bindTexture(gl.TEXTURE_2D, texture);
        gl.uniform1i(place(key), i);
      });
    };
  };
  const [near, light, blur, show] = [link(PIECE, NEAR), link(COVER, LIGHT), link(COVER, BLUR), link(COVER, SHOW)];

  const points = new Float32Array(COUNT * (PIECES + 1) * 2);
  const buffer = gl.createBuffer(), pieces = gl.createVertexArray(), empty = gl.createVertexArray();
  gl.bindVertexArray(pieces);
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  gl.bufferData(gl.ARRAY_BUFFER, points.byteLength, gl.DYNAMIC_DRAW);
  for (const i of [0, 1]) { gl.enableVertexAttribArray(i); gl.vertexAttribDivisor(i, 1); }

  const picture = (width: number, height: number, soft: boolean): Picture => {
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    if (soft && fine) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, width, height, 0, gl.RGBA, gl.HALF_FLOAT, null);
    else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    for (const [key, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, key, value);
    const target = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    return { texture, buffer: target, width, height };
  };
  let kept: Picture[] = [];
  function resize(width: number, height: number) {
    if (kept.length && canvas.width === width && canvas.height === height) return;
    canvas.width = width;
    canvas.height = height;
    for (const { texture, buffer: target } of kept) { gl.deleteTexture(texture); gl.deleteFramebuffer(target); }
    const [w, h] = [Math.ceil(width / SHRINK), Math.ceil(height / SHRINK)];
    kept = [picture(width, height, false), ...Array.from({ length: 6 }, (_, i) => picture(w, h, i > 1))];
  }
  const into = (to?: Picture) => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, to?.buffer ?? null);
    gl.viewport(0, 0, to?.width ?? canvas.width, to?.height ?? canvas.height);
  };
  const fill = (to?: Picture) => { into(to); gl.bindVertexArray(empty); gl.drawArrays(gl.TRIANGLES, 0, 3); };
  /** Draws some of the strands, each into the channel of its color. */
  function trace(to: Picture, from: number, until: number, reach: number) {
    into(to);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.BLEND);
    gl.blendEquation(gl.MAX);
    gl.bindVertexArray(pieces);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    for (let s = from; s < until; s++) {
      near({ size: [canvas.width, canvas.height], reach, channel: [0, 1, 2, 3].map(i => i === s % 3 ? 1 : 0) });
      const start = s * (PIECES + 1) * 8;
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, start);
      gl.vertexAttribPointer(1, 2, gl.FLOAT, false, 8, start + 8);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, PIECES);
    }
    gl.disable(gl.BLEND);
  }

  const move = motion();
  return {
    draw({ now, dt, live, ink }) {
      const { width, height, scale } = measure(canvas);
      resize(width, height);
      const levels = sound.sample(now);
      const { strands, lit } = move({ width, height, dt, live, levels, raw: sound.raw, wave: sound.wave, strip: false });
      strands.forEach(({ across }, s) => {
        for (let i = 0, at = s * (PIECES + 1) * 2; i <= PIECES; i++) { points[at++] = across[i]; points[at++] = down(i) * height; }
      });
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, points);

      const line = THICK * scale, tones = ink.bytes.flatMap(tone => tone.map(value => value / 255));
      const [sharp, few, rest, raw, passing, close, haze] = kept;
      // Room for the thickest layer and its soft edge. The small picture needs more.
      const reach = line * 1.15 + 1, spread = line * .75 + SHRINK * 1.5;
      trace(sharp, 0, COUNT, reach);
      trace(few, 0, 3, spread);
      trace(rest, 3, COUNT, spread);
      light({ tones, reach: spread / SHRINK, line: line / SHRINK }, { one: few, two: rest });
      fill(raw);
      for (const [size, to] of [[1.7, close], [6.5, haze]] as const) {
        const sigma = line * size / SHRINK;
        blur({ way: [1 / raw.width, 0], sigma }, { one: raw });
        fill(passing);
        blur({ way: [0, 1 / raw.height], sigma }, { one: passing });
        fill(to);
      }
      show({ tones, reach, line, strength: Math.min(1, .6 + .55 * lit) }, { one: sharp, two: close, haze });
      fill();
      return live * ink.shine;
    },
    destroy: () => { gl.getExtension("WEBGL_lose_context")?.loseContext(); }
  };
}
