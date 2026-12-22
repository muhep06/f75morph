<script lang="ts">
  import type { KeyDto, KeyMappingDto } from '../ipc/device';
  import type { Messages } from '../i18n';
  import Switch from './Switch.svelte';

  interface Props {
    mapping: KeyMappingDto;
    t: Messages;
    disabled: boolean;
    onchange: (next: KeyMappingDto) => void;
  }

  let { mapping, t, disabled, onchange }: Props = $props();
  const keys: KeyDto[] = [
    'leftControl',
    'leftShift',
    'leftOption',
    'leftCommand',
    'rightControl',
    'rightShift',
    'rightOption',
    'rightCommand',
    'capsLock',
    'menu',
  ];
  const id = `keymap-${Math.random().toString(36).slice(2)}`;
  const locked = $derived(disabled || !mapping.enabled);

  function pick(value: string): KeyDto | undefined {
    return keys.find((key) => key === value);
  }

  function choose(side: 'from' | 'to', value: string): void {
    const key = pick(value);
    if (key) onchange({ ...mapping, [side]: key });
  }
</script>

<div role="group" aria-labelledby="{id}-heading">
  <h3 id="{id}-heading">{t.keymap.heading}</h3>
  <Switch
    label={t.keymap.enabled}
    checked={mapping.enabled}
    {disabled}
    ontoggle={(enabled) => onchange({ ...mapping, enabled })}
  />
  <div class="row">
    <label for="{id}-from">{t.keymap.from}</label>
    <select
      id="{id}-from"
      value={mapping.from}
      disabled={locked}
      onchange={(e) => choose('from', e.currentTarget.value)}
    >
      {#each keys as key (key)}
        <option value={key} disabled={key === mapping.to}>{t.keys[key]}</option>
      {/each}
    </select>
  </div>
  <div class="row">
    <label for="{id}-to">{t.keymap.to}</label>
    <select
      id="{id}-to"
      value={mapping.to}
      disabled={locked}
      onchange={(e) => choose('to', e.currentTarget.value)}
    >
      {#each keys as key (key)}
        <option value={key} disabled={key === mapping.from}>{t.keys[key]}</option>
      {/each}
    </select>
  </div>
  <p class="hint">{t.keymap.hint}</p>
</div>

<style>
  h3 {
    font-size: 1rem;
    font-weight: 600;
    margin: 0 0 var(--space-2);
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) 0;
  }
  select {
    min-width: 12rem;
    padding: var(--space-1) var(--space-2);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }
  select:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }
  select:disabled {
    opacity: 0.5;
  }
  .hint {
    margin: var(--space-2) 0 0;
    font-size: 0.85rem;
    color: var(--muted);
  }
</style>
