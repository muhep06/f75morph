<script lang="ts">
  import type { DeviceState } from '../ipc/device';
  import type { Messages } from '../i18n';

  interface Props {
    state: DeviceState | null;
    t: Messages;
    busy: boolean;
    onrefresh: () => void;
  }

  let { state, t, busy, onrefresh }: Props = $props();

  const linkText = $derived(state?.link ? t.link[state.link] : t.status.notConnected);
  const modeText = $derived(state?.mode ? t.mode[state.mode] : t.status.unknown);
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
    <button type="button" class="link" onclick={onrefresh} disabled={busy}
      >{t.status.refresh}</button
    >
  </div>
  <p class="value" aria-live="polite">{linkText}</p>
  {#if state?.link}
    <p class="muted">{t.status.mode}: <strong>{modeText}</strong></p>
  {/if}
  {#if problemText}
    <p class="problem" role="status">{problemText}</p>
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
  .muted {
    color: var(--muted);
    margin: var(--space-1) 0 0;
  }
  .problem {
    color: var(--danger);
    margin: var(--space-2) 0 0;
  }
  .link {
    background: none;
    border: none;
    color: var(--accent);
    cursor: pointer;
    padding: var(--space-1);
  }
  .link:disabled {
    color: var(--muted);
    cursor: default;
  }
</style>
