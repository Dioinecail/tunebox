<script lang="ts">
  import { commands, type SoulseekProblem } from "../bindings";
  import { soulseek } from "../soulseek";
  import Icon from "./Icon.svelte";

  const problems: Record<SoulseekProblem, string> = {
    Password: "The password is wrong, or someone else already has this name.",
    Name: "Soulseek doesn’t allow this name. Try another one.",
    Full: "Soulseek is full right now. Try again in a few minutes.",
    Refused: "Soulseek turned the sign-in down. Try again later.",
    NoAnswer: "Soulseek didn’t answer. Check your internet connection and try again."
  };
  let name = $state($soulseek?.name ?? "");
  let password = $state("");
  let remember = $state(true);
  let odd = $state(false);
  let busy = $derived($soulseek?.connection === "Connecting");
  let problem = $derived(busy ? "" : odd ? "A name has 1 to 30 plain letters, digits or signs." : $soulseek?.problem ? problems[$soulseek.problem] : "");

  async function enter(event: SubmitEvent) {
    event.preventDefault();
    odd = !await commands.soulseekSignIn(name, password, remember);
  }
</script>

<div class="door">
  <form onsubmit={enter}>
    <h2>Sign in to Soulseek</h2>
    <p>Search what other people share and download it straight into your library. Use the name and password you have in SoulseekQt. You only do this once.</p>
    <label class="field">Name<input type="text" bind:value={name} disabled={busy} autocomplete="off" spellcheck="false" maxlength="30" required /></label>
    <label class="field">Password<input type="password" bind:value={password} disabled={busy} autocomplete="off" maxlength="200" required /></label>
    <label class="tick"><input type="checkbox" bind:checked={remember} disabled={busy} />Stay signed in</label>
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    <button class="primary" disabled={busy || !name.trim() || !password}>{busy ? "Signing in…" : "Sign in"}</button>
  </form>
  <ul>
    <li><Icon name="person" /><span><strong>No account yet?</strong>A name nobody has becomes your new account as soon as you sign in. Check the spelling: a lost password can’t be sent to you.</span></li>
    <li><Icon name="lock" /><span><strong>Use a password of its own</strong>Soulseek sends it without encryption. Windows keeps it safe on this computer.</span></li>
    <li><Icon name="sound" /><span><strong>One place at a time</strong>Signing in here signs SoulseekQt out if it uses the same account.</span></li>
    <li><Icon name="web" /><span><strong>Windows may ask about the network</strong>Allow it, and Soulgem reaches more people.</span></li>
  </ul>
</div>

<style>
  .door { display: grid; grid-template-columns: minmax(280px, 400px) minmax(240px, 420px); gap: 28px 56px; align-content: center; justify-content: center; flex: 1; min-height: 0; overflow: auto; padding: 12px 4px 28px; container-type: normal; }
  form { display: grid; gap: 14px; align-content: center; }
  p { margin: 0; font-size: 14px; }
  form > p:first-of-type { margin: -4px 0 4px; }
  .tick { display: flex; align-items: center; gap: 9px; font-size: 14px; }
  .tick input { margin: 0; }
  .problem { color: var(--warn); }
  .primary { justify-self: start; min-width: 132px; }
  ul { display: grid; gap: 18px; align-content: center; margin: 0; padding: 26px 28px; list-style: none; border-radius: 22px; background: linear-gradient(var(--panel)); border: 1px solid var(--line); }
  li { display: flex; gap: 14px; font-size: 13px; line-height: 1.5; color: var(--muted); }
  li :global(svg) { margin-top: 1px; color: var(--text); }
  strong { display: block; font-size: 14px; font-weight: 640; color: var(--text); }
  @media(max-width: 980px) { .door { grid-template-columns: minmax(0, 440px); align-content: start; } }
</style>
