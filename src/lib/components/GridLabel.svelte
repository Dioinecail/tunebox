<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
  let label: HTMLSpanElement;
  let text: HTMLSpanElement;
  let hovered = $state(false);

  $effect(() => {
    if (!hovered || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let motion: Animation | undefined;
    function measure() {
      motion?.cancel();
      text.classList.remove("running");
      const distance = label.scrollWidth - label.clientWidth;
      if (distance <= 0) return;

      text.classList.add("running");
      // Travel at 40 pixels per second with a pause at either end.
      const duration = distance / 40 * 1000 + 1200;
      const pause = 600 / duration;
      const end = `translateX(-${distance}px)`;
      motion = text.animate([
        { transform: "none" }, { transform: "none", offset: pause },
        { transform: end, offset: 1 - pause }, { transform: end }
      ], { duration, iterations: Infinity, direction: "alternate" });
    }
    const resize = new ResizeObserver(measure);
    resize.observe(label);
    const changes = new MutationObserver(measure);
    changes.observe(text, { childList: true, characterData: true, subtree: true });
    return () => {
      resize.disconnect();
      changes.disconnect();
      motion?.cancel();
      text.classList.remove("running");
    };
  });
</script>

<span class="label" role="presentation" bind:this={label}
  onpointerenter={() => hovered = true} onpointerleave={() => hovered = false}>
  <span bind:this={text}>{@render children()}</span>
</span>

<style>
  .label { position: relative; display: block; max-width: 100%; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .label > span:global(.running) { display: block; width: max-content; }
</style>
