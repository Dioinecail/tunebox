// More visualizers after the ones for Windows Media Player, drawn on a plain canvas.
import { blend, bytes } from "./palette";
import type { Scene } from "./scenes";

const TAU = Math.PI * 2;
const fixed = (seed: number) => { const x = Math.sin(seed * 91.7 + 3.1) * 43758.5453; return x - Math.floor(x); };
const mean = (list: Float32Array, from: number, to: number) => { let sum = 0; for (let i = from; i < to; i++) sum += list[i]; return sum / (to - from); };

/** A run of colors through the given ones, made again only when they change. */
function shades(steps = 48) {
  let from: string[] | undefined;
  let made: string[] = [];
  return (tones: string[]) => {
    if (tones !== from) {
      from = tones;
      const colors = tones.map(bytes);
      made = Array.from({ length: steps }, (_, i) => {
        const at = i / (steps - 1) * (colors.length - 1);
        const low = Math.min(colors.length - 2, Math.floor(at));
        return `rgb(${blend(colors[low], colors[low + 1], at - low).map(Math.round)})`;
      });
    }
    return made;
  };
}
/** Soft dots, one for each color. */
function glows(size = 64) {
  let from: string[] | undefined;
  let made: HTMLCanvasElement[] = [];
  return (tones: string[]) => {
    if (tones !== from) {
      from = tones;
      made = tones.map(tone => {
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = size;
        const c = canvas.getContext("2d")!;
        const paint = c.createRadialGradient(size / 2, size / 2, 0, size / 2, size / 2, size / 2);
        const [r, g, b] = bytes(tone);
        paint.addColorStop(0, `rgba(${r},${g},${b},1)`);
        paint.addColorStop(.35, `rgba(${r},${g},${b},.75)`);
        paint.addColorStop(1, `rgba(${r},${g},${b},0)`);
        c.fillStyle = paint;
        c.fillRect(0, 0, size, size);
        return canvas;
      });
    }
    return made;
  };
}
const owed = new WeakMap<CanvasRenderingContext2D, number>();
/** Let the last picture fade instead of clearing it. Colors are whole numbers,
 *  so very small steps would round to nothing and leave a stain. */
function fade(c: CanvasRenderingContext2D, width: number, height: number, step: number) {
  const amount = (owed.get(c) ?? 0) + step;
  owed.set(c, amount < .16 ? amount : 0);
  if (amount < .16) return;
  c.globalCompositeOperation = "destination-out";
  c.globalAlpha = Math.min(1, amount);
  c.fillRect(0, 0, width, height);
  c.globalAlpha = 1;
  c.globalCompositeOperation = "source-over";
}

// Glowing coins on a dark floor, with embers rising off them.
const thanks: Scene = () => {
  const sprites = glows();
  const coins = Array.from({ length: 190 }, (_, i) => ({ x: fixed(i) * 2 - 1, z: fixed(i + 500), band: Math.floor(fixed(i + 900) * 32), tone: i % 3, size: .5 + fixed(i + 40) }));
  const sparks = Array.from({ length: 150 }, () => ({ x: Math.random() * 2 - 1, y: Math.random(), z: Math.random(), speed: .3 + Math.random() }));
  return ({ context: c, width, height, scale, clock, dt, levels, tones }) => {
    const glow = sprites(tones);
    c.clearRect(0, 0, width, height);
    c.globalCompositeOperation = "lighter";
    const horizon = height * .3;
    for (const coin of coins) {
      coin.z -= dt * (.05 + levels[2] * .09);
      if (coin.z < 0) coin.z += 1;
      const near = 1 / (.16 + coin.z * 2.2);
      const x = width / 2 + (coin.x * 1.4 + Math.sin(clock * .2) * .2) * width * .32 * near;
      const y = horizon + (height - horizon) * .2 * near;
      const level = levels[coin.band];
      const size = coin.size * near * height * (.012 + level * .034);
      c.globalAlpha = Math.min(1, (.12 + level * 1.1) * Math.min(1, (1 - coin.z) * 4) * Math.min(1, coin.z * 14));
      c.drawImage(glow[coin.tone % glow.length], x - size, y - size * .42, size * 2, size * .84);
    }
    const lift = mean(levels, 8, 26);
    for (const spark of sparks) {
      spark.y += dt * spark.speed * (.05 + lift * .3);
      if (spark.y > 1) { spark.y = 0; spark.x = Math.random() * 2 - 1; spark.z = Math.random(); }
      const near = .4 + (1 - spark.z);
      const x = width / 2 + (spark.x + Math.sin(clock * .6 + spark.z * 9) * .04) * width * .6 * near;
      const y = height * (.72 + (1 - spark.z) * .25) - spark.y * height * .8;
      const size = scale * (1.4 + near * 2.2);
      c.globalAlpha = (1 - spark.y) * Math.min(1, .2 + lift * 1.6);
      c.drawImage(glow[1], x - size, y - size, size * 2, size * 2);
    }
    c.globalAlpha = 1;
    c.globalCompositeOperation = "source-over";
  };
};

