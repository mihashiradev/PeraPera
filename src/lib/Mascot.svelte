<script lang="ts">
  // Pera, a chatty speech bubble. The mouth opens with loudness.
  let { level = 0, size = 120 }: { level?: number; size?: number } = $props();
  const open = $derived(3 + level * 25);
</script>

<svg viewBox="0 0 120 120" width={size} height={size} aria-hidden="true">
  <path
    d="M60 8c33 0 53 20 53 49 0 31-22 50-53 50-9 0-16-1-23-4l-20 8c-4 1-6-2-5-5l6-18C11 80 7 69 7 57 7 28 27 8 60 8Z"
    fill="#00c978" stroke="#343433" stroke-width="3" stroke-linejoin="round"
  />
  <circle cx="44" cy="46" r="4.5" fill="#121212" />
  <circle cx="76" cy="46" r="4.5" fill="#121212" />
  <path d="M44 62h32c0 {open * 0.62} -6 {open} -16 {open}s-16 {-open * 0.38} -16 {-open}Z" fill="#121212" stroke="#121212" stroke-width="3" stroke-linejoin="round" />
</svg>

<style>
  svg { display: block; flex: none; overflow: visible; }
</style>
