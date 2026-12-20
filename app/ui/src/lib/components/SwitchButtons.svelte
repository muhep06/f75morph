<script lang="ts">
  import type { ModeDto } from '../ipc/device';
  import type { Messages } from '../i18n';

  interface Props {
    heading: string;
    current: ModeDto | null;
    t: Messages;
    disabled: boolean;
    onswitch: (mode: ModeDto) => void;
  }

  let { heading, current, t, disabled, onswitch }: Props = $props();
  const modes: ModeDto[] = ['windows', 'mac', 'android'];
</script>

<div role="group" aria-labelledby="switch-heading">
  <h3 id="switch-heading">{heading}</h3>
  <div class="buttons">
    {#each modes as mode (mode)}
      <button
        type="button"
        class={{ active: current === mode }}
        aria-pressed={current === mode}
        disabled={disabled || current === mode}
        onclick={() => onswitch(mode)}
      >
        {t.mode[mode]}
      </button>
    {/each}
  </div>
</div>

<style>
  h3 {
    font-size: 1rem;
    font-weight: 600;
    margin: 0 0 var(--space-2);
  }
  .buttons {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-2);
  }
  button {
    padding: var(--space-3);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    font-weight: 600;
    cursor: pointer;
  }
  button:not(:disabled):hover {
    background: var(--surface-hover);
  }
  button:not(:disabled):active {
    opacity: 0.8;
  }
  button.active {
    border-color: var(--accent);
    cursor: default;
  }
  button:disabled:not(.active) {
    opacity: 0.5;
    cursor: default;
  }
</style>
