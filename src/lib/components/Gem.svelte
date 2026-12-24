<script lang="ts">
  // The Soulgem mark: a cut gem made of level bars with a pulse running through
  // it, matching icons/icon.png.
  let { size = 34 }: { size?: number } = $props();
  const id = $props.id();
  const pulse = "-1,12.31 2,13.1 9.05,14.95 10.1,10.8 11.15,15.25 14.35,16.3 16,21.7 17.65,16.3 20.85,15.25 21.9,10.8 22.95,14.95 30,13.1 33,12.31";
  const bars = [
    ["M2 13.1 6.24 8.25V18.25Z", "var(--accent)"],
    ["M7.94 5.21 9 4h3.18v20.36L7.94 19.21Z", "color-mix(in oklch, var(--accent), var(--primary))"],
    ["M13.88 5.1h4.24v22.43L16 30.1 13.88 27.53Z", "var(--primary)"],
    ["M19.82 4H23l1.06 1.21v14L19.82 24.36Z", "color-mix(in oklch, var(--primary), var(--secondary))"],
    ["M30 13.1 25.76 8.25V18.25Z", "var(--secondary)"]
  ];
</script>

<svg width={size} height={size} viewBox="0 1 32 32" aria-hidden="true">
  <defs>
    <clipPath id="{id}-above"><polygon points="{pulse} 33,0 -1,0" /></clipPath>
    <mask id="{id}-cut" maskUnits="userSpaceOnUse" x="0" y="1" width="32" height="32">
      <rect y="1" width="32" height="32" fill="white" />
      <polyline points={pulse} fill="none" stroke="black" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" />
    </mask>
  </defs>
  <g mask="url(#{id}-cut)">
    {#each bars as [d, fill]}
      <path {d} {fill} opacity=".78" />
      <path {d} {fill} clip-path="url(#{id}-above)" />
    {/each}
  </g>
</svg>

<style>svg { flex: none; }</style>
