<script lang="ts">
  import FolderBranch from "./FolderBranch.svelte";
  import { commands } from "../bindings";
  import Icon from "./Icon.svelte";

  let { root, label, path, current, choose, revision, context }: {
    root: number; label: string; path: string; current: string | null;
    choose: (path: string) => void; revision: number;
    context: (event: MouseEvent, path: string) => void;
  } = $props();
  let expanded = $state(false);
  let children = $state.raw<string[]>();
  let failed = $state(false);
  $effect(() => {
    if (current && (!path || current.startsWith(path + "/"))) expanded = true;
  });
  $effect(() => {
    void revision;
    if (!expanded) return;
    let live = true;
    failed = false;
    commands.getChildren(root, path).then(result => {
      if (live) children = result;
    }).catch(() => { if (live) failed = true; });
    return () => { live = false; };
  });
</script>

<div class:active={current === path} role="group" oncontextmenu={event => context(event, path)}>
  <button class="arrow" aria-expanded={expanded} aria-label="Subfolders of {label}"
    onclick={() => expanded = !expanded}><Icon name={expanded ? "down" : "right"} /></button>
  <button class="name" title={label} onclick={() => { choose(path); expanded = true; }}>
    <Icon name="folder" /><span>{label}</span>
  </button>
</div>
{#if expanded}
  <section>
    {#if failed}<small>Couldn’t load folders</small>
    {:else if children}
      {#each children as child (child)}
        <FolderBranch {root} label={child} path={path ? `${path}/${child}` : child} {current} {choose} {revision} {context} />
      {:else}<small>No subfolders</small>{/each}
    {/if}
  </section>
{/if}

<style>
  div { display: flex; min-width: 112px; border-radius: 8px; }
  .active { background: color-mix(in srgb, var(--accent) 12%, transparent); }
  .active button { color: var(--accent); }
  .arrow { padding: 4px; }
  .name { flex: 1; min-width: 0; justify-content: start; padding-inline: 4px; }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  section { padding-left: 14px; }
  small { display: block; padding: 4px 12px; color: var(--muted); }
</style>
