<script lang="ts">
  interface Action {
    label: string;
    run: () => void;
  }

  interface Props {
    message: string;
    action?: Action;
    close?: Action;
  }

  let { message, action, close }: Props = $props();
</script>

<div class="toast" role="alert">
  <p title={message}>{message}</p>
  {#if action}
    <button type="button" class="action" onclick={action.run}>{action.label}</button>
  {/if}
  {#if close}
    <button type="button" class="close" aria-label={close.label} onclick={close.run}>✕</button>
  {/if}
</div>

<style>
  .toast {
    position: fixed;
    left: var(--space-4);
    right: var(--space-4);
    bottom: var(--space-4);
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border: 1px solid var(--danger);
    border-radius: var(--radius);
    background: var(--solid);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
    animation: rise 150ms ease-out;
  }
  p {
    flex: 1;
    margin: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  p {
    color: var(--danger);
  }
  button {
    flex: none;
    border: none;
    background: none;
    cursor: pointer;
  }
  .action {
    color: var(--accent);
    font-weight: 600;
  }
  .close {
    color: var(--muted);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .toast {
      animation: none;
    }
  }
</style>
