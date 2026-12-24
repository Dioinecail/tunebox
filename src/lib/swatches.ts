// Finds the colors a cover is remembered by. Works in OKLab, where equal steps
// look equally different, so a muted brown is not mistaken for grey.

type Lab = [number, number, number];
type Patch = { lab: Lab; share: number };

const linear = (c: number) => (c /= 255) <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4;
const encoded = (c: number) => 255 * (c <= .0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - .055);

export function lab(red: number, green: number, blue: number): Lab {
  const [r, g, b] = [linear(red), linear(green), linear(blue)];
  const l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b);
  const m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b);
  const s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b);
  return [
    .2104542553 * l + .793617785 * m - .0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + .4505937099 * s,
    .0259040371 * l + .7827717662 * m - .808675766 * s
  ];
}

/** Back to #rrggbb, losing color rather than lightness where a screen can't show it. */
function css([light, a, b]: Lab) {
  for (let keep = 1; ; keep *= .94) {
    const l = (light + (.3963377774 * a + .2158037573 * b) * keep) ** 3;
    const m = (light - (.1055613458 * a + .0638541728 * b) * keep) ** 3;
    const s = (light - (.0894841775 * a + 1.291485548 * b) * keep) ** 3;
    const rgb = [
      4.0767416621 * l - 3.3077115913 * m + .2309699292 * s,
      -1.2684380046 * l + 2.6097574011 * m - .3413193965 * s,
      -.0041960863 * l - .7034186147 * m + 1.707614701 * s
    ];
    if (keep < .02 || rgb.every(c => c > -.002 && c < 1.002))
      return "#" + rgb.map(c => Math.round(encoded(Math.min(1, Math.max(0, c)))).toString(16).padStart(2, "0")).join("");
  }
}

const chroma = ([, a, b]: Lab) => Math.hypot(a, b);
const apart = (x: Lab, y: Lab) => Math.hypot((x[0] - y[0]) * .55, x[1] - y[1], x[2] - y[2]);
const within = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** Groups the pixels into patches of similar color. */
function patches(data: Uint8ClampedArray | number[], count = 10): Patch[] {
  const points: Lab[] = [];
  for (let i = 0; i < data.length; i += 4) if (data[i + 3] > 127) points.push(lab(data[i], data[i + 1], data[i + 2]));
  if (!points.length) return [];
  // Start from colors that are far apart, so small bright details get a patch.
  const centers: Lab[] = [points[0]];
  const nearest = points.map(p => apart(p, centers[0]));
  while (centers.length < count) {
    let far = 0;
    nearest.forEach((d, i) => { if (d > nearest[far]) far = i; });
    if (nearest[far] < .035) break;
    centers.push(points[far]);
    points.forEach((p, i) => nearest[i] = Math.min(nearest[i], apart(p, points[far])));
  }
  let sizes: number[] = [];
  for (let round = 0; round < 12; round++) {
    const sums = centers.map(() => [0, 0, 0, 0]);
    for (const p of points) {
      let best = 0;
      let least = Infinity;
      centers.forEach((c, i) => { const d = apart(p, c); if (d < least) { least = d; best = i; } });
      const sum = sums[best];
      sum[0] += p[0]; sum[1] += p[1]; sum[2] += p[2]; sum[3]++;
    }
    sums.forEach((sum, i) => { if (sum[3]) centers[i] = [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3]]; });
    sizes = sums.map(sum => sum[3]);
  }
  return centers.map((lab, i) => ({ lab, share: sizes[i] / points.length })).filter(p => p.share > 0);
}

const GREYS = ["#d8d8d8", "#8c8c8c", "#f4f4f4"];

/** Three colors from a cover's pixels, bright enough to draw with. */
export function swatches(data: Uint8ClampedArray | number[]): string[] {
  const all = patches(data);
  const most = Math.max(0, ...all.filter(p => p.share > .012).map(p => chroma(p.lab)));
  // Only real black and white covers get greys. Sepia and browns have a color.
  if (most < .014) return GREYS;

  // Big and colorful patches count most. Near black, a hue is hardly visible.
  const pull = ({ lab, share }: Patch) => Math.sqrt(share) * (.12 + chroma(lab) / most) * within((lab[0] - .12) / .3, .08, 1);
  const chosen: Lab[] = [];
  while (chosen.length < 3) {
    let best: Lab | undefined;
    let score = 0;
    for (const patch of all) {
      const distance = Math.min(.2, ...chosen.map(c => apart(c, patch.lab)));
      if (distance < .045) continue;
      const value = pull(patch) * distance ** 1.2;
      if (value > score) { score = value; best = patch.lab; }
    }
    if (!best) break;
    chosen.push(best);
  }

  // Muted covers get a little more color than they have, vivid ones keep theirs.
  const drawn = chosen.map(([light, a, b]): Lab => {
    const c = Math.hypot(a, b);
    if (c < .006) {
      // A grey next to colors leans towards the main one.
      const [, x, y] = chosen[0];
      const lean = .02 / Math.max(.02, Math.hypot(x, y));
      return [within(light, .6, .92), x * lean, y * lean];
    }
    const more = within(c * 1.3 + .036, 0, Math.max(c, .16)) / c;
    return [within(light, .62, .86), a * more, b * more];
  });
  // Covers with one or two colors repeat them lighter and darker.
  while (drawn.length < 3) {
    const [light, a, b] = drawn[0];
    drawn.push(drawn.length === 1 ? [within(light - .17, .42, .8), a, b] : [within(light + .16, .7, .93), a * .7, b * .7]);
  }
  // Colors that ended up alike move apart in lightness.
  if (apart(drawn[0], drawn[1]) < .09) drawn[1] = [Math.max(.44, Math.min(drawn[0][0], drawn[1][0]) - .16), drawn[1][1], drawn[1][2]];
  if (Math.min(apart(drawn[0], drawn[2]), apart(drawn[1], drawn[2])) < .09) drawn[2] = [Math.min(.94, Math.max(drawn[0][0], drawn[1][0]) + .14), drawn[2][1] * .8, drawn[2][2] * .8];
  return drawn.map(css);
}
