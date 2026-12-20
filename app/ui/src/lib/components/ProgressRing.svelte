<script lang="ts">
  interface Props {
    label: string;
    size?: number;
  }

  let { label, size = 16 }: Props = $props();
</script>

<span class="ring" role="progressbar" aria-label={label} style:--size="{size}px"></span>

<style>
  .ring {
    display: inline-block;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    border: calc(var(--size) / 9) solid var(--border);
    border-top-color: var(--accent);
    border-right-color: var(--accent);
    animation: spin 0.9s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
