<script lang="ts">
  import ProgressRing from './ProgressRing.svelte';

  interface Props {
    label: string;
  }

  let { label }: Props = $props();
</script>

<div class="scrim" role="alertdialog" aria-modal="true" aria-label={label}>
  <div class="panel">
    <ProgressRing {label} size={28} />
    <p>{label}</p>
  </div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    background: var(--scrim);
  }
  .panel {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-3);
    min-width: 200px;
    padding: var(--space-4) var(--space-4);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--solid);
    box-shadow: 0 8px 32px rgb(0 0 0 / 0.3);
  }
  p {
    margin: 0;
    font-weight: 600;
  }
</style>
