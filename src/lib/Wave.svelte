<script lang="ts">
  import type { Wave } from './state.svelte';

  let { level, kind = 'bars' }: { level: number; kind?: Wave } = $props();

  const COUNT = 14;
  // The latest sound is on the right, older values move left.
  let history = $state<number[]>(Array(COUNT).fill(0));

  $effect(() => {
    const id = setInterval(() => (history = [...history.slice(1), level]), 60);
    return () => clearInterval(id);
  });

  const line = $derived.by(() => {
    const step = 84 / (COUNT - 1);
    const pts = history.map((v, i) => [i * step, 12 + (i % 2 ? -1 : 1) * v * 10]);
    let d = `M${pts[0][0]} ${pts[0][1]}`;
    for (let i = 1; i < pts.length; i++) {
      const mid = (pts[i - 1][0] + pts[i][0]) / 2;
      d += ` C${mid} ${pts[i - 1][1]} ${mid} ${pts[i][1]} ${pts[i][0]} ${pts[i][1]}`;
    }
    return d;
  });
</script>

<svg viewBox="0 0 84 24" width="84" height="24" aria-hidden="true">
  {#if kind === 'line'}
    <path d={line} fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" />
  {:else if kind === 'dots'}
    {#each history as v, i}
      <circle cx={3 + i * 6} cy="12" r={1 + v * 2} fill="currentColor" />
    {/each}
  {:else}
    {#each history as v, i}
      <rect x={1 + i * 6} y={12 - (1.5 + v * 10)} width="3.5" height={3 + v * 20} rx="1.75" fill="currentColor" />
    {/each}
  {/if}
</svg>

<style>
  svg { display: block; flex: none; }
</style>
