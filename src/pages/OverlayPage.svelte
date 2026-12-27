<script lang="ts">
  import { onMount } from 'svelte';
  import { previewOverlay } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import Pill from '../lib/Pill.svelte';
  import Row from '../lib/Row.svelte';
  import { settings, type Anchor, type Wave as WaveKind } from '../lib/state.svelte';
  import Switch from '../lib/Switch.svelte';
  import { speechLevel } from '../lib/speech';
  import Wave from '../lib/Wave.svelte';

  const anchors: Anchor[] = ['top-left', 'top', 'top-right', 'bottom-left', 'bottom', 'bottom-right'];
  const waves: WaveKind[] = ['bars', 'line', 'dots'];

  let level = $state(0);
  let onScreen = $state(false);

  onMount(() => {
    const id = setInterval(() => (level = speechLevel(performance.now())), 60);
    return () => {
      clearInterval(id);
      if (onScreen) previewOverlay(false);
    };
  });

  function toggle() {
    onScreen = !onScreen;
    previewOverlay(onScreen);
  }
</script>

<div class="page">
  <header>
    <h1>{t().overlayTitle}</h1>
    <p>{t().overlayText}</p>
  </header>

  <div class="section">
    <div class="screen" role="radiogroup" aria-label={t().position}>
      {#each anchors as a}
        <button role="radio" class={a} aria-checked={settings.anchor === a} aria-label={t().anchors[a]} title={t().anchors[a]} onclick={() => (settings.anchor = a)}></button>
      {/each}
      <div class="preview {settings.anchor}">
        <Pill {level} text={t().sample} wave={settings.wave} showText={settings.showText} />
      </div>
    </div>
    <div class="under">
      <span class="small muted">{t().anchors[settings.anchor]}</span>
      <button class="pill sand small" onclick={toggle}>{onScreen ? t().hidePreview : t().showPreview}</button>
    </div>
  </div>

  <div class="section">
    <h2>{t().wave}</h2>
    <div class="waves" role="radiogroup" aria-label={t().wave}>
      {#each waves as w}
        <button class="card" role="radio" aria-checked={settings.wave === w} onclick={() => (settings.wave = w)}>
          <Wave {level} kind={w} />
          {t().waves[w]}
        </button>
      {/each}
    </div>
  </div>

  <div class="card">
    <Row title={t().showText} text={t().showTextHint}>
      <Switch bind:checked={settings.showText} label={t().showText} />
    </Row>
  </div>
</div>

<style>
  .screen { position: relative; height: 200px; border-radius: 10px; background: var(--stone); overflow: hidden; }
  .screen button { position: absolute; width: 33.33%; height: 50%; }
  .screen button::after { content: ''; position: absolute; width: 56px; height: 10px; border-radius: 9999px; border: 1.5px dashed #a8a49c; }
  .screen button:hover::after { background: var(--white); border-style: solid; }
  .screen button[aria-checked='true']::after { display: none; }
  .screen button:focus-visible { outline-offset: -4px; }

  .screen button[class^='top'] { top: 0; }
  .screen button[class^='bottom'] { bottom: 0; }
  .screen button[class^='top']::after { top: 21px; }
  .screen button[class^='bottom']::after { bottom: 21px; }
  .screen .top-left, .screen .bottom-left { left: 0; }
  .screen .top, .screen .bottom { left: 33.33%; }
  .screen .top-right, .screen .bottom-right { right: 0; }
  .screen button[class*='left']::after { left: 24px; }
  .screen button[class*='right']::after { right: 24px; }
  .screen button.top::after, .screen button.bottom::after { left: calc(50% - 28px); }

  /* A miniature screen: the real overlay is larger. */
  .preview { position: absolute; zoom: 0.6; pointer-events: none; }
  .preview[class*='top'] { top: 16px; }
  .preview[class*='bottom'] { bottom: 16px; }
  .preview.top, .preview.bottom { left: 0; right: 0; text-align: center; }
  .preview.top-left, .preview.bottom-left { left: 16px; }
  .preview.top-right, .preview.bottom-right { right: 16px; }

  .under { display: flex; align-items: center; justify-content: space-between; }
  .waves { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .waves button { display: grid; justify-items: center; gap: 8px; padding: 14px 12px 10px; color: var(--charcoal); }
  .waves button[aria-checked='true'] { box-shadow: inset 0 0 0 2px var(--ink); }
</style>
