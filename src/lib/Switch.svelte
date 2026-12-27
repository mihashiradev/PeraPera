<script lang="ts">
  let {
    checked = $bindable(),
    label,
    onchange,
  }: { checked: boolean; label: string; onchange?: (value: boolean) => void } = $props();

  function toggle() {
    checked = !checked;
    onchange?.(checked);
  }
</script>

<button type="button" role="switch" aria-checked={checked} aria-label={label} onclick={toggle}>
  <span></span>
</button>

<style>
  button { flex: none; width: 44px; height: 26px; padding: 3px; border-radius: 9999px; background: #c9c5be; transition: background 0.15s; }
  button[aria-checked='true'] { background: var(--ink); }
  span { display: block; width: 20px; height: 20px; border-radius: 50%; background: var(--white); transition: transform 0.15s; }
  button[aria-checked='true'] span { transform: translateX(18px); }
</style>
