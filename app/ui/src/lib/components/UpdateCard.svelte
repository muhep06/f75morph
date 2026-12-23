<script lang="ts">
  import { format, type Messages } from '../i18n';
  import type { UpdateInfo } from '../ipc/device';

  interface Props {
    update: UpdateInfo;
    t: Messages;
    installing: boolean;
    oninstall: () => void;
  }

  let { update, t, installing, oninstall }: Props = $props();
</script>

<section class="card update" aria-live="polite">
  <p>{format(t.update.ready, { version: update.version })}</p>
  <button type="button" disabled={installing} onclick={oninstall}>
    {installing ? t.update.installing : t.update.install}
  </button>
</section>

<style>
  .update {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    background: var(--surface);
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    padding: var(--space-3) var(--space-4);
  }
  p {
    margin: 0;
    font-weight: 600;
  }
  button {
    flex: none;
    min-height: 32px;
    padding: 0 var(--space-4);
    border: 0;
    border-radius: var(--radius);
    background: var(--accent);
    color: var(--on-accent);
    font: inherit;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
