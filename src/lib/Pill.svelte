<script lang="ts">
  import Mascot from './Mascot.svelte';
  import type { Wave as WaveKind } from './state.svelte';
  import Wave from './Wave.svelte';

  let { level, text = '', wave, showText }: { level: number; text?: string; wave: WaveKind; showText: boolean } = $props();
</script>

<div class="bar">
  <Mascot size={30} {level} />
  <Wave {level} kind={wave} />
  {#if showText && text}
    <!-- bdi inside an rtl line: the start is cut off, the latest words stay visible -->
    <span class="text"><bdi dir="ltr">{text}</bdi></span>
  {/if}
</div>

<style>
  .bar {
    display: inline-flex;
    align-items: center;
    gap: 12px;
    max-width: 100%;
    height: 48px;
    padding: 0 18px 0 10px;
    border-radius: 9999px;
    background: var(--ink);
    color: var(--canvas);
  }
  .text {
    min-width: 0;
    max-width: 260px;
    overflow: hidden;
    direction: rtl;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 15px;
  }
</style>