// A mirrored fountain of fire over a bowl of light.
const particle: Scene = () => {
  const sprites = glows(32);
  type Drop = { x: number; y: number; vx: number; vy: number; age: number; life: number; low: boolean };
  let drops: Drop[] = [];
  return ({ context: c, width, height, dt, levels, live, tones, strip }) => {
    const [base, hot, warm] = sprites(tones);
    fade(c, width, height, dt * 16);
    const unit = height * (strip ? .9 : 1);
    const bass = mean(levels, 0, 6);
    const high = mean(levels, 14, 30);
    if (live > .1) for (let i = 0; i < 10; i++) {
      const band = Math.floor(Math.random() * 32);
      if (Math.random() > levels[band] * 1.3) continue;
      const low = band < 5;
      drops.push({ x: (Math.random() - .5) * .05, y: low ? .02 : .2, vx: (low ? .6 : .2 + band * .012) * (Math.random() ** 1.6 - .06), vy: low ? .1 + Math.random() * .35 : .55 + levels[band] * .75 * Math.random() + high * .2, age: 0, life: low ? .9 : 1.9, low });
    }
    drops = drops.filter(drop => (drop.age += dt) < drop.life && drop.y > -.1).slice(-900);
    c.globalCompositeOperation = "lighter";
    for (const drop of drops) {
      drop.vy -= dt * .62;
      drop.x += drop.vx * dt;
      drop.y += drop.vy * dt;
      const left = 1 - drop.age / drop.life;
      const size = unit * (drop.low ? .016 + bass * .012 : .013 + (1 - left) * .008);
      const sprite = drop.low ? base : left > .8 || (left > .45 && drop.vx < .03) ? warm : hot;
      c.globalAlpha = Math.min(1, left * 1.6) * (drop.low ? .5 : .42);
      for (const side of [-1, 1]) c.drawImage(sprite, width / 2 + side * drop.x * unit - size, height - drop.y * unit - size, size * 2, size * 2);
    }
    c.globalAlpha = 1;
    c.globalCompositeOperation = "source-over";
  };
};

// Flames that rise off the outline of the spectrum.
const blazing: Scene = () => {
  const ramp = shades();
  const tops = new Float32Array(200);
  return ({ context: c, width, height, scale, clock, dt, levels, live, tones, strip }) => {
    const colors = ramp(tones);
    const rise = Math.max(1, Math.round(height * dt * .5));
    c.globalCompositeOperation = "copy";
    c.globalAlpha = Math.max(0, 1 - dt * 2.6);
    c.drawImage(c.canvas, 0, -rise);
    c.globalAlpha = 1;
    c.globalCompositeOperation = "source-over";
    const count = strip ? 200 : 160;
    const column = width / count;
    for (let i = 0; i < count; i++) {
      const off = Math.abs(i / (count - 1) * 2 - 1);
      const at = off * 26;
      const band = Math.floor(at);
      const level = levels[band] + (levels[band + 1] - levels[band]) * (at - band);
      const lean = (1 - off) ** 1.5 * .55 + .3;
      const goal = Math.max(0, level * lean * (1 + Math.sin(i * 2.4 + clock * 2.1) * .05 + Math.sin(i * 5.1 - clock * 3.3) * .04)) * live;
      tops[i] += (goal - tops[i]) * Math.min(1, dt * 18);
      const y = height - tops[i] * height * .86;
      c.fillStyle = colors[Math.round(Math.min(1, tops[i] * 1.5 * (1 - off * .5)) * 47)];
      c.globalAlpha = Math.min(1, .3 + level);
      c.fillRect(i * column, y - rise * 2 - 2 * scale, column + .6, rise * 2 + 5 * scale);
      c.globalAlpha = 1;
      c.clearRect(i * column, y + 3 * scale, column + .6, height - y);
    }
  };
};

