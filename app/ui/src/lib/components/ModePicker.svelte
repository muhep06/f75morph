<script lang="ts">
  import type { ModeDto } from '../ipc/device';
  import type { Messages } from '../i18n';

  interface Props {
    legend: string;
    value: ModeDto | null;
    t: Messages;
    disabled: boolean;
    onpick: (mode: ModeDto) => void;
  }

  let { legend, value, t, disabled, onpick }: Props = $props();
  const modes: ModeDto[] = ['windows', 'mac', 'android'];
  const name = `mode-${Math.random().toString(36).slice(2)}`;
</script>

<fieldset {disabled}>
  <legend>{legend}</legend>
  <div class="options">
    {#each modes as mode (mode)}
      <label class={{ selected: value === mode }}>
        <input
          type="radio"
          {name}
          value={mode}
          checked={value === mode}
          onchange={() => onpick(mode)}
        />
        {t.mode[mode]}
      </label>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    border: none;
    margin: 0;
    padding: 0;
  }
  legend {
    font-weight: 600;
    margin-bottom: var(--space-2);
  }
  .options {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-2);
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-2) var(--space-3);
    background: var(--surface);
    cursor: pointer;
  }
  label.selected {
    border-color: var(--accent);
    font-weight: 600;
  }
  label:has(input:focus-visible) {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
  /* WinUI radio: outlined ring, accent-filled when checked with an on-accent dot. */
  input {
    appearance: none;
    width: 18px;
    height: 18px;
    margin: 0;
    flex: none;
    border-radius: 50%;
    border: 1px solid var(--control-stroke);
    display: grid;
    place-content: center;
  }
  input::after {
    content: '';
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--on-accent);
    transform: scale(0);
    transition: transform 0.1s;
  }
  input:checked {
    background: var(--accent);
    border-color: var(--accent);
  }
  input:checked::after {
    transform: scale(1);
  }
</style>
