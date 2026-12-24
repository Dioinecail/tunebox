import type { RGB } from "./palette";

/** A push at a point. Positions are 0–1; velocity is in canvas heights a second. */
export type Splat = { x: number; y: number; vx: number; vy: number; radius: number; color: RGB; dye: number };

const MAX_SPLATS = 16;
const PRESSURE_STEPS = 16;

const VERTEX = `#version 300 es
out vec2 uv;
void main() {
  uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(uv * 2. - 1., 0, 1);
}`;
const HEAD = `#version 300 es
precision highp float;
in vec2 uv;
out vec4 result;
#define SIDES(s) vec4 l = textureOffset(s, uv, ivec2(-1,0)), r = textureOffset(s, uv, ivec2(1,0)), b = textureOffset(s, uv, ivec2(0,-1)), t = textureOffset(s, uv, ivec2(0,1));
`;

// Incompressible flow on a grid: carry everything along the velocity, stir in
// new pushes, then remove the part of the velocity that would compress it.
const PASSES = {
  advect: `uniform sampler2D velocity, source; uniform float dt, aspect, fade;
    void main() {
      vec2 from = uv - dt * texture(velocity, uv).xy * vec2(1. / aspect, 1);
      result = texture(source, from) * fade;
    }`,
  splat: `uniform sampler2D source; uniform float aspect; uniform int count; uniform vec3 at[${MAX_SPLATS}]; uniform vec3 add[${MAX_SPLATS}];
    void main() {
      vec3 sum = texture(source, uv).rgb;
      for (int i = 0; i < count; i++) {
        vec2 d = (uv - at[i].xy) * vec2(aspect, 1);
        sum += add[i] * exp(-dot(d, d) / (at[i].z * at[i].z));
      }
      result = vec4(sum, 1);
    }`,
  curl: `uniform sampler2D velocity;
    void main() { SIDES(velocity) result = vec4(.5 * (r.y - l.y - t.x + b.x)); }`,
  swirl: `uniform sampler2D velocity, curl; uniform float strength;
    void main() {
      SIDES(curl)
      vec2 slope = vec2(abs(t.x) - abs(b.x), abs(l.x) - abs(r.x));
      slope /= length(slope) + 1e-4;
      vec2 v = texture(velocity, uv).xy + slope * texture(curl, uv).x * strength;
      result = vec4(clamp(v, -6., 6.), 0, 1);
    }`,
  divergence: `uniform sampler2D velocity;
    void main() {
      SIDES(velocity)
      vec2 c = texture(velocity, uv).xy;
      // Reflect the flow at the walls so it curls back instead of piling up.
      vec2 px = 1. / vec2(textureSize(velocity, 0));
      if (uv.x < px.x) l.x = -c.x;
      if (uv.x > 1. - px.x) r.x = -c.x;
      if (uv.y < px.y) b.y = -c.y;
      if (uv.y > 1. - px.y) t.y = -c.y;
      result = vec4(.5 * (r.x - l.x + t.y - b.y));
    }`,
  pressure: `uniform sampler2D pressure, divergence;
    void main() { SIDES(pressure) result = vec4((l.x + r.x + b.x + t.x - texture(divergence, uv).x) * .25); }`,
  project: `uniform sampler2D velocity, pressure;
    void main() {
      SIDES(pressure)
      result = vec4(texture(velocity, uv).xy - .5 * vec2(r.x - l.x, t.x - b.x), 0, 1);
    }`,
  show: `uniform sampler2D dye; uniform float cell, gain, shine, vivid;
    // Compress brightness but keep the hue, and pull out the grey that builds
    // up where all three colors meet, unless the colors are greys themselves.
    vec3 tone(vec3 c) {
      c -= min(c.r, min(c.g, c.b)) * .82 * vivid;
      float peak = max(c.r, max(c.g, c.b)) + 1e-5;
      return c / peak * (1. - exp(-peak * gain));
    }
    void main() {
      vec3 c = tone(texture(dye, uv).rgb);
      // Faint pixels that swell with the brightness of the smoke over them.
      vec2 middle = (floor(gl_FragCoord.xy / cell) + .5) * cell * uv / gl_FragCoord.xy;
      vec3 under = tone(texture(dye, middle).rgb);
      float light = max(under.r, max(under.g, under.b));
      vec2 inside = abs(fract(gl_FragCoord.xy / cell) - .5);
      float pixel = step(max(inside.x, inside.y), .1 + .34 * light);
      c = pow(c, vec3(1. / 2.2)) * mix(.72, 1.12, pixel);
      float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453);
      c = clamp(c + (grain - .5) / 160., 0., 1.);
      result = vec4(c, max(c.r, max(c.g, c.b))) * shine;
    }`,
};
type Pass = keyof typeof PASSES;
type Target = { texture: WebGLTexture; buffer: WebGLFramebuffer; width: number; height: number };