// Hundreds of beads on strings that swing through the dark. Loud moments run
// along the strings as a wave instead of shaking all of them at once.
const eclectic: Scene = () => {
  const ramp = shades(30);
  const STRANDS = 26, BEADS = 120, STEP = 1 / 60;
  const past = new Float32Array(240);
  let head = 0;
  let since = 0;
  let swing = .35;
  return ({ context: c, width, height, scale, clock, dt, levels, tones, strip }) => {
    const colors = ramp(tones);
    for (since += dt; since >= STEP; since -= STEP) {
      head = (head + 1) % past.length;
      past[head] = mean(levels, 1, 9);
    }
    swing += (.34 + mean(levels, 0, 20) * .5 - swing) * Math.min(1, dt * 1.6);
    const heard = (ago: number) => {
      const at = ago + since / STEP;
      const low = Math.floor(at);
      const one = past[(head - low + past.length * 2) % past.length];
      return one + (past[(head - low - 1 + past.length * 2) % past.length] - one) * (at - low);
    };
    c.clearRect(0, 0, width, height);
    const bead = (strip ? 1.5 : 2.3) * scale;
    const push = Array.from({ length: BEADS }, (_, i) => heard(i * 1.3));
    for (let strand = 0; strand < STRANDS; strand++) {
      const across = strand / (STRANDS - 1);
      c.fillStyle = colors[Math.floor((across + clock * .02) % 1 * 30)];
      const own = levels[Math.floor(across * 30)];
      for (let i = 0; i < BEADS; i++) {
        const at = i / (BEADS - 1);
        const turn = at * 4.6 + clock * .42;
        const near = Math.sin(turn * .8 + across * .9) * .5 + 1;
        const x = Math.sin(turn * .62 + across * .5 + clock * .07) * .8 + (across - .5) * .4 * Math.cos(turn);
        const y = Math.cos(turn + across * .5) * .5 * swing + (push[i] - .3) * Math.sin(across * 5 + at * 3) * .36 + (across - .5) * (.5 + own * .22) * Math.sin(turn * .7 + 1);
        c.globalAlpha = Math.min(1, .15 + near * .55) * Math.min(1, at * 9, (1 - at) * 9);
        const size = bead * near;
        c.fillRect(width / 2 + x * width * .5, height / 2 + y * height * .8, size, size);
      }
    }
    c.globalAlpha = 1;
  };
};

// The spectrum as a landscape that rolls away into the distance.
const musical: Scene = () => {
  const rows = Array.from({ length: 34 }, () => new Float32Array(64));
  let since = 0;
  return ({ context: c, width, height, scale, clock, dt, levels, tones, strip }) => {
    since += dt;
    while (since > .045) {
      since -= .045;
      const row = rows.pop()!;
      for (let i = 0; i < 64; i++) {
        const at = i / 63 * 30;
        const band = Math.floor(at);
        row[i] = (levels[band] + (levels[band + 1] - levels[band]) * (at - band)) ** 1.5 + (Math.random() - .5) * .05 * levels[band];
      }
      rows.unshift(row);
    }
    c.clearRect(0, 0, width, height);
    const paint = c.createLinearGradient(0, height * (strip ? 0 : .12), 0, height);
    tones.forEach((tone, i) => paint.addColorStop(i / (tones.length - 1), tone));
    const lean = Math.sin(clock * .14) * .2;
    c.lineWidth = scale;
    for (let r = rows.length - 1; r >= 0; r--) {
      const far = (r + since / .045) / rows.length;
      const size = 1 - far * .5;
      const left = width * (.5 - size * .52 + lean * far);
      const floor = height * (1.02 - far * .42);
      c.beginPath();
      c.moveTo(left, height * 1.1);
      for (let i = 0; i < 64; i++) c.lineTo(left + i / 63 * width * size * 1.04, floor - rows[r][i] * height * (strip ? .8 : .62) * size);
      c.lineTo(left + width * size * 1.04, height * 1.1);
      c.fillStyle = paint;
      c.fill();
      c.strokeStyle = "#0005";
      c.stroke();
    }
  };
};

