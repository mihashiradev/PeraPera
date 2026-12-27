<script lang="ts">
  import { onMount } from 'svelte';
  import { accessibility } from './lib/api';
  import Mascot from './lib/Mascot.svelte';
  import { t } from './lib/i18n.svelte';
  import { connectSettings, problem, settings } from './lib/state.svelte';
  import General from './pages/General.svelte';
  import Keys from './pages/Keys.svelte';
  import Languages from './pages/Languages.svelte';
  import OverlayPage from './pages/OverlayPage.svelte';

  const pages = [
    { id: 'keys', title: () => t().hotkeys, view: Keys },
    { id: 'overlay', title: () => t().overlay, view: OverlayPage },
    { id: 'languages', title: () => t().languages, view: Languages },
    { id: 'general', title: () => t().general, view: General },
  ];
  let current = $state.raw(pages[0]);
  const View = $derived(current.view);

  connectSettings();
  $effect(() => void (document.documentElement.lang = settings.ui));

  // macOS: hotkeys and typing need a permission granted in another window, so keep asking.
  let allowed = $state(true);
  onMount(() => {
    const check = async () => (allowed = await accessibility(false));
    check();
    const id = setInterval(() => !allowed && check(), 1500);
    return () => clearInterval(id);
  });
</script>

<div class="shell">
  <nav aria-label={t().sections}>
    <span class="logo"><Mascot size={24} level={0.4} />PeraPera</span>
    <div class="tabs">
      {#each pages as page}
        <button class={{ active: page === current }} aria-current={page === current ? 'page' : undefined} onclick={() => (current = page)}>
          {page.title()}
        </button>
      {/each}
    </div>
  </nav>
  {#key current}
    <main>
      {#if !allowed}
        <div class="alert">
          <p>{t().needAccess}</p>
          <button class="pill small" onclick={() => accessibility(true)}>{t().allow}</button>
        </div>
      {/if}
      {#if problem.text}
        <div class="alert" role="alert">
          <p>{problem.text}</p>
          <button class="pill sand small" onclick={() => (problem.text = '')}>{t().ok}</button>
        </div>
      {/if}
      <View />
    </main>
  {/key}
</div>

<style>
  .shell { display: grid; grid-template-rows: auto 1fr; height: 100%; }
  nav { display: grid; grid-template-columns: 1fr auto; align-items: center; padding: 12px 20px; }
  .logo { display: flex; align-items: center; gap: 8px; font: 500 17px/1 var(--display); letter-spacing: -0.02em; color: var(--ink); }
  .tabs { display: flex; gap: 2px; }
  .tabs button { padding: 6px 11px; border-radius: 10px; font-size: 14px; color: var(--muted); }
  .tabs button:hover { color: var(--ink); }
  .tabs button.active { background: var(--stone); color: var(--ink); font-weight: 500; }
  main { overflow-y: auto; }
  .alert { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin: 4px 20px 8px; padding: 12px 16px; border-radius: 10px; background: #ffeccb; color: var(--ink); }
</style>
