<script lang="ts">
  import type { Messages } from '../i18n';
  import type { AccessStore } from '../stores/access.svelte';

  interface Props {
    access: AccessStore;
    t: Messages;
  }

  let { access, t }: Props = $props();
  const granted = $derived(access.now === 'granted');
</script>

<section class="permission" aria-labelledby="permission-heading">
  <h1 id="permission-heading">{t.access.heading}</h1>
  <p>{t.access.why}</p>
  <p class="muted">{t.access.privacy}</p>

  {#if granted}
    <p>{t.access.granted}</p>
    <button type="button" class="primary" onclick={access.restart}>{t.access.restart}</button>
  {:else}
    <button type="button" class="primary" onclick={access.request}>{t.access.open}</button>
    {#if access.asked}
      <p class="muted">{t.access.steps}</p>
    {/if}
  {/if}
</section>

<style>
  .permission {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
  }
  h1 {
    font-size: 1.15rem;
    font-weight: 600;
    margin: 0;
  }
  p {
    margin: 0;
    line-height: 1.45;
  }
  .muted {
    color: var(--muted);
  }
  .primary {
    align-self: flex-start;
    background: var(--accent);
    color: var(--on-accent);
    border: none;
    border-radius: 6px;
    padding: 6px 16px;
  }
  .primary:hover {
    filter: brightness(1.08);
  }
</style>
