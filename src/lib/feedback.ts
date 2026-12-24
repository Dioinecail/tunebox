import type { RGB } from "./palette";

/** How the last picture moves before it is drawn again. Rates are per second. */
export type Warp = {
  /** The point everything turns and grows around, in the pen's coordinates. */
  x: number; y: number;
  zoom: number; spin: number;
  /** Extra turning that is strongest near the middle. */
  swirl: number;
  driftX: number; driftY: number;
  /** Strength and fineness of the turbulence. */
  flow: number; grain: number;
  /** Rings that push in and out. */
  ripple: number;
  /** Size of the squares the picture is cut into, or 0. */
  tile: number; seed: number;
  /** How fast each layer fades. */
  smoke: number; first: number; second: number;
  /** Keeps edges sharp that would blur away. */
  crisp: number;
  /** Width and height of a dark ellipse in the middle, or 0. */
  holeX: number; holeY: number;
};
export const calm: Warp = {
  x: 0, y: 0, zoom: 0, spin: 0, swirl: 0, driftX: 0, driftY: 0, flow: 0, grain: 1.5, ripple: 0, tile: 0, seed: 0,
  smoke: .5, first: .7, second: .7, crisp: 0, holeX: 0, holeY: 0
};
/** Colors for the smoke from faint to dense, then the two line layers. */
export type Paint = { ramp: RGB[]; first: RGB; second: RGB; gain: number; bands: number };

const MOST = 5000;
const SIZE = 7;

/** Collects this frame's shapes. The view is 2 high, centred on 0, and wider than that by its aspect. */
export class Pen {
  data = new Float32Array(MOST * 6 * SIZE);
  count = 0;
  private value = [0, 0, 0];
  /** Pick the smoke (0) or one of the line layers (1, 2), and how bright to draw. */
  ink(layer: 0 | 1 | 2, value: number) {
    this.value = [0, 0, 0];
    this.value[layer] = value;
    return this;
  }
  private quad(corners: number[]) {
    if (this.count >= MOST) return;
    const [r, g, b] = this.value;
    let at = this.count++ * 6 * SIZE;
    for (const i of [0, 1, 2, 2, 1, 3]) {
      this.data.set([corners[i * 4], corners[i * 4 + 1], corners[i * 4 + 2], corners[i * 4 + 3], r, g, b], at);
      at += SIZE;
    }
  }
  line(x1: number, y1: number, x2: number, y2: number, width: number) {
    const length = Math.hypot(x2 - x1, y2 - y1) || 1e-5;
    const nx = -(y2 - y1) / length * width;
    const ny = (x2 - x1) / length * width;
    // A little longer than asked, so joints don't show.
    const ex = (x2 - x1) / length * width * .4;
    const ey = (y2 - y1) / length * width * .4;
    this.quad([x1 + nx - ex, y1 + ny - ey, 0, 1, x1 - nx - ex, y1 - ny - ey, 0, -1, x2 + nx + ex, y2 + ny + ey, 0, 1, x2 - nx + ex, y2 - ny + ey, 0, -1]);
  }
  dot(x: number, y: number, radius: number, tall = radius) {
    this.quad([x - radius, y - tall, -1, -1, x + radius, y - tall, 1, -1, x - radius, y + tall, -1, 1, x + radius, y + tall, 1, 1]);
  }
  curve(count: number, at: (i: number) => [number, number], width: number, close = false) {
    let [x, y] = at(0);
    const start = [x, y];
    for (let i = 1; i < count; i++) {
      const [nx, ny] = at(i);
      this.line(x, y, nx, ny, width);
      [x, y] = [nx, ny];
    }
    if (close) this.line(x, y, start[0], start[1], width);
  }
}

