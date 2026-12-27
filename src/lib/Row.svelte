<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title, text, children }: { title: string; text?: string; children: Snippet } = $props();
</script>

<div class="row">
  <div>
    <h3>{title}</h3>
    {#if text}<p class="small muted">{text}</p>{/if}
  </div>
  {@render children()}
</div>

<style>
  .row { display: flex; align-items: center; justify-content: space-between; gap: 16px; min-height: 52px; padding: 9px 16px; }
  .row > div { min-width: 0; max-width: 46ch; }
  .row:not(:last-child) { border-bottom: 1px solid var(--stone); }
</style>
