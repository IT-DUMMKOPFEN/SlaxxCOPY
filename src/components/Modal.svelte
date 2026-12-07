<script lang="ts">
  import type { Snippet } from 'svelte';
  interface Props { title: string; wide?: boolean; onclose: () => void; children: Snippet; footer?: Snippet }
  let { title, wide = false, onclose, children, footer }: Props = $props();
  function key(e: KeyboardEvent) { if (e.key === 'Escape') onclose(); }
</script>

<svelte:window onkeydown={key} />
<div class="back" role="presentation" onmousedown={(e) => e.target === e.currentTarget && onclose()}>
  <div class="modal" class:wide role="dialog" aria-modal="true" aria-label={title}>
    <header><h2>{title}</h2><button class="x" onclick={onclose} aria-label="close">✕</button></header>
    <div class="body">{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
</div>

<style>
  .back { position: fixed; inset: 0; background: rgba(2, 6, 14, .72); display: grid; place-items: center; z-index: 50; backdrop-filter: blur(3px); }
  .modal { width: min(520px, 92vw); max-height: 86vh; display: flex; flex-direction: column; background: var(--panel); border: 1px solid var(--line2); border-radius: 14px; box-shadow: var(--shadow); }
  .modal.wide { width: min(900px, 94vw); height: min(640px, 86vh); }
  header { display: flex; align-items: center; padding: 14px 18px; border-bottom: 1px solid var(--line); }
  h2 { flex: 1; margin: 0; font-size: 17px; font-weight: 700; }
  .x { background: none; border: 0; color: var(--text2); font-size: 16px; cursor: pointer; padding: 4px 8px; border-radius: 6px; }
  .x:hover { background: var(--hover); color: var(--text); }
  .body { padding: 18px; overflow: auto; flex: 1; min-height: 0; }
  footer { display: flex; justify-content: flex-end; gap: 10px; padding: 12px 18px; border-top: 1px solid var(--line); }
</style>
