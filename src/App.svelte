<script lang="ts">
  import { onMount } from 'svelte';
  import BlockGrid from './components/BlockGrid.svelte';
  import Modal from './components/Modal.svelte';
  import HelpDialog from './components/HelpDialog.svelte';
  import InfoDialog from './components/InfoDialog.svelte';
  import { api, listen, onFileDrop, isTauri, type Drive, type ImageInfo, type Progress, type Done } from './lib/api';
  import { settings, setLang, t, fmtSize, fmtTime, errText } from './lib/i18n.svelte';

  type Mode = 'write' | 'read';
  let mode = $state<Mode>('write');
  let drives = $state<Drive[]>([]);
  let driveId = $state<string | null>(null);
  let image = $state<ImageInfo | null>(null);
  let output = $state<string | null>(null);
  let compress = $state<'' | 'gz' | 'xz'>('xz');
  let usedOnly = $state(true);
  let verify = $state(true);
  let eject = $state(true);

  let running = $state(false);
  let phase = $state<Progress['phase'] | null>(null);
  let mainDone = $state(0);       // boxes in the write/read grid
  let verDone = $state(0);        // boxes in the verify grid
  let mainBad = $state<number[]>([]);
  let verBad = $state<number[]>([]);
  let speed = $state(0);
  let eta = $state(-1);
  let bytesDone = $state(0);
  let bytesTotal = $state(0);
  let startedAt = $state(0);
  let elapsed = $state(0);
  let status = $state<{ text: string; kind: 'info' | 'ok' | 'bad' | 'run' }>({ text: '', kind: 'info' });
  let lastOutput = $state<string | null>(null);

  let dialog = $state<null | 'help' | 'info' | 'confirm'>(null);

  const drive = $derived(drives.find((d) => d.id === driveId) ?? null);
  const imgSize = $derived(image ? (image.size ?? image.file_size) : 0);
  const tooSmall = (d: Drive) => mode === 'write' && !!image?.size && image.size > d.size;
  const canStart = $derived(
    !running && !!drive && !drive.read_only && (mode === 'write' ? !!image && !tooSmall(drive) : !!output),
  );
  const ext = $derived(compress ? `img.${compress}` : 'img');

  const idleText = $derived(
    mode === 'write' && !image ? t('status.needImage')
    : !drive ? t('status.needDrive')
    : mode === 'read' && !output ? t('status.needOut')
    : t('status.ready'),
  );
  const statusText = $derived(status.text || idleText);

  async function refresh() {
    if (running) return;
    try {
      drives = await api.listDrives();
      if (driveId && !drives.some((d) => d.id === driveId)) driveId = null;
      if (!driveId && drives.length === 1) driveId = drives[0].id;
    } catch (e) {
      status = { text: t('status.error', { msg: String(e) }), kind: 'bad' };
    }
  }

  async function setImage(path: string) {
    try {
      image = await api.imageInfo(path);
      mode = 'write';
      status = { text: '', kind: 'info' };
    } catch (e) {
      status = { text: errText(String(e)), kind: 'bad' };
    }
  }

  async function chooseImage() {
    const p = await api.pickImage(t('image.choose'));
    if (p) await setImage(p);
  }

  async function chooseOutput() {
    const base = drive ? drive.name.replace(/[^\w-]+/g, '_').replace(/^_|_$/g, '') || 'sdcard' : 'sdcard';
    const stamp = new Date().toISOString().slice(0, 10);
    const p = await api.pickOutput(t('out.choose'), `${base}-${stamp}.${ext}`, compress || 'img');
    if (p) output = p;
  }

  // keep the output file name in step with the chosen format
  $effect(() => {
    const e = ext;
    if (output) {
      const stripped = output.replace(/\.img(\.(gz|xz))?$/i, '');
      const next = `${stripped}.${e}`;
      if (next !== output) output = next;
    }
  });

  function resetGrids() {
    mainDone = 0; verDone = 0; mainBad = []; verBad = [];
    speed = 0; eta = -1; bytesDone = 0; bytesTotal = 0; elapsed = 0;
  }

  async function start() {
    if (!canStart || !drive) return;
    if (mode === 'write') { dialog = 'confirm'; return; }
    await run();
  }

  async function run() {
    dialog = null;
    if (!drive) return;
    resetGrids();
    running = true;
    lastOutput = null;
    startedAt = performance.now();
    status = { text: t('status.prepare'), kind: 'run' };
    try {
      if (mode === 'write') await api.startWrite(image!.path, drive.id, verify, eject);
      else await api.startRead(drive.id, output!, compress, usedOnly, verify, eject);
    } catch (e) {
      running = false;
      status = { text: errText(String(e)), kind: 'bad' };
    }
  }

  function onProgress(p: Progress) {
    phase = p.phase;
    if (p.phase === 'prepare') { status = { text: t('status.prepare'), kind: 'run' }; return; }
    if (p.phase === 'finish') { status = { text: t('status.finish'), kind: 'run' }; return; }
    const boxes = p.total ? Math.min(100, Math.floor((p.done / p.total) * 100)) : 0;
    if (p.phase === 'verify') { verDone = boxes; verBad = p.bad; mainDone = 100; }
    else { mainDone = boxes; mainBad = p.bad; }
    speed = p.speed; eta = p.eta; bytesDone = p.done; bytesTotal = p.total;
    const n = String(Math.min(99, boxes)).padStart(2, '0');
    status = { text: t(`status.${p.phase}`, { n }), kind: 'run' };
  }

  function onDone(d: Done) {
    running = false;
    phase = null;
    elapsed = d.secs;
    if (d.cancelled) { status = { text: t('status.cancelled'), kind: 'info' }; }
    else if (d.error) { status = { text: errText(d.error), kind: 'bad' }; }
    else if (d.bad > 0) { status = { text: t('status.bad', { n: d.bad }), kind: 'bad' }; }
    else {
      mainDone = 100;
      if (d.verified) verDone = 100;
      const summary = t(d.mode === 'write' ? 'done.write' : 'done.read', { size: fmtSize(d.bytes), time: fmtTime(d.secs) });
      status = { text: `${t(d.verified ? 'status.done' : 'status.doneNoVerify')} ${summary}`, kind: 'ok' };
      lastOutput = d.output;
    }
    refresh();
  }

  function setMode(m: Mode) {
    if (running) return;
    mode = m;
    status = { text: '', kind: 'info' };
    resetGrids();
  }

  onMount(() => {
    document.documentElement.lang = settings.lang;
    listen({ progress: onProgress, done: onDone });
    onFileDrop((p) => { if (!running) setImage(p); });
    refresh();
    const poll = setInterval(refresh, 3000);
    const clock = setInterval(() => { if (running) elapsed = (performance.now() - startedAt) / 1000; }, 500);
    api.smokeDone(true, navigator.userAgent).catch(() => {});
    return () => { clearInterval(poll); clearInterval(clock); };
  });

  const mainTitle = $derived(t(mode === 'write' ? 'grid.write' : 'grid.read'));
  const mainFootR = $derived(
    phase && phase !== 'verify' && bytesTotal ? `${mainDone}%` : mainDone === 100 ? '100%' : '0%',
  );
  const sizeLine = $derived(
    bytesTotal && running ? `${fmtSize(bytesDone)} / ${fmtSize(bytesTotal)}` : '',
  );
