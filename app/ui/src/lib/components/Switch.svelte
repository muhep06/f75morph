<script lang="ts">
  interface Props {
    label: string;
    checked: boolean;
    disabled?: boolean;
    ontoggle: (checked: boolean) => void;
  }

  let { label, checked, disabled = false, ontoggle }: Props = $props();
</script>

<label class="switch">
  <span>{label}</span>
  <input
    type="checkbox"
    role="switch"
    {checked}
    {disabled}
    onchange={(e) => ontoggle(e.currentTarget.checked)}
  />
</label>

<style>
  .switch {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: var(--space-2) 0;
  }
  /* Drawn as a toggle like the OS settings apps; still a real checkbox for keyboard and AT. */
  input {
    appearance: none;
    position: relative;
    width: 40px;
    height: 20px;
    margin: 0;
    border-radius: 10px;
    border: 1px solid var(--control-stroke);
    background: transparent;
    transition: background 0.15s;
  }
  input::after {
    content: '';
    position: absolute;
    top: 3px;
    left: 3px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--control-stroke);
    transition:
      transform 0.15s,
      width 0.1s,
      height 0.1s;
  }
  input:checked {
    background: var(--accent);
    border-color: var(--accent);
  }
  input:checked::after {
    background: var(--on-accent);
    transform: translateX(20px);
  }
  input:not(:disabled):hover::after {
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
  }
  input:disabled {
    opacity: 0.5;
  }
</style>
