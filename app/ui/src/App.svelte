<script lang="ts">
  import { onMount } from 'svelte';
  import ModePicker from './lib/components/ModePicker.svelte';
  import StatusCard from './lib/components/StatusCard.svelte';
  import SwitchButtons from './lib/components/SwitchButtons.svelte';
  import Switch from './lib/components/Switch.svelte';
  import { format, pickMessages } from './lib/i18n';
  import { DeviceStore } from './lib/stores/device.svelte';

  const t = pickMessages(navigator.language);
  const store = new DeviceStore();

  onMount(() => {
    document.documentElement.lang = navigator.language;
    void store.init();
  });
</script>

<main>
  <StatusCard state={store.state} {t} busy={store.busy} onrefresh={store.refresh} />

  <section class="card">
    <ModePicker
      legend={t.target.heading}
      value={store.state?.target ?? null}
      {t}
      disabled={store.busy || !store.state}
      onpick={store.setTarget}
    />
    <p class="hint">{t.target.hint}</p>
    <Switch
      label={t.auto}
      checked={store.state?.autoEnabled ?? false}
      disabled={store.busy || !store.state}
      ontoggle={store.setAuto}
    />
  </section>

  <section class="card">
    <SwitchButtons
      heading={t.switchNow}
      current={store.state?.link ? (store.state.mode ?? null) : null}
      {t}
      disabled={store.busy || !store.state?.link}
      onswitch={store.switchNow}
    />
  </section>

  <section class="card">
    <Switch
      label={t.autostart}
      checked={store.autostart}
      disabled={store.busy}
      ontoggle={store.setAutostart}
    />
  </section>

  <div class="footer" aria-live="polite">
    {#if store.error}
      <p class="error" role="alert">
        {format(t.error, { message: store.error.message })}
        <button type="button" onclick={store.retry}>{t.retry}</button>
      </p>
    {:else if store.busy}
      <p class="muted">{t.working}</p>
    {/if}
    <p class="muted small">{t.unofficial}</p>
  </div>
</main>

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
  }
  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-4);
  }
  .hint,
  .muted {
    color: var(--muted);
    margin: var(--space-2) 0 0;
  }
  .small {
    font-size: 0.8rem;
  }
  .error {
    color: var(--danger);
    margin: 0;
  }
  .error button {
    margin-left: var(--space-2);
  }
</style>
