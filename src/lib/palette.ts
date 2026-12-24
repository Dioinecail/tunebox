// Color math for custom themes and visualizer colors. Colors are #rrggbb.

export type RGB = [number, number, number];
export type Colors = { bg: string; primary: string; secondary: string; accent: string };

export const bytes = (hex: string): RGB => {
  const value = parseInt(hex.slice(1), 16);
  return [value >> 16 & 255, value >> 8 & 255, value & 255];
};
export const hex = (color: number[]) => "#" + color.map(c => Math.round(Math.min(255, Math.max(0, c))).toString(16).padStart(2, "0")).join("");
export const blend = (a: number[], b: number[], amount: number) => a.map((c, i) => c + (b[i] - c) * amount);
const mix = (a: string, b: string, amount: number) => hex(blend(bytes(a), bytes(b), amount));

/** Hue in degrees, saturation and lightness from 0 to 1. */
export function hsl(hue: number, saturation: number, lightness: number) {
  const reach = saturation * Math.min(lightness, 1 - lightness);
  return hex([0, 8, 4].map(n => {
    const k = (n + hue / 30) % 12;
    return 255 * (lightness - reach * Math.max(-1, Math.min(k - 3, 9 - k, 1)));
  }));
}

function light(color: string) {
  const [r, g, b] = bytes(color).map(c => c / 255 <= .04045 ? c / 255 / 12.92 : ((c / 255 + .055) / 1.055) ** 2.4);
  return .2126 * r + .7152 * g + .0722 * b;
}
export function contrast(a: string, b: string) {
  const [x, y] = [light(a), light(b)];
  return (Math.max(x, y) + .05) / (Math.min(x, y) + .05);
}
/** Move a color towards another until it can be read on every ground. */
function reach(color: string, towards: string, grounds: string[]) {
  for (let amount = 0; amount < 1; amount += .04) {
    const next = mix(color, towards, amount);
    if (grounds.every(ground => contrast(next, ground) >= 4.6)) return next;
  }
  return towards;
}
const on = (fill: string) => ["#05070d", "#ffffff", "#000000"].find(text => contrast(text, fill) >= 4.5)!;

/** Every theme property from four chosen colors, adjusted so text stays readable. */
export function build({ bg, primary, secondary, accent }: Colors): Record<string, string> {
  const dark = contrast("#ffffff", bg) >= contrast("#000000", bg);
  const text = dark ? "#f3f5fb" : "#0d0e12";
  const depth = dark ? "#000000" : "#ffffff";
  // Middling backgrounds leave no room for quieter text, so push those apart.
  let ground = bg;
  // Half primary and half text, so warm colors on cool backgrounds stay clean.
  const tone = mix(primary, text, .5);
  const raise = () => mix(ground, tone, .1);
  const edge = () => mix(ground, text, .09);
  for (let amount = 0; amount <= 1 && Math.min(contrast(text, raise()), contrast(text, edge())) < 7; amount += .03) ground = mix(bg, depth, amount);
  const raised = raise();
  const panel = edge();
  const grounds = [ground, raised, panel];
  return {
    "color-scheme": dark ? "dark" : "light", "--shadow": dark ? "#000b" : "#0004",
    "--bg": ground, "--primary": primary, "--secondary": secondary, "--accent": accent, "--text": text,
    "--on-primary": on(primary), "--on-accent": on(accent),
    "--link": reach(primary, text, grounds), "--live": reach(accent, text, grounds), "--warn": reach("#ffc46b", text, grounds),
    "--muted": reach(mix(text, ground, .34), text, grounds), "--faint": reach(mix(text, ground, .48), text, grounds),
    "--surface": mix(ground, tone, .045), "--field": mix(ground, tone, .07), "--raised": raised,
    "--tone": tone, "--shine": contrast(text, ground) < 13 ? ".7" : ".85",
    "--panel": `${mix(ground, depth, .6)}, ${panel}`
  };
}