</script>

<div class="app">
  <header class="top">
    <img class="logo" src="/logo-256.png" alt="" />
    <div class="brand">
      <h1>Slaxx<span>COPY</span></h1>
      <p>{t('app.tagline')}</p>
    </div>
    <span class="grow"></span>
    {#if !isTauri}<span class="demo">{t('demo')}</span>{/if}
    <div class="lang" role="group" aria-label="Language">
      <button class:on={settings.lang === 'de'} onclick={() => setLang('de')}>DE</button>
      <button class:on={settings.lang === 'en'} onclick={() => setLang('en')}>EN</button>
    </div>
    <button class="btn small" onclick={() => (dialog = 'help')}>? {t('btn.help')}</button>
    <button class="btn small" onclick={() => (dialog = 'info')}>i {t('btn.info')}</button>
  </header>

  <main>
    <!-- left: what to do -->
    <aside class="side">
      <div class="seg" role="tablist">
        <button class:on={mode === 'write'} disabled={running} onclick={() => setMode('write')}>{t('mode.write')}</button>
        <button class:on={mode === 'read'} disabled={running} onclick={() => setMode('read')}>{t('mode.read')}</button>
      </div>

      {#snippet driveList()}
        <div class="drives">
          {#each drives as d (d.id)}
            {@const small = tooSmall(d)}
            <button class="drive" class:sel={d.id === driveId} disabled={running || small || (mode === 'write' && d.read_only)} onclick={() => (driveId = d.id)}>
              <span class="sd" class:on={d.id === driveId}><i></i><b>{d.bus}</b></span>
              <span class="dinfo">
                <b>{d.name || d.path}</b>
                <small>{fmtSize(d.size)} · {d.path}</small>
                {#if small}<small class="warn">{t('drives.small')}</small>
                {:else if d.read_only}<small class="warn">{t('drives.readonly')}</small>
                {:else if d.mounts.length}<small class="dim">{t('drives.mounted')}: {d.mounts.join(', ')}</small>{/if}
              </span>
            </button>
          {:else}
            <p class="empty">{t('drives.none')}</p>
          {/each}
        </div>
      {/snippet}

      <section>
        <h2>1 · {t('sec.source')}</h2>
        {#if mode === 'write'}
          <button class="file" class:has={!!image} disabled={running} onclick={chooseImage}>
            <span class="ficon">{image ? image.kind.toUpperCase() : 'IMG'}</span>
            {#if image}
              <span class="dinfo">
                <b title={image.path}>{image.name}</b>
                <small>
                  {#if image.size}{fmtSize(image.size)}{:else}{t('image.unknown')}{/if}
                  {#if image.kind !== 'img'} · {t('image.packed')} {fmtSize(image.file_size)}{/if}
                </small>
                {#if image.inner}<small class="dim">{t('image.in')}: {image.inner}</small>{/if}
              </span>
            {:else}
              <span class="dinfo"><b>{t('image.choose')}</b><small class="dim">{t('image.drop')}</small></span>
            {/if}
          </button>
        {:else}
          {@render driveList()}
        {/if}
      </section>

      <section>
        <h2>2 · {t('sec.target')}
          {#if mode === 'write'}<button class="mini" disabled={running} onclick={refresh} title={t('drives.refresh')}>⟳</button>{/if}
        </h2>
        {#if mode === 'write'}
          {@render driveList()}
        {:else}
          <button class="file" class:has={!!output} disabled={running} onclick={chooseOutput}>
            <span class="ficon">{compress ? compress.toUpperCase() : 'IMG'}</span>
            <span class="dinfo">
              {#if output}<b title={output}>{output.split(/[\\/]/).pop()}</b><small class="dim">{output}</small>
              {:else}<b>{t('out.choose')}</b><small class="dim">{t('out.none')}</small>{/if}
            </span>
          </button>
          <label class="row">
            <span>{t('out.format')}</span>
            <select bind:value={compress} disabled={running}>
              <option value="">{t('out.raw')}</option>
              <option value="gz">{t('out.gz')}</option>
              <option value="xz">{t('out.xz')}</option>
            </select>
          </label>
        {/if}
      </section>

      <section class="opts">
        <h2>3 · {t('sec.options')}</h2>
        {#if mode === 'read'}
          <label class="chk"><input type="checkbox" bind:checked={usedOnly} disabled={running} /> {t('opt.usedOnly')}</label>
        {/if}
        <label class="chk"><input type="checkbox" bind:checked={verify} disabled={running} /> {t('opt.verify')}</label>
        <label class="chk"><input type="checkbox" bind:checked={eject} disabled={running} /> {t('opt.eject')}</label>
      </section>

      <div class="go">
        {#if running}
          <button class="btn danger big" onclick={() => api.cancel()}>■ {t('btn.stop')}</button>
        {:else}
          <button class="btn primary big" disabled={!canStart} onclick={start}>▶ {t(mode === 'write' ? 'btn.startWrite' : 'btn.startRead')}</button>
        {/if}
      </div>
    </aside>

    <!-- right: X-Copy block grids -->
    <section class="board">
      <div class="grids">
        <BlockGrid title={mainTitle} mark={mode === 'write' ? 'W' : 'R'} tone="ok" done={mainDone}
          active={running && (phase === 'write' || phase === 'read')} bad={mainBad}
          footL={mode === 'write' ? (image ? fmtSize(imgSize) : '–') : (drive ? fmtSize(drive.size) : '–')}
          footR={mainFootR} />
        <BlockGrid title={t('grid.verify')} mark="V" tone="ver" done={verDone}
          active={running && phase === 'verify'} bad={verBad} disabled={!verify}
          footL={`${t('stat.time')} ${fmtTime(elapsed)}`} footR={`${verDone}%`} />
      </div>

      <div class="stats">
        <span>{t('stat.speed')} <b>{running && speed ? `${fmtSize(speed)}/s` : '–'}</b></span>
        <span>{t('stat.eta')} <b>{running ? fmtTime(eta) : '–'}</b></span>
        <span class="grow">{sizeLine}</span>
        <span class="legend">
          <i class="ok"></i>{t('legend.done')} <i class="cur"></i>{t('legend.current')} <i class="bad"></i>{t('legend.bad')} <i></i>{t('legend.open')}
        </span>
      </div>

      <div class="status {status.kind}">
        <span class="msg">{statusText}{#if running}<span class="caret">█</span>{/if}</span>
        {#if lastOutput}<button class="btn small" onclick={() => api.reveal(lastOutput!)}>{t('btn.showFile')}</button>{/if}
      </div>
    </section>
  </main>
</div>

{#if dialog === 'help'}<HelpDialog onclose={() => (dialog = null)} />{/if}
{#if dialog === 'info'}<InfoDialog onclose={() => (dialog = null)} />{/if}
{#if dialog === 'confirm' && drive && image}
  <Modal title={t('confirm.title')} onclose={() => (dialog = null)}>
    <p>{t('confirm.text')}</p>
    <div class="cdrive"><b>{drive.name}</b><span>{fmtSize(drive.size)} · {drive.path}</span></div>
    <p class="dim">{t('confirm.image')}: {image.name}</p>
    <p class="warn">{t('confirm.last')}</p>
    {#snippet footer()}
      <button class="btn" onclick={() => (dialog = null)}>{t('btn.cancel')}</button>
      <button class="btn danger" onclick={run}>{t('btn.overwrite')}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .app { height: 100%; display: flex; flex-direction: column; }
  .grow { flex: 1; }
  .top { display: flex; align-items: center; gap: 12px; padding: 12px 20px; border-bottom: 1px solid var(--line); background: rgba(6, 14, 28, .6); }
  .logo { width: 44px; height: 44px; }
  .brand h1 { margin: 0; font-size: 21px; font-weight: 900; font-style: italic; letter-spacing: -.5px; }
  .brand h1 span { color: var(--accent2); }
  .brand p { margin: 0; font-size: 12px; color: var(--text3); }
  .demo { font-size: 11.5px; color: var(--warn); border: 1px dashed var(--warn); padding: 3px 8px; border-radius: 6px; }
  .lang { display: flex; border: 1px solid var(--line2); border-radius: 9px; overflow: hidden; }
  .lang button { background: none; border: 0; color: var(--text2); padding: 6px 10px; cursor: pointer; font-weight: 700; font-size: 12px; }
  .lang button.on { background: var(--accent); color: #fff; }

  main { flex: 1; min-height: 0; display: grid; grid-template-columns: 370px 1fr; }
  .side { border-right: 1px solid var(--line); padding: 16px 18px; display: flex; flex-direction: column; gap: 16px; overflow: auto; background: rgba(10, 22, 44, .45); }
  .seg { display: grid; grid-template-columns: 1fr 1fr; background: var(--input); border: 1px solid var(--line2); border-radius: 11px; padding: 3px; gap: 3px; }
  .seg button { border: 0; background: none; color: var(--text2); padding: 9px 0; border-radius: 8px; cursor: pointer; font-weight: 700; }
  .seg button.on { background: var(--panel3); color: var(--text); box-shadow: inset 0 0 0 1px var(--accent); }
  .seg button:disabled:not(.on) { opacity: .5; cursor: default; }
  section h2 { display: flex; align-items: center; gap: 8px; margin: 0 0 8px; font-size: 11.5px; letter-spacing: 1.4px; text-transform: uppercase; color: var(--text3); }
  .mini { margin-left: auto; background: none; border: 1px solid var(--line2); color: var(--text2); border-radius: 6px; cursor: pointer; padding: 0 7px; font-size: 14px; }
  .mini:hover { color: var(--text); border-color: var(--accent); }

  .file, .drive { width: 100%; display: flex; gap: 12px; align-items: center; text-align: left; padding: 10px 12px; border-radius: 11px; border: 1px solid var(--line2); background: var(--panel); color: var(--text); cursor: pointer; }
  .file:hover:not(:disabled), .drive:hover:not(:disabled) { border-color: var(--accent); background: var(--panel2); }
  .file:not(.has) { border-style: dashed; }
  .file:disabled, .drive:disabled { cursor: default; }
  .drive:disabled:not(.sel) { opacity: .45; }
  .drive.sel { border-color: var(--accent); background: var(--panel2); box-shadow: 0 0 0 1px var(--accent), 0 4px 18px var(--accent-glow); }
  .drives { display: flex; flex-direction: column; gap: 8px; }
  .dinfo { display: flex; flex-direction: column; min-width: 0; gap: 1px; }
  .dinfo b { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-size: 13.5px; }
  .dinfo small { font-size: 12px; color: var(--text2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .dim { color: var(--text3) !important; }
  .warn { color: var(--warn) !important; }
  .empty { margin: 0; padding: 14px; border: 1px dashed var(--line2); border-radius: 11px; color: var(--text3); font-size: 13px; line-height: 1.5; }
  .ficon { flex: none; width: 38px; height: 46px; display: grid; place-items: end center; padding-bottom: 7px; font: 8px var(--pixel8); color: #fff;
    background: linear-gradient(#2f78e0, #16408c) bottom / 100% 16px no-repeat, linear-gradient(#e8f0fc, #9db2d6);
    clip-path: polygon(0 0, 70% 0, 100% 22%, 100% 100%, 0 100%); border-radius: 3px; }
  .sd { flex: none; position: relative; width: 34px; height: 44px; border-radius: 3px; background: linear-gradient(135deg, #2b3650, #0d1426);
    clip-path: polygon(0 0, 72% 0, 100% 18%, 100% 100%, 0 100%); display: grid; place-items: end center; padding-bottom: 5px; }
  .sd i { position: absolute; top: 4px; left: 4px; right: 9px; height: 9px; background: repeating-linear-gradient(90deg, #ffd36b 0 3px, transparent 3px 5px); }
  .sd b { font: 7px var(--pixel8); color: #cfe6ff; }
  .sd.on { background: linear-gradient(135deg, #4d98ff, #16408c); }
  .row { display: flex; align-items: center; gap: 10px; margin-top: 8px; font-size: 13px; color: var(--text2); }
  select { flex: 1; background: var(--input); color: var(--text); border: 1px solid var(--line2); border-radius: 8px; padding: 6px 8px; font: inherit; }
  .opts { display: flex; flex-direction: column; gap: 7px; }
  .chk { display: flex; gap: 9px; align-items: flex-start; font-size: 13px; color: var(--text); cursor: pointer; line-height: 1.35; }
  .chk input { accent-color: var(--accent); margin: 2px 0 0; width: 15px; height: 15px; flex: none; }
  .go { margin-top: auto; }
  .big { width: 100%; padding: 13px; font-size: 15px; }

  .board { display: flex; flex-direction: column; padding: 18px 22px; gap: 14px; min-width: 0; background: #02060d; }
  .grids { flex: 1; display: grid; grid-template-columns: 1fr 1fr; gap: 26px; align-content: center; align-items: start; justify-content: center; padding: 14px 18px; border: 2px solid var(--grid-line); border-radius: 6px; background: #000; box-shadow: inset 0 0 0 2px #0c1a22; }
  .stats { display: flex; align-items: center; gap: 18px; font: 11px var(--pixel); color: var(--text2); letter-spacing: 1px; }
  .stats b { color: #ffd23a; font-weight: normal; margin-left: 4px; }
  .stats .grow { color: var(--text3); }
  .legend { display: flex; align-items: center; gap: 5px; }
  .legend i { display: inline-block; width: 11px; height: 11px; border: 2px solid var(--grid-line); background: var(--grid-bg); margin-left: 8px; }
  .legend i.ok { background: #34ff5a; border-color: #34ff5a; }
  .legend i.cur { background: #ffd23a; border-color: #ffd23a; }
  .legend i.bad { background: #ff4d5e; border-color: #ff4d5e; }
  .status { display: flex; align-items: center; gap: 12px; min-height: 54px; padding: 10px 16px; border: 3px solid #9fc2cc; background: #000; box-shadow: inset 0 0 0 2px #1c2c30; }
  .status .msg { flex: 1; font: 13px/1.6 var(--pixel8); color: #45ff6a; text-shadow: 0 0 6px rgba(30, 255, 120, .6); }
  .status.bad .msg { color: #ff5d6c; text-shadow: 0 0 6px rgba(255, 80, 100, .6); }
  .status.info .msg { color: #9fc2cc; text-shadow: none; }
  .caret { margin-left: 6px; animation: blink 1s steps(2) infinite; }
  @keyframes blink { 50% { opacity: 0; } }
  .cdrive { display: flex; flex-direction: column; gap: 2px; padding: 10px 12px; margin: 8px 0; border-radius: 10px; background: var(--input); border: 1px solid var(--danger); }
  .cdrive span { color: var(--text2); font-size: 13px; }
  p.warn { font-weight: 700; }
</style>