export class Fluid {
  private gl: WebGL2RenderingContext;
  private programs = {} as Record<Pass, { program: WebGLProgram; at: Map<string, WebGLUniformLocation | null> }>;
  private velocity!: [Target, Target];
  private dye!: [Target, Target];
  private pressure!: [Target, Target];
  private curl!: Target;
  private divergence!: Target;
  private aspect = 1;
  /** Vertical cells in the velocity and dye grids. */
  constructor(private canvas: HTMLCanvasElement, private flow: number, private detail: number) {
    const gl = canvas.getContext("webgl2", { alpha: true, antialias: false, depth: false, powerPreference: "low-power" });
    if (!gl?.getExtension("EXT_color_buffer_float") && !gl?.getExtension("EXT_color_buffer_half_float")) {
      throw new Error("Floating point rendering is unavailable");
    }
    this.gl = gl;
    const vertex = this.compile(gl.VERTEX_SHADER, VERTEX);
    for (const [name, body] of Object.entries(PASSES)) {
      const program = gl.createProgram();
      gl.attachShader(program, vertex);
      gl.attachShader(program, this.compile(gl.FRAGMENT_SHADER, HEAD + body));
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? name);
      this.programs[name as Pass] = { program, at: new Map() };
    }
    gl.bindVertexArray(gl.createVertexArray());
    this.resize();
  }

  private compile(type: number, source: string) {
    const gl = this.gl;
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "Shader failed");
    return shader;
  }

  private target(height: number): Target {
    const gl = this.gl;
    const width = Math.min(1024, Math.max(8, Math.round(height * this.aspect)));
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, width, height, 0, gl.RGBA, gl.HALF_FLOAT, null);
    for (const [key, value] of [
      [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR],
      [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]
    ]) gl.texParameteri(gl.TEXTURE_2D, key, value);
    const buffer = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, buffer);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    return { texture, buffer, width, height };
  }

  private release() {
    if (!this.dye) return;
    for (const t of [...this.velocity, ...this.dye, ...this.pressure, this.curl, this.divergence]) {
      this.gl.deleteTexture(t.texture);
      this.gl.deleteFramebuffer(t.buffer);
    }
  }

  resize() {
    const { canvas } = this;
    const scale = Math.min(devicePixelRatio, 1.5);
    const width = Math.max(1, Math.round(canvas.clientWidth * scale));
    const height = Math.max(1, Math.round(canvas.clientHeight * scale));
    if (this.dye && canvas.width === width && canvas.height === height) return;
    canvas.width = width;
    canvas.height = height;
    this.aspect = width / height;
    this.release();
    const pair = (cells: number): [Target, Target] => [this.target(cells), this.target(cells)];
    this.velocity = pair(this.flow);
    this.pressure = pair(this.flow);
    this.dye = pair(this.detail);
    this.curl = this.target(this.flow);
    this.divergence = this.target(this.flow);
  }

  private draw(name: Pass, to: Target | null, uniforms: Record<string, number | Target | Float32Array>) {
    const gl = this.gl;
    const { program, at } = this.programs[name];
    gl.useProgram(program);
    let unit = 0;
    for (const [key, value] of Object.entries(uniforms)) {
      if (!at.has(key)) at.set(key, gl.getUniformLocation(program, key));
      const place = at.get(key)!;
      if (typeof value === "number") {
        if (key === "count") gl.uniform1i(place, value);
        else gl.uniform1f(place, value);
      } else if (value instanceof Float32Array) gl.uniform3fv(place, value);
      else {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D, value.texture);
        gl.uniform1i(place, unit++);
      }
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, to?.buffer ?? null);
    gl.viewport(0, 0, to?.width ?? this.canvas.width, to?.height ?? this.canvas.height);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  step(dt: number, splats: Splat[]) {
    const { aspect, velocity, dye, pressure, curl, divergence } = this;
    const list = splats.slice(0, MAX_SPLATS);
    if (list.length) {
      const at = new Float32Array(MAX_SPLATS * 3);
      const push = new Float32Array(MAX_SPLATS * 3);
      const color = new Float32Array(MAX_SPLATS * 3);
      list.forEach((s, i) => {
        at.set([s.x, s.y, s.radius], i * 3);
        push.set([s.vx, s.vy, 0], i * 3);
        color.set(s.color.map(c => c * s.dye), i * 3);
      });
      this.draw("splat", velocity[1], { source: velocity[0], aspect, count: list.length, at, add: push });
      velocity.reverse();
      this.draw("splat", dye[1], { source: dye[0], aspect, count: list.length, at, add: color });
      dye.reverse();
    }
    this.draw("curl", curl, { velocity: velocity[0] });
    this.draw("swirl", velocity[1], { velocity: velocity[0], curl, strength: dt * 26 });
    velocity.reverse();
    this.draw("divergence", divergence, { velocity: velocity[0] });
    for (let i = 0; i < PRESSURE_STEPS; i++) {
      this.draw("pressure", pressure[1], { pressure: pressure[0], divergence });
      pressure.reverse();
    }
    this.draw("project", velocity[1], { velocity: velocity[0], pressure: pressure[0] });
    velocity.reverse();
    this.draw("advect", velocity[1], { velocity: velocity[0], source: velocity[0], dt, aspect, fade: Math.exp(-dt * .55) });
    velocity.reverse();
    this.draw("advect", dye[1], { velocity: velocity[0], source: dye[0], dt, aspect, fade: Math.exp(-dt * .95) });
    dye.reverse();
  }

  show(cell: number, gain: number, shine: number, vivid: number) {
    this.draw("show", null, { dye: this.dye[0], cell: cell * Math.min(devicePixelRatio, 1.5), gain, shine, vivid });
  }

  destroy() {
    this.release();
    this.gl.getExtension("WEBGL_lose_context")?.loseContext();
  }
}
