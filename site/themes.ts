// The app's sixteen themes. The page is dressed by the same styles, so it can
// wear them as well.
import { look, theme, themes as list, wear } from "../src/lib/theme";
import { calm, find } from "./clock";

const pictures = Object.fromEntries(Object.entries(import.meta.glob<string>("./assets/themes/*.webp", { eager: true, query: "?url", import: "default" }))
  .map(([path, url]) => [path.slice(path.lastIndexOf("/") + 1, -5), url]));

export function themes(section: HTMLElement) {
  const group = find(".swatches", section);
  const frame = find("figure", section);
  const buttons = list.map(({ id, name }) => {
    const button = Object.assign(document.createElement("button"), { type: "button" });
    button.dataset.theme = id;
    const dots = document.createElement("span");
    dots.append(...["primary", "secondary", "accent"].map(color => { const dot = document.createElement("i"); dot.style.background = `var(--${color})`; return dot; }));
    button.append(dots, name);
    // Have the picture ready before it is asked for.
    button.onpointerenter = () => { new Image().src = pictures[id]; };
    button.onclick = () => wear(id, button);
    group.append(button);
    return [id, button] as const;
  });
  theme.subscribe(id => {
    for (const [key, button] of buttons) button.setAttribute("aria-pressed", String(key === id));
    const old = find<HTMLImageElement>("img:last-of-type", frame);
    if (old.src === new URL(pictures[id], location.href).href) return;
    const next = old.cloneNode() as HTMLImageElement;
    next.loading = "eager";
    next.src = pictures[id];
    frame.append(next);
    const done = () => { for (const image of frame.querySelectorAll("img")) if (image !== next && image.compareDocumentPosition(next) & Node.DOCUMENT_POSITION_FOLLOWING) image.remove(); };
    void next.decode().then(() => calm() ? done() : next.animate({ opacity: [0, 1] }, 320).finished.then(done), done);
  });
  look.subscribe(() => { find("meta[name=theme-color]").setAttribute("content", getComputedStyle(document.documentElement).getPropertyValue("--bg").trim()); });
}
