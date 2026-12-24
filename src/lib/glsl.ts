/** Covers the picture with a single triangle. */
const CORNERS = `#version 300 es
out vec2 uv;
void main() {
  uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(uv * 2. - 1., 0, 1);
}`;

/** Noise and other things most of the shaders use. */
export const TOOLS = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result;
float hash(float n) { return fract(sin(n * 78.233 + 3.7) * 43758.5453); }
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
vec2 hash2(vec2 p) { float n = hash(p); return vec2(n, hash(p + n + 7.1)); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + 1.), f.x), f.y);
}
float fbm(vec2 p) {
  float sum = 0., size = .5;
  for (int i = 0; i < 5; i++) { sum += noise(p) * size; p = mat2(1.6, 1.2, -1.2, 1.6) * p; size *= .5; }
  return sum;
}
// Cells like cracked glass: a number for the cell, then the distance to its border.
vec2 cells(vec2 p) {
  vec2 i = floor(p), f = fract(p), near, id; float best = 9.;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 g = vec2(x, y), r = g + hash2(i + g) * .9 - f; float d = dot(r, r);
    if (d < best) { best = d; near = r; id = i + g; }
  }
  float edge = 9.;
  for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
    vec2 g = vec2(x, y), r = g + hash2(i + g) * .9 - f;
    if (dot(r - near, r - near) > .0001) edge = min(edge, dot((near + r) * .5, normalize(r - near)));
  }
  return vec2(hash(id + .5), edge);
}
mat2 turn(float a) { float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }
`;

type Value = number | readonly number[] | WebGLTexture;
type Made = { program: WebGLProgram; places?: Map<string, { at: WebGLUniformLocation; type: number }>; broken?: boolean };

/** Draws fragment shaders onto a canvas. */
export class Press {
  readonly gl: WebGL2RenderingContext;
  private made = new Map<string, Made>();
  private parallel: { COMPLETION_STATUS_KHR: number } | null;

  constructor(readonly canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", { alpha: true, antialias: false, depth: false, powerPreference: "low-power" });
    if (!gl) throw new Error("WebGL is unavailable");
    this.gl = gl;
    this.parallel = gl.getExtension("KHR_parallel_shader_compile");
    gl.bindVertexArray(gl.createVertexArray());
  }

  /** Compiles a shader in the background. False until it can be used. */
  ready(source: string) {
    const { gl } = this;
    let made = this.made.get(source);
    if (!made) {
      const program = gl.createProgram();
      for (const [type, text] of [[gl.VERTEX_SHADER, CORNERS], [gl.FRAGMENT_SHADER, source]] as const) {
        const shader = gl.createShader(type)!;
        gl.shaderSource(shader, text);
        gl.compileShader(shader);
        gl.attachShader(program, shader);
      }
      gl.linkProgram(program);
      this.made.set(source, made = { program });
    }
    if (made.broken) return false;
    if (made.places) return true;
    if (this.parallel && !gl.getProgramParameter(made.program, this.parallel.COMPLETION_STATUS_KHR)) return false;
    if (!gl.getProgramParameter(made.program, gl.LINK_STATUS)) {
      made.broken = true;
      if (!gl.isContextLost()) console.warn("A shader did not compile", gl.getAttachedShaders(made.program)?.map(shader => gl.getShaderInfoLog(shader)).join(" "));
      return false;
    }
    made.places = new Map();
    for (let i = 0; i < gl.getProgramParameter(made.program, gl.ACTIVE_UNIFORMS); i++) {
      const { name, type } = gl.getActiveUniform(made.program, i)!;
      made.places.set(name.replace(/\[0\]$/, ""), { at: gl.getUniformLocation(made.program, name)!, type });
    }
    return true;
  }

  /** Draws into the lower left corner. Names the shader doesn't use are skipped. */
  draw(source: string, values: Record<string, Value>, width: number, height: number) {
    if (!this.ready(source)) return false;
    const { gl } = this;
    const { program, places } = this.made.get(source)!;
    gl.useProgram(program);
    let unit = 0;
    for (const [name, value] of Object.entries(values)) {
      const place = places!.get(name);
      if (!place) continue;
      if (typeof value === "number") place.type === gl.INT ? gl.uniform1i(place.at, value) : gl.uniform1f(place.at, value);
      else if (!Array.isArray(value)) {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D, value as WebGLTexture);
        gl.uniform1i(place.at, unit++);
      } else if (place.type === gl.FLOAT_VEC2) gl.uniform2fv(place.at, value);
      else if (place.type === gl.FLOAT_VEC3) gl.uniform3fv(place.at, value);
      else gl.uniform1fv(place.at, value);
    }
    gl.viewport(0, 0, width, height);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    return true;
  }

  /** A texture from a picture, or from pairs of numbers. */
  texture(from: TexImageSource | { pairs: Float32Array; width: number; height: number }) {
    const { gl } = this;
    const texture = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    if ("pairs" in from) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RG16F, from.width, from.height, 0, gl.RG, gl.FLOAT, from.pairs);
    else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, from);
    for (const side of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, side, gl.CLAMP_TO_EDGE);
    for (const filter of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, filter, gl.LINEAR);
    return texture;
  }

  resize(width: number, height: number) {
    if (this.canvas.width !== width) this.canvas.width = width;
    if (this.canvas.height !== height) this.canvas.height = height;
  }

  destroy() { this.gl.getExtension("WEBGL_lose_context")?.loseContext(); }
}

let common: Press | undefined;
let dead = false;
/** One press for everything small. A browser keeps only a few of them alive,
 *  so its pictures are copied to ordinary canvases. */
export function shared() {
  if (dead) return;
  if (common && !common.gl.isContextLost()) return common;
  try { return common = new Press(document.createElement("canvas")); }
  catch { dead = true; /* Everything has a plain version as well. */ }
}

/** Draws with the shared press and copies the result over. */
export function stamp(to: CanvasRenderingContext2D, source: string, values: Record<string, Value>) {
  const press = shared();
  const { width, height } = to.canvas;
  if (!press || !width || !height || !press.ready(source)) return false;
  press.resize(Math.max(press.canvas.width, width), Math.max(press.canvas.height, height));
  if (!press.draw(source, values, width, height)) return false;
  to.clearRect(0, 0, width, height);
  to.drawImage(press.canvas, 0, press.canvas.height - height, width, height, 0, 0, width, height);
  return true;
}

export const rgb = (hex: string) => [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16) / 255);