// A star on the horizon: one color above it, another mirrored below.
const celestial: Scene = () => {
  const sprites = glows(128);
  const rays = Array.from({ length: 84 }, (_, i) => ({ at: fixed(i + 7), wide: .012 + fixed(i + 70) * .05, band: Math.floor(fixed(i + 200) * 30), drift: fixed(i + 300) - .5 }));
  return ({ context: c, width, height, scale, clock, dt, levels, tones }) => {
    const glow = sprites(tones);
    fade(c, width, height, dt * 9);
    const bass = mean(levels, 0, 6);
    const x = width * (.5 + Math.sin(clock * .21) * .26);
    const y = height * .5;
    c.globalCompositeOperation = "lighter";
    const reach = Math.max(width, height) * .62;
    for (const side of [0, 1]) {
      const [r, g, b] = bytes(tones[side]);
      const paint = c.createRadialGradient(x, y, 0, x, y, reach);
      paint.addColorStop(0, `rgba(${r},${g},${b},.85)`);
      paint.addColorStop(.3, `rgba(${r},${g},${b},.3)`);
      paint.addColorStop(1, `rgba(${r},${g},${b},0)`);
      c.fillStyle = paint;
      c.save();
      c.beginPath();
      c.rect(0, side ? y : 0, width, height / 2);
      c.clip();
      for (const ray of rays) {
        const level = levels[ray.band];
        const angle = ((ray.at + ray.drift * clock * .06) % 1 + 1) % 1 * Math.PI * (side ? 1 : -1);
        const length = reach * (.12 + level * 1.05);
        const half = ray.wide * (.35 + level * .5);
        c.globalAlpha = (.02 + level * level * .2) * Math.min(1, dt * 22);
        c.beginPath();
        c.moveTo(x, y);
        c.lineTo(x + Math.cos(angle - half) * length, y + Math.sin(angle - half) * length);
        c.lineTo(x + Math.cos(angle + half) * length, y + Math.sin(angle + half) * length);
        c.fill();
      }
      c.restore();
    }
    c.globalAlpha = (.1 + bass * .2);
    const line = (1.5 + bass * 4) * scale;
    c.drawImage(glow[2], x - reach * 1.2, y - line, reach * 2.4, line * 2);
    const core = height * (.05 + bass * .09);
    c.drawImage(glow[2], x - core, y - core, core * 2, core * 2);
    c.globalAlpha = 1;
    c.globalCompositeOperation = "source-over";
  };
};

// Snow piled up along the waveform, with large flakes drifting behind it.
const winter: Scene = () => {
  const flake = new Path2D();
  let points = [0, 1, 2].map(i => [Math.sin(i / 3 * TAU), -Math.cos(i / 3 * TAU)]);
  for (let round = 0; round < 3; round++) {
    points = points.flatMap(([x, y], i) => {
      const [u, v] = points[(i + 1) % points.length];
      const [dx, dy] = [(u - x) / 3, (v - y) / 3];
      return [[x, y], [x + dx, y + dy], [x + dx * 1.5 + dy * .866, y + dy * 1.5 - dx * .866], [x + dx * 2, y + dy * 2]];
    });
  }
  points.forEach(([x, y], i) => i ? flake.lineTo(x, y) : flake.moveTo(x, y));
  flake.closePath();
  const star = new Path2D();
  for (let i = 0; i < 12; i++) star.lineTo(Math.cos(i / 12 * TAU) * (i % 2 ? .52 : 1), Math.sin(i / 12 * TAU) * (i % 2 ? .52 : 1));
  star.closePath();
  const flakes = Array.from({ length: 9 }, (_, i) => ({ x: fixed(i), y: fixed(i + 20), size: .07 + fixed(i + 40) * .13, turn: fixed(i + 60) - .5 }));
  let sprite: HTMLCanvasElement | undefined;
  let drawn = "";
  return ({ context: c, width, height, scale, clock, dt, levels, wave, tones, strip }) => {
    c.clearRect(0, 0, width, height);
    const bass = mean(levels, 0, 6);
    c.lineWidth = scale * 1.2;
    flakes.forEach((one, i) => {
      one.y = (one.y + dt * (.02 + one.size * .2)) % 1.3;
      const size = one.size * height * (1 + bass * .5);
      c.save();
      c.translate((one.x + Math.sin(clock * .2 + i) * .04) * width, (one.y - .15) * height);
      c.rotate(clock * one.turn * .8);
      c.scale(size, size);
      c.lineWidth = 1.3 * scale / size;
      c.strokeStyle = tones[i % 2];
      c.globalAlpha = .75;
      c.stroke(flake);
      c.restore();
    });
    const size = (strip ? 3.4 : 6.5) * scale;
    const key = `${tones[2]}${size}`;
    if (drawn !== key) {
      drawn = key;
      sprite = document.createElement("canvas");
      sprite.width = sprite.height = Math.ceil(size * 2.2);
      const s = sprite.getContext("2d")!;
      s.translate(size * 1.1, size * 1.1);
      s.scale(size, size);
      s.fillStyle = tones[2];
      s.fill(star);
    }
    const columns = Math.floor(width / (size * 1.75));
    c.globalAlpha = .95;
    for (let i = 0; i < columns; i++) {
      const at = i / columns;
      const middle = height / 2 + wave[Math.floor(at * 127)] * height * .6;
      const stack = 1 + levels[Math.floor(Math.abs(at * 2 - 1) * 31)] ** 1.6 * (strip ? 3 : 9) * (.35 + .65 * fixed(i * 1.7));
      for (let k = -Math.ceil(stack); k <= Math.ceil(stack); k++) {
        const part = Math.min(1, stack + 1 - Math.abs(k));
        if (part < .05) continue;
        const y = middle + k * size * 1.7 * (1 + fixed(i) * .25);
        c.drawImage(sprite!, i * size * 1.75 + size * (.9 - 1.1 * part), y - size * 1.1 * part, size * 2.2 * part, size * 2.2 * part);
      }
    }
    c.globalAlpha = 1;
  };
};