const COVER = `#version 300 es
out vec2 uv;
void main() {
  uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(uv * 2. - 1., 0, 1);
}`;
const MOVE = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result;
uniform sampler2D past;
uniform float aspect, high, dt, time, zoom, spin, swirl, flow, grain, ripple, tile, seed, crisp;
uniform vec2 pivot, drift, hole; uniform vec3 fade;
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + 1.), f.x), f.y);
}
float field(vec2 p) { return noise(p + vec2(time * .11, -time * .07)) + .5 * noise(p * 2.1 - vec2(time * .16, time * .05)) + .25 * noise(p * 4.3 + time * .2); }
void main() {
  vec2 p = (uv * 2. - 1.) * vec2(aspect, high);
  vec2 d = p - pivot;
  float r = length(d);
  float turn = -(spin + swirl / (.3 + r)) * dt;
  vec2 q = pivot + mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * d * exp(-zoom * dt);
  q += d / (r + 1e-3) * sin(r * 13. - time * 4.) * ripple * dt - drift * dt;
  // Turbulence that never piles up: the noise slopes, turned by a quarter.
  if (flow > .001) {
    vec2 at = p * grain + 7.; float e = .06;
    vec2 slope = vec2(field(at + vec2(e, 0)) - field(at - vec2(e, 0)), field(at + vec2(0, e)) - field(at - vec2(0, e))) / (2. * e);
    q += vec2(slope.y, -slope.x) * flow * dt;
  }
  // Some squares grow from their own middle, some look into a neighbour.
  if (tile > .001) {
    vec2 cell = floor(p / tile + .5); float luck = hash(cell * .37 + seed);
    vec2 middle = cell * tile;
    if (luck < .34) q = middle + (p - middle) * exp(-(1.1 + luck * 3.) * dt);
    else if (luck < .5) q = middle + (p - middle) * vec2(exp(-2.4 * dt), 1);
    else if (luck < .6) q = middle + vec2(-(p - middle).x, (p - middle).y) + vec2(tile, 0) * sign(hash(cell + seed) - .5);
  }
  vec2 from = q / vec2(aspect, high) * .5 + .5;
  vec3 v = texture(past, from).rgb;
  if (crisp > .001) {
    vec2 px = 1. / vec2(textureSize(past, 0));
    vec3 near = (texture(past, from + vec2(px.x, 0)).rgb + texture(past, from - vec2(px.x, 0)).rgb + texture(past, from + vec2(0, px.y)).rgb + texture(past, from - vec2(0, px.y)).rgb) * .25;
    v = clamp(v + (v - near) * crisp, 0., 4.);
  }
  v = max(v * exp(-fade * dt) - .012 * dt, 0.);
  if (hole.x > .001) v *= smoothstep(.93, 1.02, length(p / hole));
  result = vec4(v, 1);
}`;
const STROKE = `#version 300 es
layout(location = 0) in vec2 at; layout(location = 1) in vec2 spot; layout(location = 2) in vec3 ink;
uniform float aspect, high; out vec2 inside; out vec3 value;
void main() { inside = spot; value = ink; gl_Position = vec4(at / vec2(aspect, high), 0, 1); }`;
const FILL = `#version 300 es
precision highp float;
in vec2 inside; in vec3 value; out vec4 result;
void main() { float d = min(1., dot(inside, inside)); result = vec4(value * (1. - d) * (1. - d * .4), 1); }`;
const SHOW = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result;
uniform sampler2D field; uniform vec3 ramp[5]; uniform vec3 first, second; uniform float gain, bands, time, solid;
vec3 tone(float v) { v = clamp(v, 0., 1.) * 4.; int i = min(int(v), 3); return mix(ramp[i], ramp[i + 1], smoothstep(0., 1., v - float(i))); }
void main() {
  vec3 v = 1. - exp(-texture(field, uv).rgb * vec3(gain, 2.2, 2.2));
  float s = v.r;
  if (bands > 0.) s = mix(s, abs(fract(s * bands + time * .06) * 2. - 1.), smoothstep(.03, .2, s));
  vec3 c = mix(mix(tone(s), first, v.g), second, v.b);
  float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  c = clamp(c + (grain - .5) / 180., 0., 1.);
  // Behind the player only what glows is drawn, over the panel's own color.
  float cover = max(solid, smoothstep(.02, .7, max(v.r, max(v.g, v.b))));
  result = vec4(c * cover, cover);
}`;

type Target = { texture: WebGLTexture; buffer: WebGLFramebuffer };

/** Draws shapes into a picture that keeps moving, and colors it by brightness. */
export class Feedback {
  readonly pen = new Pen();
  private gl: WebGL2RenderingContext;
  private programs: Record<"move" | "stroke" | "show", WebGLProgram>;
  private places = new Map<string, WebGLUniformLocation | null>();
  private pictures?: [Target, Target];
  private buffer: WebGLBuffer;
  private shapes: WebGLVertexArrayObject;
  private empty: WebGLVertexArrayObject;
  private width = 0;
  private height = 0;
  aspect = 1;
  high = 1;

