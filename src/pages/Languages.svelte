<script lang="ts">
  import { onMount } from 'svelte';
  import { deleteModel, downloadModel, models, onDownload, type Pack } from '../lib/api';
  import { languageName, megabytes, t } from '../lib/i18n.svelte';
  import Row from '../lib/Row.svelte';
  import { problem, settings } from '../lib/state.svelte';
  import Switch from '../lib/Switch.svelte';

  const colors = ['#00c978', '#ffcd6c', '#64c6ff', '#ff58ae', '#ff3e00', '#00b2ff', '#9f4fff', '#ffbb26'];

  let packs = $state<Pack[]>([]);
  let progress = $state<Record<string, number>>({});
  const langs = $derived(packs.filter((p) => p.ready).flatMap((p) => p.langs));
  const active = $derived(langs.filter((l) => !settings.ignored.includes(l)));

  const reload = async () => (packs = await models());
  onMount(() => {
    reload();
    const off = onDownload((id, percent) => (progress[id] = percent));
    return () => off.then((f) => f());
  });

  const names = (pack: Pack) => pack.langs.map(languageName).join(', ');

  function toggle(lang: string) {
    if (settings.ignored.includes(lang)) settings.ignored = settings.ignored.filter((l) => l !== lang);
    else if (active.length > 1) settings.ignored = [...settings.ignored, lang];
  }

  async function run(pack: Pack) {
    if (pack.id in progress) return;
    if (!pack.ready) progress[pack.id] = 0;
    try {
      await (pack.ready ? deleteModel(pack.id) : downloadModel(pack.id));
    } catch (e) {
      problem.text = `${t().modelFailed}: ${e}`;
    }
    delete progress[pack.id];
    await reload();
    if (!langs.includes(settings.language)) settings.language = langs[0];
  }
</script>

<div class="page">
  <header>
    <h1>{t().languages}</h1>
    <p>{t().languagesText}</p>
  </header>

  <div class="card">
    <Row title={t().detect} text={t().detectHint}>
      <Switch bind:checked={settings.autoDetect} label={t().detect} />
    </Row>
    {#if settings.autoDetect}
      <div class="chips" role="group" aria-label={t().spoken}>
        <p class="small muted">{t().spokenHint}</p>
        {#each langs as lang}
          <button aria-pressed={active.includes(lang)} onclick={() => toggle(lang)}>{languageName(lang)}</button>
        {/each}
      </div>
    {:else}
      <Row title={t().dictationLanguage}>
        <select bind:value={settings.language} aria-label={t().dictationLanguage}>
          {#each langs as lang}<option value={lang}>{languageName(lang)}</option>{/each}
        </select>
      </Row>
    {/if}
  </div>

  <div class="section">
    <h2>{t().models}</h2>
    <div class="card">
      {#each packs as pack, i (pack.id)}
        <div class="pack">
          <svg viewBox="0 0 32 32" width="24" height="24" aria-hidden="true">
            <path d="M16 3c8 0 13 5 13 12s-5 12-13 12c-2 0-4 0-6-1l-5 2 1-5c-2-2-3-5-3-8C3 8 8 3 16 3Z" fill={colors[i % colors.length]} stroke="#343433" stroke-width="1.5" stroke-linejoin="round" />
          </svg>
          <h3>{names(pack)}</h3>
          <span class="small muted">{megabytes(pack.size)}</span>
          {#if pack.bundled}
            <span class="small muted builtin">{t().builtIn}</span>
          {:else}
            <button class="pill sand small" disabled={pack.id in progress} onclick={() => run(pack)}>
              {pack.id in progress ? `${progress[pack.id]}%` : pack.ready ? t().remove : t().download}
            </button>
          {/if}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .chips { display: flex; flex-wrap: wrap; gap: 6px; padding: 10px 16px 14px; }
  .chips p { flex-basis: 100%; margin-bottom: 2px; }
  .chips button { padding: 4px 12px; border-radius: 9999px; box-shadow: inset 0 0 0 1px #cfcbc4; font-size: 13px; color: var(--muted); }
  .chips button[aria-pressed='true'] { background: var(--ink); box-shadow: none; color: var(--white); }
  .pack { display: grid; grid-template-columns: 24px 1fr auto 90px; align-items: center; gap: 12px; min-height: 46px; padding: 8px 16px; }
  .pack:not(:last-child) { border-bottom: 1px solid var(--stone); }
  .pack span, .pack button { font-variant-numeric: tabular-nums; }
  .builtin { text-align: center; }
</style>
