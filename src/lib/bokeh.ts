import { measure } from "./canvas";
import type { RGB } from "./palette";

/** Each blurred copy of a cover is a square this many pixels wide. */
const SIZE = 320;

const COVER = `#version 300 es
out vec2 uv;
void main() {
  uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(uv * 2. - 1., 0, 1);
}`;

// Average the cover over a disc, like a lens that is out of focus. Bright spots
// count for more, so they grow into discs instead of fading away.
const BLUR = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result;
uniform sampler2D cover; uniform float reach, shine, soft;
void main() {
  vec3 sum = vec3(0); float total = 0.;
  for (int i = 0; i < 220; i++) {
    float far = sqrt((float(i) + .5) / 220.), turn = float(i) * 2.399963;
    vec3 c = pow(textureLod(cover, uv + vec2(cos(turn), sin(turn)) * far * reach, 1. + soft * 2.).rgb, vec3(2.2));
    float weight = (1. + shine * pow(dot(c, vec3(.3, .5, .2)), 3.)) * exp(-far * far * 3. * soft);
    sum += c * weight; total += weight;
  }
  result = vec4(sum / total, 1);
}`;

const HEAD = `precision highp float;
uniform sampler2D farA, farB, nearA, nearB;
uniform float change, time, aspect, live, bass, tint, strip;
uniform vec2 gaze; uniform vec3 inks[3];
// The square cover fills the window, whatever its shape.
vec2 fit(vec2 p) { return p * (aspect > 1. ? vec2(1, 1. / aspect) : vec2(aspect, 1)); }
`;

const SHOW = `#version 300 es
${HEAD}
in vec2 uv; out vec4 result;
// Slow hills and valleys from -1 to 1.
float field(vec2 p) {
  return (sin(p.x * 1.9 + sin(p.y * 1.4 + time * .05) * 1.3) + sin(p.y * 2.3 - p.x * .8 + sin(p.x * 1.1 - time * .04) * 1.5) + sin((p.x + p.y) * 1.3 + time * .03)) / 3.;
}
void main() {
  vec2 p = fit(uv - .5);
  float lean = .05 * sin(time * .045);
  // Two copies of the cover at different distances slide past each other.
  vec2 behind = p * .84 + .5 + gaze * .022;
  vec2 front = mat2(cos(lean), sin(lean), -sin(lean), cos(lean)) * p * .6 + .5 + gaze * .075;
  vec3 far = mix(texture(farA, behind).rgb, texture(farB, behind).rgb, change);
  vec3 near = mix(texture(nearA, front).rgb, texture(nearB, front).rgb, change);
  vec2 q = p * 2.6;
  vec3 c = mix(far, near, smoothstep(-.7, .6, field(q + gaze * .12 + 4.)) * .8);
  // Something large passes in front of the light and leaves its shadow.
  float shade = smoothstep(-.62, .5, field(q * 1.15 + vec2(time * .085, -time * .03) + gaze * .3));
  c *= mix(.14, 1.08, shade);
  // Broad shafts of light cross the picture, bent a little on the way.
  float along = dot(q, vec2(.84, .54)) + field(q * .6 - time * .02) * .55 + gaze.x * .22;
  float shaft = pow(.5 + .5 * sin(along * 1.7 - time * .13), 7.) + .55 * pow(.5 + .5 * sin(along * 2.9 + time * .09 + 2.), 12.);
  float peak = max(far.r, max(far.g, far.b)) + .02;
  vec3 glow = mix(far / peak, inks[0], tint * .7);
  c += (c * 1.5 + glow * .11) * shaft * (.55 + bass * .7) * mix(.45, 1., live);
  float grey = dot(c, vec3(.3, .5, .2));
  c = max(vec3(0), mix(vec3(grey), c, 1.22));
  // Leave the edges darker, and never so bright that words get lost.
  c *= mix(1.12, .5, smoothstep(.15, 1.25, length((uv - .5) * vec2(1.5, 1.35))));
  c = 1. - exp(-c * mix(1.05, 1.35, live));
  c = pow(c, vec3(1. / 2.2)) * .93;
  float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
  result = vec4(clamp(c + (grain - .5) / 110., 0., 1.), 1);
}`;

// Lights far out of focus, each at its own distance.
const LIGHT = `#version 300 es
${HEAD}
out vec2 at; out vec3 color; flat out float edge;
uniform float levels[8];
float hash(float n) { return fract(sin(n * 78.233 + 3.7) * 43758.5453); }
void main() {
  float id = float(gl_InstanceID), close = hash(id);
  at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.;
  float size = mix(.025, .125, close * close) * mix(1., 2.2, strip);
  vec2 room = vec2(aspect, 1) + size * 2. + .1;
  vec2 way = vec2(-.011, .0065) * (.35 + close) + (vec2(hash(id + 20.), hash(id + 30.)) - .5) * .006;
  vec2 place = fract(vec2(hash(id + 40.), hash(id + 50.)) + way * time / room) * room - room * .5;
  place -= gaze * mix(.02, .2, close);
  place += .012 * vec2(sin(time * .21 + id), cos(time * .17 + id * 2.));
  float level = levels[gl_InstanceID % 8];
  float breath = .5 + .5 * sin(time * mix(.16, .42, hash(id + 60.)) + id * 2.4);
  vec2 under = fit(place / vec2(aspect, 1)) * .84 + .5;
  vec3 c = mix(textureLod(farA, under, 0.).rgb, textureLod(farB, under, 0.).rgb, change);
  c = pow(c / (max(c.r, max(c.g, c.b)) + .02), vec3(1. / 1.7));
  c = mix(c, pow(inks[gl_InstanceID % 3], vec3(1. / 2.2)), tint);
  color = c * mix(.34, .1, close) * (.25 + .75 * breath) * (.5 + level * 1.1) * mix(.4, 1., live);
  edge = mix(.05, .32, hash(id + 70.) * close);
  gl_Position = vec4((place + at * size * (1. + level * .1)) * 2. / vec2(aspect, 1), 0, 1);
}`;
const DISC = `#version 300 es
precision highp float;
in vec2 at; in vec3 color; flat in float edge; out vec4 result;
void main() {
  float r = length(at);
  // Lenses gather a little more light at the rim.
  result = vec4(color * smoothstep(1., 1. - edge - fwidth(r), r) * (.62 + .38 * smoothstep(.5, .96, r)), 0);
}`;

type Target = { texture: WebGLTexture; buffer: WebGLFramebuffer };
type Copies = { far: Target; near: Target };
export type Light = { time: number; live: number; bass: number; levels: number[]; gaze: [number, number]; inks: RGB[]; tint: number };

/** A cover far out of focus, with lights and shadows passing over it. */
export class Bokeh {
  private gl: WebGL2RenderingContext;
  private programs: Record<"blur" | "show" | "light", WebGLProgram>;
  private places = new Map<string, WebGLUniformLocation | null>();
  private from: Copies;
  private to: Copies;
  private cover: WebGLTexture;
  private dressed = false;
  private change = 1;

  constructor(private canvas: HTMLCanvasElement, private strip: boolean) {
    const gl = canvas.getContext("webgl2", { alpha: true, antialias: false, depth: false, powerPreference: "low-power" });
    if (!gl?.getExtension("EXT_color_buffer_float") && !gl?.getExtension("EXT_color_buffer_half_float")) throw new Error("Floating point rendering is unavailable");
    this.gl = gl;
    this.programs = { blur: this.link(COVER, BLUR), show: this.link(COVER, SHOW), light: this.link(LIGHT, DISC) };
    gl.bindVertexArray(gl.createVertexArray());
    this.cover = this.texture();
    const copies = () => ({ far: this.target(), near: this.target() });
    this.from = copies();
    this.to = copies();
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

  private texture() {
    const gl = this.gl;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    for (const [key, value] of [
      [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR],
      [gl.TEXTURE_WRAP_S, gl.MIRRORED_REPEAT], [gl.TEXTURE_WRAP_T, gl.MIRRORED_REPEAT]
    ]) gl.texParameteri(gl.TEXTURE_2D, key, value);
    return texture;
  }

  private target(): Target {
    const gl = this.gl;
    const texture = this.texture();
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, SIZE, SIZE, 0, gl.RGBA, gl.HALF_FLOAT, null);
    const buffer = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, buffer);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    return { texture, buffer };
  }

  private use(name: keyof Bokeh["programs"], values: Record<string, number | number[] | WebGLTexture>) {
    const gl = this.gl;
    const program = this.programs[name];
    gl.useProgram(program);
    let unit = 0;
    for (const [key, value] of Object.entries(values)) {
      const id = name + key;
      if (!this.places.has(id)) this.places.set(id, gl.getUniformLocation(program, key));
      const place = this.places.get(id)!;
      if (typeof value === "number") gl.uniform1f(place, value);
      else if (!Array.isArray(value)) {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D, value);
        gl.uniform1i(place, unit++);
      } else if (value.length === 2) gl.uniform2fv(place, value);
      else if (key === "inks") gl.uniform3fv(place, value);
      else gl.uniform1fv(place, value);
    }
  }

  /** Fades over to another cover. The blurring is done once, here. */
  dress(picture: TexImageSource) {
    const { gl } = this;
    [this.from, this.to] = [this.to, this.from];
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.cover);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, picture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.viewport(0, 0, SIZE, SIZE);
    for (const [target, reach, shine, soft] of [[this.to.far, .3, 2, 1], [this.to.near, .082, 26, 0]] as const) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, target.buffer);
      this.use("blur", { cover: this.cover, reach, shine, soft });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    this.change = this.dressed ? 0 : 1;
    this.dressed = true;
  }

  resize() {
    const { canvas } = this;
    const size = measure(canvas);
    // Nothing in the picture is sharp, so a smaller one looks the same.
    const less = canvas.isConnected && !this.strip ? .7 : 1;
    const width = Math.max(1, Math.round(size.width * less));
    const height = Math.max(1, Math.round(size.height * less));
    if (canvas.width !== width || canvas.height !== height) { canvas.width = width; canvas.height = height; }
  }

  show(dt: number, light: Light) {
    const { gl, canvas, from, to, strip } = this;
    this.change = Math.min(1, this.change + dt / 1.6);
    const aspect = canvas.width / canvas.height;
    const shared = {
      farA: from.far.texture, farB: to.far.texture, change: this.change * this.change * (3 - 2 * this.change), time: light.time, aspect,
      live: light.live, tint: light.tint, gaze: light.gaze, inks: light.inks.flat(), strip: strip ? 1 : 0
    };
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, canvas.width, canvas.height);
    this.use("show", { ...shared, nearA: from.near.texture, nearB: to.near.texture, bass: light.bass });
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.enable(gl.BLEND);
    gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_COLOR, gl.ZERO, gl.ONE);
    this.use("light", { ...shared, levels: light.levels });
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, strip ? 22 : 38);
    gl.disable(gl.BLEND);
  }

  destroy() { this.gl.getExtension("WEBGL_lose_context")?.loseContext(); }
}