  /** `rows` is the height of the picture that moves. Fewer rows look softer. */
  constructor(private canvas: HTMLCanvasElement, private rows: number, private strip: boolean) {
    const gl = canvas.getContext("webgl2", { alpha: true, antialias: false, depth: false, powerPreference: "low-power" });
    if (!gl?.getExtension("EXT_color_buffer_float") && !gl?.getExtension("EXT_color_buffer_half_float")) throw new Error("Floating point rendering is unavailable");
    this.gl = gl;
    this.programs = { move: this.link(COVER, MOVE), stroke: this.link(STROKE, FILL), show: this.link(COVER, SHOW) };
    this.empty = gl.createVertexArray();
    this.shapes = gl.createVertexArray();
    this.buffer = gl.createBuffer();
    gl.bindVertexArray(this.shapes);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, this.pen.data.byteLength, gl.DYNAMIC_DRAW);
    [[2, 0], [2, 8], [3, 16]].forEach(([size, offset], i) => {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, size, gl.FLOAT, false, SIZE * 4, offset);
    });
    this.resize();
  }

  private link(vertex: string, fragment: string) {
    const gl = this.gl;
    const program = gl.createProgram();
    for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "Shader failed");
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? "Program failed");
    return program;
  }

  resize() {
    const { gl, canvas } = this;
    const scale = Math.min(devicePixelRatio, 1.5);
    const width = Math.max(1, Math.round(canvas.clientWidth * scale));
    const height = Math.max(1, Math.round(canvas.clientHeight * scale));
    if (this.pictures && canvas.width === width && canvas.height === height) return;
    canvas.width = width;
    canvas.height = height;
    const shape = width / height;
    // The player is far too flat to show the whole scene. Show its middle, stretched a little.
    this.high = this.strip ? .5 : Math.min(1, Math.max(.62, 1.5 / shape));
    this.aspect = this.strip ? Math.min(2.4, shape * .5) : shape * this.high;
    this.release();
    this.height = Math.min(height, this.rows);
    this.width = Math.min(1600, Math.max(8, Math.round(this.height * shape)));
    this.pictures = [this.target(), this.target()];
  }

  private target(): Target {
    const gl = this.gl;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, this.width, this.height, 0, gl.RGBA, gl.HALF_FLOAT, null);
    for (const [key, value] of [
      [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR],
      [gl.TEXTURE_WRAP_S, gl.MIRRORED_REPEAT], [gl.TEXTURE_WRAP_T, gl.MIRRORED_REPEAT]
    ]) gl.texParameteri(gl.TEXTURE_2D, key, value);
    const buffer = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, buffer);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    gl.clearColor(0, 0, 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    return { texture, buffer };
  }
  private release() {
    for (const { texture, buffer } of this.pictures ?? []) {
      this.gl.deleteTexture(texture);
      this.gl.deleteFramebuffer(buffer);
    }
  }

  private use(name: keyof Feedback["programs"], values: Record<string, number | number[]>) {
    const gl = this.gl;
    const program = this.programs[name];
    gl.useProgram(program);
    for (const [key, value] of Object.entries(values)) {
      const id = name + key;
      if (!this.places.has(id)) this.places.set(id, gl.getUniformLocation(program, key));
      const place = this.places.get(id)!;
      if (typeof value === "number") gl.uniform1f(place, value);
      else if (value.length === 2) gl.uniform2fv(place, value);
      else gl.uniform3fv(place, value);
    }
  }

  step(dt: number, time: number, warp: Warp) {
    const { gl, pen, aspect, high } = this;
    const [from, to] = this.pictures!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, to.buffer);
    gl.viewport(0, 0, this.width, this.height);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, from.texture);
    gl.bindVertexArray(this.empty);
    this.use("move", {
      aspect, high, dt, time, zoom: warp.zoom, spin: warp.spin, swirl: warp.swirl, flow: warp.flow, grain: warp.grain, ripple: warp.ripple,
      tile: warp.tile, seed: warp.seed, crisp: warp.crisp, pivot: [warp.x, warp.y], drift: [warp.driftX, warp.driftY],
      hole: [warp.holeX, warp.holeY], fade: [warp.smoke, warp.first, warp.second]
    });
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    if (pen.count) {
      gl.bindVertexArray(this.shapes);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, pen.data, 0, pen.count * 6 * SIZE);
      this.use("stroke", { aspect, high });
      gl.enable(gl.BLEND);
      gl.blendEquation(gl.MAX);
      gl.drawArrays(gl.TRIANGLES, 0, pen.count * 6);
      gl.disable(gl.BLEND);
      pen.count = 0;
    }
    this.pictures!.reverse();
  }

  show(time: number, paint: Paint) {
    const { gl } = this;
    const unit = (color: RGB) => color.map(c => c / 255);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.bindTexture(gl.TEXTURE_2D, this.pictures![0].texture);
    gl.bindVertexArray(this.empty);
    this.use("show", { ramp: paint.ramp.flatMap(unit), first: unit(paint.first), second: unit(paint.second), gain: paint.gain, bands: paint.bands, time, solid: this.strip ? 0 : 1 });
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  destroy() {
    this.release();
    this.gl.getExtension("WEBGL_lose_context")?.loseContext();
  }
}
