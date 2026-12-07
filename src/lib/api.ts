// SlaxxCOPY – bridge to the Rust backend, with a demo mode for the browser (npm run web)

export interface Drive {
  id: string; path: string; name: string; size: number; bus: string; sector: number;
  mounts: string[]; read_only: boolean;
}
export interface ImageInfo {
  path: string; name: string; file_size: number; kind: 'img' | 'gz' | 'xz' | 'zip';
  size: number | null; inner: string | null;
}
export interface Progress {
  phase: 'prepare' | 'write' | 'read' | 'verify' | 'finish';
  done: number; total: number; speed: number; eta: number; bad: number[];
}
export interface Done {
  ok: boolean; cancelled: boolean; error: string | null; mode: 'write' | 'read';
  bytes: number; bad: number; verified: boolean; secs: number; output: string | null;
}

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const core = await import('@tauri-apps/api/core');
  return core.invoke<T>(cmd, args);
}

type Handlers = { progress: (p: Progress) => void; done: (d: Done) => void };
let handlers: Handlers | null = null;

export async function listen(h: Handlers) {
  handlers = h;
  if (!isTauri) return;
  const ev = await import('@tauri-apps/api/event');
  await ev.listen<Progress>('copy-progress', (e) => h.progress(e.payload));
  await ev.listen<Done>('copy-done', (e) => h.done(e.payload));
}

export async function onFileDrop(cb: (path: string) => void) {
  if (!isTauri) return;
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  await getCurrentWebview().onDragDropEvent((e) => {
    if (e.payload.type === 'drop' && e.payload.paths.length) cb(e.payload.paths[0]);
  });
}

export const api = {
  listDrives: () => (isTauri ? invoke<Drive[]>('list_drives') : Promise.resolve(DEMO_DRIVES)),
  platform: () => (isTauri ? invoke<string>('platform') : Promise.resolve('demo')),
  imageInfo: (path: string) => (isTauri ? invoke<ImageInfo>('image_info', { path }) : Promise.resolve(DEMO_IMAGE)),
  startWrite: (image: string, drive: string, verify: boolean, eject: boolean) =>
    isTauri ? invoke<void>('start_write', { image, drive, verify, eject }) : demoRun('write', verify),
  startRead: (drive: string, output: string, compress: string, usedOnly: boolean, verify: boolean, eject: boolean) =>
    isTauri ? invoke<void>('start_read', { drive, output, compress, usedOnly, verify, eject }) : demoRun('read', verify),
  cancel: () => (isTauri ? invoke<void>('cancel_job') : ((demoCancel = true), Promise.resolve())),
  smokeDone: (ok: boolean, info: string) => (isTauri ? invoke<void>('smoke_done', { ok, info }) : Promise.resolve()),

  async pickImage(title: string): Promise<string | null> {
    if (!isTauri) return DEMO_IMAGE.path;
    const { open } = await import('@tauri-apps/plugin-dialog');
    const r = await open({
      title, multiple: false, directory: false,
      filters: [
        { name: 'Disk Images', extensions: ['img', 'iso', 'raw', 'bin', 'dd', 'xz', 'gz', 'zip'] },
      ],
    });
    return typeof r === 'string' ? r : null;
  },
  async pickOutput(title: string, name: string, ext: string): Promise<string | null> {
    if (!isTauri) return `/Users/demo/Desktop/${name}`;
    const { save } = await import('@tauri-apps/plugin-dialog');
    const r = await save({ title, defaultPath: name, filters: [{ name: 'Disk Image', extensions: [ext] }] });
    return r ?? null;
  },
  async reveal(path: string) {
    if (!isTauri) return;
    const { revealItemInDir } = await import('@tauri-apps/plugin-opener');
    await revealItemInDir(path);
  },
  async openUrl(url: string) {
    if (!isTauri) { window.open(url, '_blank'); return; }
    const { openUrl } = await import('@tauri-apps/plugin-opener');
    await openUrl(url);
  },
};

// ───────── demo mode ─────────
const DEMO_DRIVES: Drive[] = [
  { id: 'disk4', path: '/dev/disk4', name: 'SanDisk Extreme SD', size: 63_864_569_856, bus: 'SD', sector: 512, mounts: ['/Volumes/bootfs'], read_only: false },
  { id: 'disk5', path: '/dev/disk5', name: 'Generic USB Card Reader', size: 31_914_983_424, bus: 'USB', sector: 512, mounts: [], read_only: false },
  { id: 'disk6', path: '/dev/disk6', name: 'Kingston DataTraveler', size: 2_000_000_000, bus: 'USB', sector: 512, mounts: [], read_only: false },
];
const DEMO_IMAGE: ImageInfo = {
  path: '/Users/demo/Downloads/raspios-bookworm-arm64-lite.img.xz', name: 'raspios-bookworm-arm64-lite.img.xz',
  file_size: 489_000_000, kind: 'xz', size: 2_801_795_072, inner: null,
};
let demoCancel = false;

async function demoRun(mode: 'write' | 'read', verify: boolean) {
  const h = handlers!;
  demoCancel = false;
  const total = mode === 'write' ? DEMO_IMAGE.size! : 4_000_000_000;
  const t0 = performance.now();
  const phase = async (name: Progress['phase'], speed: number, bad: number[] = []) => {
    const steps = 120;
    for (let i = 0; i <= steps; i++) {
      if (demoCancel) throw new Error('cancel');
      const done = Math.round((total * i) / steps);
      const shown = bad.filter((c) => c < (i / steps) * 100);
      h.progress({ phase: name, done, total, speed, eta: (total - done) / speed, bad: shown });
      await new Promise((r) => setTimeout(r, 45));
    }
  };
  setTimeout(async () => {
    try {
      h.progress({ phase: 'prepare', done: 0, total: 0, speed: 0, eta: -1, bad: [] });
      await new Promise((r) => setTimeout(r, 700));
      await phase(mode, 42e6);
      if (verify) await phase('verify', 88e6);
      h.done({ ok: true, cancelled: false, error: null, mode, bytes: total, bad: 0, verified: verify, secs: (performance.now() - t0) / 1000, output: mode === 'read' ? '/Users/demo/Desktop/sdcard.img.xz' : null });
    } catch {
      h.done({ ok: false, cancelled: true, error: 'E_CANCELLED|', mode, bytes: 0, bad: 0, verified: false, secs: 0, output: null });
    }
  });
}
