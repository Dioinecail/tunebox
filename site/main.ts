import { mount } from "svelte";
import { all, calm, clamp, find, whileSeen } from "./clock";
import { deck } from "./deck";
import { turntable } from "./record";
import { release } from "./release";
import { smoke } from "./smoke";
import { hear, wish } from "./sound";
import { run, stage } from "./stage";
import { themes } from "./themes";
import { wall } from "./wall";

document.documentElement.classList.add("live");
void release();
if (!calm()) hear();

const hero = find(".hero");
turntable(find(".record", hero), true);
smoke(find<HTMLCanvasElement>(".smoke", hero));
wall(find(".wall"));
stage(find(".visualizers"));
themes(find(".themes"));
deck(find(".deck"));

/** Headlines start narrow and take up their room as they are scrolled in. */
for (const words of all("[data-grow]")) {
  if (calm()) { words.style.setProperty("--in", "1"); continue; }
  whileSeen(words, () => {
    const at = clamp((innerHeight * .96 - words.getBoundingClientRect().top) / (innerHeight * .5));
    words.style.setProperty("--in", (1 - (1 - at) ** 3).toFixed(4));
  }, "10%");
}
/** In the list the one in the middle is the widest, like a tone passing an equalizer. */
const names = all(".more dt");
if (!calm()) whileSeen(find(".more"), () => {
  const middle = innerHeight * .46;
  for (const name of names) {
    const box = name.getBoundingClientRect();
    name.style.setProperty("--in", Math.exp(-(((box.top + box.height / 2 - middle) / (innerHeight * .3)) ** 2)).toFixed(4));
  }
});
/** Pictures of the app lie on their back and stand up on the way in. */
for (const frame of all(".window")) {
  if (calm()) { frame.style.setProperty("--up", "1"); continue; }
  whileSeen(frame.parentElement!, () => {
    const at = clamp((innerHeight - frame.offsetTop - frame.offsetParent!.getBoundingClientRect().top) / (innerHeight * .72));
    frame.style.setProperty("--up", (1 - (1 - at) ** 2).toFixed(4));
  }, "10%");
}

// What is further down only has to be there by the time it is reached.
function near(node: Element, start: () => void) {
  const view = new IntersectionObserver(entries => { if (entries.some(entry => entry.isIntersecting)) { view.disconnect(); start(); } }, { rootMargin: "90%" });
  view.observe(node);
}
near(find(".poster"), () => void import("./Poster.svelte").then(({ default: Poster }) => mount(Poster, { target: find(".poster") })));

// The sound runs through the last button.
const strands = find<HTMLCanvasElement>(".strands");
let end: (() => void) | undefined;
new IntersectionObserver(entries => {
  const seen = entries.at(-1)!.isIntersecting;
  if (seen) { wish.guitar = true; end ??= run("riff", strands); }
  else { end?.(); end = undefined; }
}).observe(strands);
