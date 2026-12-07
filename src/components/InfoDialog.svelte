<script lang="ts">
  import Modal from './Modal.svelte';
  import { t } from '../lib/i18n.svelte';
  import { api } from '../lib/api';
  let { onclose }: { onclose: () => void } = $props();
  const VERSION = __APP_VERSION__;
  const REPO = 'https://github.com/IT-DUMMKOPFEN/SlaxxCOPY';
  const THIRD = [
    ['Tauri 2', 'MIT / Apache-2.0', 'https://tauri.app'],
    ['Svelte 5', 'MIT', 'https://svelte.dev'],
    ['Vite', 'MIT', 'https://vitejs.dev'],
    ['flate2 (gzip)', 'MIT / Apache-2.0', 'https://github.com/rust-lang/flate2-rs'],
    ['lzma-rust2 (xz)', 'Apache-2.0', 'https://github.com/hasenbanck/lzma-rust2'],
    ['zip', 'MIT', 'https://github.com/zip-rs/zip2'],
    ['zbus (Linux / udisks2)', 'MIT', 'https://github.com/dbus2/zbus'],
    ['Press Start 2P, Silkscreen', 'SIL OFL 1.1', 'https://fonts.google.com'],
  ];
</script>

<Modal title={t('info.title')} {onclose}>
  <div class="info">
    <img src="/logo-256.png" alt="SlaxxCOPY" />
    <h3>SlaxxCOPY</h3>
    <p class="ver">{t('info.version')} {VERSION} · {t('info.license')} GPL-3.0-or-later</p>
    <p>{t('info.desc')}</p>
    <p class="done">{t('info.done')}</p>
    <button class="link" onclick={() => api.openUrl(REPO)}>github.com/IT-DUMMKOPFEN/SlaxxCOPY</button>
    <h4>{t('info.thirdParty')}</h4>
    <table><tbody>
      {#each THIRD as [name, lic, url]}
        <tr><td><button class="link" onclick={() => api.openUrl(url)}>{name}</button></td><td>{lic}</td></tr>
      {/each}
    </tbody></table>
  </div>
</Modal>

<style>
  .info { text-align: center; line-height: 1.5; }
  img { width: 112px; height: 112px; }
  h3 { margin: 4px 0 0; font-size: 22px; }
  .ver { color: var(--text3); margin: 2px 0 12px; font-size: 13px; }
  .done { color: var(--accent2); font-weight: 700; margin: 10px 0 4px; }
  h4 { margin: 18px 0 6px; color: var(--text2); font-size: 13px; text-transform: uppercase; letter-spacing: 1px; }
  table { width: 100%; border-collapse: collapse; font-size: 13px; text-align: left; }
  td { padding: 4px 6px; border-bottom: 1px solid var(--line); }
  td:last-child { color: var(--text3); text-align: right; }
  .link { background: none; border: 0; color: var(--accent2); cursor: pointer; font: inherit; padding: 0; }
  .link:hover { text-decoration: underline; }
</style>
