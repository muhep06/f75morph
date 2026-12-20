<script lang="ts">
  import type { DeviceState } from '../ipc/device';
  import type { Messages } from '../i18n';
  import ProgressRing from './ProgressRing.svelte';

  interface Props {
    state: DeviceState | null;
    t: Messages;
    refreshing: boolean;
    onrefresh: () => void;
  }

  let { state, t, refreshing, onrefresh }: Props = $props();

  const linkText = $derived(state?.link ? t.link[state.link] : t.status.notConnected);
  const modeText = $derived(
    state?.link && state.mode ? t.mode[state.mode] : state?.link ? t.status.unknown : '—',
  );
  const problemText = $derived(
    state?.problem === 'notAnswering'
      ? t.status.notAnswering
      : state?.problem === 'unreachable'
        ? t.status.unreachable
        : null,
  );
</script>

<section class="card" aria-labelledby="status-heading">
  <div class="row">
    <h2 id="status-heading">{t.status.heading}</h2>
    {#if refreshing}
      <ProgressRing label={t.status.refresh} />
    {:else}
      <button type="button" class="link" onclick={onrefresh}>{t.status.refresh}</button>
    {/if}
  </div>
  <p class="value" aria-live="polite">{linkText}</p>
  <!-- One line for mode or problem, so the window never changes height. -->
  {#if problemText}
    <p class="line problem" role="status" title={problemText}>{problemText}</p>
  {:else}
    <p class="line muted">
      {t.status.mode}: <strong>{modeText}</strong>
    </p>
  {/if}
</section>

<style>
  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-4);
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    min-height: 28px;
  }
  h2 {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--muted);
    margin: 0;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .value {
    font-size: 1.15rem;
    font-weight: 600;
    margin: var(--space-2) 0 0;
  }
  .line {
    margin: var(--space-1) 0 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .muted {
    color: var(--muted);
  }
  .problem {
    color: var(--danger);
  }
  .link {
    background: none;
    border: none;
    color: var(--accent);
    cursor: pointer;
    padding: var(--space-1);
  }
</style>
