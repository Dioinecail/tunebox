<script lang="ts">
  // The Soulgem mark: a cut gem made of level bars, matching icons/icon.png.
  let { size = 34 }: { size?: number } = $props();
  const id = $props.id();
</script>

<svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true">
  <defs><clipPath id="{id}-cut"><path d="M9 4h14l7 8-14 17L2 12Z" /></clipPath></defs>
  <g clip-path="url(#{id}-cut)">
    {#each ["var(--accent)", "color-mix(in oklab, var(--accent), var(--primary))", "var(--primary)", "color-mix(in oklab, var(--primary), var(--secondary))", "var(--secondary)"] as color, i}
      <rect x={2 + i * 5.96} width="4.24" y="4" height="7.3" fill={color} />
      <rect x={2 + i * 5.96} width="4.24" y="12.7" height="17" fill={color} opacity=".78" />
    {/each}
  </g>
</svg>

<style>svg { flex: none; }</style>
