<script lang="ts">
  import { dialog, type Dialog } from "../desk";
  import Details from "./Details.svelte";
  import EditInfo from "./EditInfo.svelte";
  import LyricsDialog from "./LyricsDialog.svelte";
  import Match from "./Match.svelte";
  import MusicBeeImport from "./MusicBeeImport.svelte";
  import PlaylistDialog from "./PlaylistDialog.svelte";
  import PlaylistEdit from "./PlaylistEdit.svelte";
  import TagEditor from "./TagEditor.svelte";

  // One dialog may already have replaced another by the time it has faded out.
  const closed = (which: Dialog) => () => dialog.update(now => now === which ? undefined : now);
</script>

{#if $dialog}
  {#key $dialog}
    {@const open = $dialog}
    {#if open.at === "playlist"}<PlaylistDialog ids={open.ids} done={open.done} closed={closed(open)} />
    {:else if open.at === "tags"}<TagEditor target={open.target} done={open.done} closed={closed(open)} />
    {:else if open.at === "edit"}<EditInfo ids={open.ids} cover={open.cover} done={open.done} closed={closed(open)} />
    {:else if open.at === "match"}<Match ids={open.ids} done={open.done} closed={closed(open)} />
    {:else if open.at === "details"}<Details id={open.id} closed={closed(open)} />
    {:else if open.at === "lyrics"}<LyricsDialog id={open.id} write={open.write} closed={closed(open)} />
    {:else if open.at === "musicbee"}<MusicBeeImport closed={closed(open)} />
    {:else}<PlaylistEdit mode={open.at} id={open.id} name={open.name} closed={closed(open)} />{/if}
  {/key}
{/if}
