// SlaxxCOPY – language switching
import { STRINGS, type Key, type Lang } from './strings';

function initialLang(): Lang {
  try {
    const s = localStorage.getItem('slaxxcopy.lang');
    if (s === 'de' || s === 'en') return s;
  } catch {}
  return navigator.language?.toLowerCase().startsWith('de') ? 'de' : 'en';
}

export const settings = $state({ lang: initialLang() });

export function setLang(l: Lang) {
  settings.lang = l;
  document.documentElement.lang = l;
  try { localStorage.setItem('slaxxcopy.lang', l); } catch {}
}

export function t(key: Key | string, params: Record<string, string | number> = {}): string {
  const dict = STRINGS[settings.lang] as Record<string, string>;
  let s = dict[key] ?? (STRINGS.de as Record<string, string>)[key] ?? key;
  for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
  return s;
}

/** 64 GB / 3,1 GB / 512 MB – decimal units like the card makers use */
export function fmtSize(b: number): string {
  const loc = settings.lang === 'de' ? 'de-DE' : 'en-US';
  const u = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  let v = b;
  while (v >= 1000 && i < u.length - 1) { v /= 1000; i++; }
  return `${v.toLocaleString(loc, { maximumFractionDigits: v < 10 && i > 0 ? 1 : 0 })} ${u[i]}`;
}

export function fmtTime(sec: number): string {
  if (!isFinite(sec) || sec < 0) return '--:--';
  sec = Math.round(sec);
  const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
  const p = (n: number) => String(n).padStart(2, '0');
  return h ? `${h}:${p(m)}:${p(s)}` : `${p(m)}:${p(s)}`;
}

/** translates "CODE|detail" errors coming from the backend */
export function errText(e: string): string {
  const [code, ...rest] = String(e).split('|');
  const detail = rest.join('|');
  const key = `err.${code}`;
  const msg = t(key);
  if (msg === key) return String(e);
  return detail ? `${msg} (${detail})` : msg;
}
