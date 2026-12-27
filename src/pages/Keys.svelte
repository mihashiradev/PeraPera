<script lang="ts">
  import { onMount } from 'svelte';
  import { captureKey, onCapture } from '../lib/api';
  import { keyName, t } from '../lib/i18n.svelte';
  import Row from '../lib/Row.svelte';
  import { settings, type Mode } from '../lib/state.svelte';

  // Rust records the key: it sees those the browser does not report.
  const ids: Mode[] = ['double', 'hold', 'toggle', 'combo'];
  let capturing = $state<Mode | null>(null);
  let held = $state<string[]>([]);

  onMount(() => {
    const off = onCapture(({ keys, done }) => {
      if (!capturing) return;
      held = keys;
      if (!done) return;
      if (keys.length) settings.keys[capturing] = keys;
      capturing = null;
    });
    return () => {
      off.then((f) => f());
      cancel();
    };
  });

  function start(mode: Mode) {
    settings.mode = mode;
    held = [];
    capturing = mode;
    // Let the chosen mode save first: it decides whether to wait for one key or several.
    setTimeout(() => capturing && captureKey(true), 250);
  }

  function cancel() {
    if (!capturing) return;
    capturing = null;
    captureKey(false);
  }

  function pick(mode: Mode) {
    cancel();
    settings.mode = mode;
  }
</script>

<svelte:window onblur={cancel} />

<div class="page">
  <header>
    <h1>{t().keysTitle}</h1>
    <p>{t().keysText}</p>
  </header>

  <div class="modes" role="radiogroup" aria-label={t().keysTitle}>
    {#each ids as id}
      {const active = $derived(settings.mode === id)}
      <div class={['mode card', { active }]}>
        <button class="pick" role="radio" aria-checked={active} onclick={() => pick(id)}>
          <span class="keys">
            {#if capturing === id}
              {#if held.length}{#each held as k}<kbd>{keyName(k)}</kbd>{/each}{:else}<em>{id === 'combo' ? t().pressKeys : t().pressKey}</em>{/if}
            {:else}
              {#each settings.keys[id] as k}<kbd>{keyName(k)}</kbd>{/each}
              {#if id === 'double'}<b>× 2</b>{/if}
            {/if}
          </span>
          <h2>{t().modes[id].title}</h2>
          <span class="desc">{t().modes[id].text}</span>
        </button>
        <button class="link" onclick={() => (capturing === id ? cancel() : start(id))}>
          {capturing === id ? t().cancel : t().changeKey}
        </button>
      </div>
    {/each}
  </div>

  <div class="card">
    {#if settings.mode === 'double'}
      <Row title={t().interval} text={t().intervalHint}>
        <label class="range">
          <input type="range" min="150" max="500" step="10" bind:value={settings.interval} aria-label={t().interval} />
          <span>{settings.interval} {t().ms}</span>
        </label>
      </Row>
    {/if}
    <Row title={t().cancelDictation} text={t().cancelHint}><kbd>Esc</kbd></Row>
  </div>
</div>

<style>
  .modes { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .mode { display: grid; grid-template-rows: 1fr auto; }
  .mode.active { box-shadow: inset 0 0 0 2px var(--ink); }
  .pick { display: flex; flex-direction: column; align-items: flex-start; padding: 16px 16px 4px; border-radius: 10px; }
  .keys { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; min-height: 28px; margin-bottom: 12px; }
  .keys b { margin-left: 4px; font-weight: 500; color: var(--charcoal); }
  .keys em { font-style: normal; color: var(--muted); }
  .desc { margin-top: 2px; font-size: 13px; line-height: 1.4; }
  .link { justify-self: start; margin: 0 16px 12px; padding: 4px 0; color: #d63400; text-decoration: underline; text-underline-offset: 3px; }
  .range { display: flex; align-items: center; gap: 12px; }
  .range span { width: 52px; text-align: right; font-variant-numeric: tabular-nums; }
  input { width: 120px; accent-color: var(--ink); }
</style>
