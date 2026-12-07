<script lang="ts">
  // X-Copy style block grid: 10 × 10 boxes, one box = 1 %
  import { t } from '../lib/i18n.svelte';

  interface Props {
    title: string;
    mark: string;          // letter for finished boxes: W, R, V
    tone: 'ok' | 'ver';
    done: number;          // finished boxes 0..100
    active: boolean;       // phase is running → show current box
    bad: number[];
    disabled?: boolean;
    footL: string;
    footR: string;
  }
  let { title, mark, tone, done, active, bad, disabled = false, footL, footR }: Props = $props();
  const rows = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
</script>

<section class="gridbox" class:disabled>
  <h3>{title}{#if disabled}<small> – {t('grid.off')}</small>{/if}</h3>
  <table class="grid">
    <thead><tr><th></th>{#each rows as c}<th>{c}</th>{/each}</tr></thead>
    <tbody>
      {#each rows as r}
        <tr>
          <th>{r}</th>
          {#each rows as c}
            {@const i = r * 10 + c}
            {#if bad.includes(i)}<td class="bad">E</td>
            {:else if i < done}<td class={tone}>{mark}</td>
            {:else if active && i === done}<td class="cur">▒</td>
            {:else}<td class="open">·</td>{/if}
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
  <div class="gfoot"><span>{footL}</span><b>{footR}</b></div>
</section>

<style>
  .gridbox { display: flex; flex-direction: column; align-items: stretch; min-width: 0; }
  .gridbox.disabled { opacity: .45; }
  h3 {
    font: 13px var(--pixel); letter-spacing: 3px; text-transform: uppercase; text-align: center;
    color: var(--text2); margin: 0 0 10px; padding-bottom: 8px; border-bottom: 2px solid var(--grid-line);
  }
  h3 small { font: inherit; color: var(--text3); }
  .grid { border-collapse: separate; border-spacing: 4px; margin: 0 auto; }
  th { font: 11px var(--pixel8); color: var(--text2); width: 30px; height: 18px; font-weight: normal; }
  td {
    width: 30px; height: 28px; text-align: center; font: 12px var(--pixel8);
    border: 2px solid var(--grid-line); background: var(--grid-bg); color: var(--grid-open);
  }
  td.ok { color: #34ff5a; text-shadow: 0 0 5px rgba(31, 255, 120, .7); }
  td.ver { color: #4fd7ff; text-shadow: 0 0 5px rgba(80, 220, 255, .7); background: #031420; }
  td.cur { color: #ffd23a; background: #3a2a00; border-color: #ffd23a; animation: blink .6s steps(2) infinite; }
  td.bad { color: #ff4d5e; background: #3a0610; border-color: #ff4d5e; text-shadow: 0 0 5px #ff4d5e; }
  @keyframes blink { 50% { background: #1d1500; } }
  .gfoot {
    display: flex; justify-content: space-between; gap: 8px; margin-top: 8px; padding: 6px 10px;
    border: 2px solid var(--grid-line); font: 11px var(--pixel); color: var(--text2); letter-spacing: 1px;
  }
  .gfoot b { color: #ffd23a; font-weight: normal; }
</style>
