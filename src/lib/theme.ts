const dark = "#111413";
export const darkPresets = {
  Default: { main: dark, accent: "#77abfa" },
  Mint: { main: dark, accent: "#97e4c4" },
  Amber: { main: dark, accent: "#fbc779" },
  Lilac: { main: dark, accent: "#c8afff" }
};
export const lightPresets = {
  Sky: { main: "#f3f7ff", accent: "#2359b7" },
  Linen: { main: "#fff8ec", accent: "#994322" },
  Sage: { main: "#f1faf4", accent: "#12684f" }
};
const presets = { ...darkPresets, ...lightPresets };

type Colors = { main: string; accent: string };
export type Theme = { name: keyof typeof presets | "Custom"; custom: Colors };

export function loadTheme(): Theme {
  const name = localStorage.getItem("theme") ?? "";
  function saved(key: keyof Colors) {
    const value = localStorage.getItem(`theme.${key}`) ?? "";
    return /^#[0-9a-f]{6}$/i.test(value) ? value : presets.Default[key];
  }
  return {
    name: name === "Custom" || Object.keys(presets).includes(name) ? name as Theme["name"] : "Default",
    custom: { main: saved("main"), accent: saved("accent") }
  };
}

export function colors(theme: Theme) {
  return theme.name === "Custom" ? theme.custom : presets[theme.name];
}

function luminance(hex: string) {
  const linear = [1, 3, 5].map(i => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];
}

// Keep the chosen fill, but move small accent text toward the foreground
// when the two picker colors are too close to read.
function readable(hex: string, background: number) {
  const target = background > 0.179 ? 0 : 255;
  let value = hex;
  for (let i = 1; i <= 20; i++) {
    const light = luminance(value);
    if ((Math.max(light, background) + 0.05) / (Math.min(light, background) + 0.05) >= 5.5) break;
    value = hex.replace(/[\da-f]{2}/gi, pair =>
      Math.round(parseInt(pair, 16) * (1 - i / 20) + target * i / 20).toString(16).padStart(2, "0"));
  }
  return value;
}

export function applyTheme(theme: Theme) {
  const { main, accent } = colors(theme);
  const light = luminance(main);
  const isLight = light > 0.179;
  const style = document.documentElement.style;
  style.colorScheme = isLight ? "light" : "dark";
  style.setProperty("--main", main);
  style.setProperty("--accent-fill", accent);
  style.setProperty("--accent", readable(accent, light));
  const brightAccent = luminance(accent) > 0.179;
  style.setProperty("--on-accent", brightAccent ? "black" : "white");
  style.setProperty("--accent-hover", `color-mix(in srgb, var(--accent-fill) 85%, ${brightAccent ? "white" : "black"})`);
  style.setProperty("--text", isLight ? (light > 0.5 ? "#19202b" : "black") : (light < 0.08 ? "#f5f6f3" : "white"));
  style.setProperty("--muted", readable(isLight ? "#536074" : "#a6b0ac", light));
  style.setProperty("--warning", readable(isLight ? "#924209" : "#ffcb82", light));
  style.setProperty("--error", readable(isLight ? "#ae2929" : "#ff9a77", light));
  // For midtones, increase contrast on raised surfaces.
  style.setProperty("--shade", light < 0.06 || (isLight && light < 0.55) ? "white" : "black");
  localStorage.setItem("theme", theme.name);
  localStorage.setItem("theme.main", theme.custom.main);
  localStorage.setItem("theme.accent", theme.custom.accent);
}
