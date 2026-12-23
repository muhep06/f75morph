<script lang="ts">
  import { onMount } from 'svelte';
  import Applying from './lib/components/Applying.svelte';
  import KeyMapCard from './lib/components/KeyMapCard.svelte';
  import ModePicker from './lib/components/ModePicker.svelte';
  import Permission from './lib/components/Permission.svelte';
  import StatusCard from './lib/components/StatusCard.svelte';
  import SwitchButtons from './lib/components/SwitchButtons.svelte';
  import Switch from './lib/components/Switch.svelte';
  import Toast from './lib/components/Toast.svelte';
  import UpdateCard from './lib/components/UpdateCard.svelte';
  import { format, pickMessages } from './lib/i18n';
  import { AccessStore } from './lib/stores/access.svelte';
  import { DeviceStore } from './lib/stores/device.svelte';
  import { KeyMapStore } from './lib/stores/keymap.svelte';
  import { UpdateStore } from './lib/stores/update.svelte';

  const t = pickMessages(navigator.language);
  const store = new DeviceStore();
  const access = new AccessStore();
  const keymap = new KeyMapStore();
  const updates = new UpdateStore();
  /** There the window drops down from the menu bar with no title bar; see window.rs. */
  const mac = navigator.userAgent.includes('Mac OS X');
  const errorText = $derived(store.error ? format(t.error, { message: store.error.message }) : '');
  const updateErrorText = $derived(
    updates.error ? format(t.error, { message: updates.error.message }) : '',
  );
  const keymapErrorText = $derived(
    keymap.error ? format(t.error, { message: keymap.error.message }) : '',
  );

  onMount(() => {
    document.documentElement.lang = navigator.language;
    void store.init();
    void access.init();
    void keymap.init();
    void updates.init();
  });
</script>

{#if mac}
  <div class="titlebar">{t.title}</div>
{/if}

{#if access.blocked}
  <main class={{ mac }}>
    <Permission {access} {t} />
  </main>
{:else if access.atStart}
  <main class={{ mac }}>
    {#if updates.update}
      <UpdateCard
        update={updates.update}
        {t}
        installing={updates.installing}
        oninstall={updates.install}
      />
    {/if}
    <StatusCard state={store.state} {t} refreshing={store.refreshing} onrefresh={store.refresh} />

    <section class="card">
      <ModePicker
        legend={t.target.heading}
        value={store.state?.target ?? null}
        {t}
        disabled={!store.state}
        onpick={store.setTarget}
      />
      <p class="hint">{t.target.hint}</p>
      <Switch
        label={t.auto}
        checked={store.state?.autoEnabled ?? false}
        disabled={!store.state}
        ontoggle={store.setAuto}
      />
    </section>

    <section class="card">
      <SwitchButtons
        heading={t.switchNow}
        current={store.state?.link ? (store.state.mode ?? null) : null}
        {t}
        disabled={!store.state?.link}
        onswitch={store.switchNow}
      />
    </section>

    {#if keymap.mapping}
      <section class="card">
        <KeyMapCard
          mapping={keymap.mapping}
          {t}
          disabled={keymap.saving}
          onchange={keymap.update}
        />
      </section>
    {/if}

    <section class="card">
      <Switch label={t.autostart} checked={store.autostart} ontoggle={store.setAutostart} />
    </section>

    <p class="note">{t.unofficial}</p>
  </main>
{/if}

{#if store.error}
  <Toast
    message={errorText}
    action={{ label: t.retry, run: store.retry }}
    close={{ label: t.close, run: store.dismiss }}
  />
{/if}

{#if keymap.error}
  <Toast
    message={keymapErrorText}
    action={{ label: t.retry, run: keymap.retry }}
    close={{ label: t.close, run: keymap.dismiss }}
  />
{/if}

{#if updates.error}
  <Toast
    message={updateErrorText}
    action={{ label: t.retry, run: updates.install }}
    close={{ label: t.close, run: updates.dismiss }}
  />
{/if}

{#if store.applying}
  <Applying label={t.applying} />
{/if}

<style>
  /* The window has a fixed size; the cards scroll under the title strip, without bounce. */
  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    max-height: 100vh;
    overflow-y: auto;
    overscroll-behavior: none;
    /* A permanent bar (macOS with a mouse) would eat into the right margin. */
    scrollbar-width: none;
  }
  main::-webkit-scrollbar {
    display: none;
  }
  main.mac {
    padding-top: var(--space-2);
    max-height: calc(100vh - var(--titlebar));
  }
  .titlebar {
    height: var(--titlebar);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--muted);
  }
  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: var(--space-4);
  }
  .hint {
    color: var(--muted);
    margin: var(--space-2) 0 0;
  }
  .note {
    color: var(--muted);
    font-size: 0.8rem;
    margin: 0;
  }
</style>