// Chunky wedges shooting out of a wandering point.
const animator: Scene = () => {
  const small = document.createElement("canvas");
  const s = small.getContext("2d")!;
  const spokes = 60;
  return ({ context: c, width, height, scale, clock, dt, levels, wave, tones, strip }) => {
    const cell = (strip ? 2 : 4) * scale;
    const [w, h] = [Math.max(1, Math.round(width / cell)), Math.max(1, Math.round(height / cell))];
    if (small.width !== w || small.height !== h) { small.width = w; small.height = h; }
    fade(s, w, h, dt * 5);
    const x = w * (.5 + Math.sin(clock * .37) * .14);
    const y = h * (.5 + Math.cos(clock * .29) * .1);
    const reach = Math.max(h, w * .5) * .62;
    const length = (i: number) => {
      const at = i % spokes;
      const band = at < spokes / 2 ? at : spokes - 1 - at;
      const own = .45 + .55 * fixed(at) + Math.sin(at * 3.7 + clock * .9) * .22;
      return reach * (.04 + levels[Math.min(31, Math.floor(band * .9))] ** 1.8 * 1.5 * own);
    };
    const angle = (i: number) => i / spokes * TAU + clock * .16;
    for (let i = 0; i < spokes; i++) {
      const [a, b, r] = [angle(i), angle(i + .82), length(i)];
      const show = Math.sin(i * 2.1 + clock * 1.1);
      if (show > 0) {
        s.globalAlpha = .55 * Math.min(1, show * 2);
        s.fillStyle = tones[0];
        s.beginPath();
        s.moveTo(x + Math.cos(a) * r * .35, y + Math.sin(a) * r * .35);
        s.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r);
        s.lineTo(x + Math.cos(b) * r, y + Math.sin(b) * r);
        s.lineTo(x + Math.cos(b) * r * .35, y + Math.sin(b) * r * .35);
        s.fill();
      }
      s.globalAlpha = .8;
      s.strokeStyle = tones[i % 4 ? 1 : 2];
      s.beginPath();
      s.moveTo(x, y);
      s.lineTo(x + Math.cos(a) * r * .9, y + Math.sin(a) * r * .9);
      s.stroke();
    }
    s.globalAlpha = 1;
    s.strokeStyle = tones[2];
    s.beginPath();
    for (let i = 0; i < 128; i++) s.lineTo(i / 127 * w, h - 1 - Math.max(0, wave[i]) * h * .12);
    s.stroke();
    c.clearRect(0, 0, width, height);
    c.imageSmoothingEnabled = false;
    c.drawImage(small, 0, 0, w, h, 0, 0, width, height);
  };
};

export const classics = { thanks, particle, blazing, eclectic, musical, celestial, winter, animator };
/** What the originals looked like, for the "Original" colors. */
export const originals: Record<keyof typeof classics, string[]> = {
  thanks: ["#ff2f14", "#e8c878", "#ff7a30"],
  particle: ["#1c20ff", "#ff2400", "#ffd420"],
  blazing: ["#1010c0", "#5a4cff", "#a01080", "#ff1c20"],
  eclectic: ["#ffffff", "#e8e830", "#30d870", "#30d8d0", "#c02080", "#ff3040", "#ffffff"],
  musical: ["#2050c0", "#10c8d8", "#20e040", "#fff000", "#ff8a28", "#5080b8"],
  celestial: ["#20d070", "#ffe030", "#f4ffe8"],
  winter: ["#2a7ad8", "#1a4a90", "#b8e6ff"],
  animator: ["#1c6a50", "#6fb8a8", "#7ab0c8"]
};
