<script lang="ts">
  const groups = [
    ["Playback", [
      [["Space"], "Play or pause"],
      [["Ctrl", "←"], "Previous song"],
      [["Ctrl", "→"], "Next song"],
      [["1", "–", "9"], "Speed dial on Home"]
    ]],
    ["Window", [
      [["Ctrl", ","], "Settings"],
      [["L"], "Lyrics"],
      [["M"], "Compact player, miniplayer and back"]
    ]],
    ["Visualizer", [
      [["V"], "Next visualizer"],
      [["C"], "Next colors"]
    ]],
    ["In the visualizer’s full window", [
      [["F"], "Hide everything else"],
      [["D"], "Record or square cover"],
      [["T"], "Tracklist"],
      [["↑", "↓"], "Volume"],
      [["Esc"], "Back"]
    ]]
  ] as const;
</script>

{#each groups as [name, keys]}
  <section>
    <h3>{name}</h3>
    <dl>
      {#each keys as [press, use]}
        <div><dt>{use}</dt><dd>{#each press as key}{#if key === "–"}<span>to</span>{:else}<kbd>{key}</kbd>{/if}{/each}</dd></div>
      {/each}
    </dl>
  </section>
{/each}

<style>
  dl { display: grid; gap: 4px; margin: 0; }
  dl div { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 34px; }
  dt { color: var(--muted); }
  dd { display: flex; flex: none; align-items: center; gap: 5px; margin: 0; }
  dd span { color: var(--faint); font-size: 13px; }
  kbd { min-width: 16px; padding: 4px 8px; border: 1px solid var(--line); border-bottom-width: 2px; border-radius: 8px; background: var(--field); color: var(--text); font: 620 13px/1.35 var(--font); text-align: center; }
</style>
