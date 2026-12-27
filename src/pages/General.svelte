<script lang="ts">
  import { onMount } from 'svelte';
  import { autostart, elevated, microphones, restartElevated, type Microphone } from '../lib/api';
  import { seconds, t, UI_LANGUAGES } from '../lib/i18n.svelte';
  import Row from '../lib/Row.svelte';
  import { problem, settings } from '../lib/state.svelte';
  import Switch from '../lib/Switch.svelte';

  let devices = $state<Microphone[]>([]);
  let startsWithSystem = $state(false);
  let admin = $state<boolean | null>(null);

  onMount(async () => {
    startsWithSystem = await autostart.get();
    admin = await elevated();
    devices = await microphones();
  });

  const setAutostart = (value: boolean) =>
    autostart.set(value).catch((e) => {
      startsWithSystem = !value;
      problem.text = `${t().autostartFailed}: ${e}`;
    });
</script>

<div class="page">
  <header><h1>{t().general}</h1></header>

  <div class="section">
    <h2>{t().insert}</h2>
    <div class="insert" role="radiogroup" aria-label={t().insert}>
      <button class="card" role="radio" aria-checked={settings.insert === 'live'} onclick={() => (settings.insert = 'live')}>
        <h3>{t().live}</h3>
        <span class="small">{t().liveHint}</span>
      </button>
      <button class="card" role="radio" aria-checked={settings.insert === 'sentence'} onclick={() => (settings.insert = 'sentence')}>
        <h3>{t().sentence}</h3>
        <span class="small">{t().sentenceHint}</span>
      </button>
    </div>
  </div>

  <div class="section">
    <h2>{t().recording}</h2>
    <div class="card">
      <Row title={t().microphone}>
        <select bind:value={settings.microphone} aria-label={t().microphone}>
          <option value="">{t().systemDefault}</option>
          {#each devices as d}<option value={d.id}>{d.name}</option>{/each}
          {#if settings.microphone && !devices.some((d) => d.id === settings.microphone)}
            <option value={settings.microphone}>{t().disconnected}</option>
          {/if}
        </select>
      </Row>
      <Row title={t().silence}>
        <select bind:value={settings.silence} aria-label={t().silence}>
          <option value={0}>{t().never}</option>
          {#each [3, 5, 10] as n}<option value={n}>{seconds(n)}</option>{/each}
        </select>
      </Row>
    </div>
  </div>

  <div class="section">
    <h2>{t().app}</h2>
    <div class="card">
      <Row title={t().uiLanguage}>
        <select bind:value={settings.ui} aria-label={t().uiLanguage}>
          {#each Object.entries(UI_LANGUAGES) as [id, name]}<option value={id}>{name}</option>{/each}
        </select>
      </Row>
      <Row title={t().autostart}>
        <Switch bind:checked={startsWithSystem} label={t().autostart} onchange={setAutostart} />
      </Row>
      {#if admin !== null}
        <Row title={t().admin} text={admin ? t().adminOn : t().adminHint}>
          {#if !admin}<button class="pill sand small" onclick={restartElevated}>{t().restart}</button>{/if}
        </Row>
      {/if}
      <Row title={t().lowCpu} text={t().lowCpuHint}>
        <Switch bind:checked={settings.lowCpu} label={t().lowCpu} />
      </Row>
    </div>
  </div>
</div>

<style>
  .insert { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .insert button { display: grid; align-content: start; gap: 4px; padding: 14px 16px; }
  .insert button[aria-checked='true'] { box-shadow: inset 0 0 0 2px var(--ink); }
</style>
