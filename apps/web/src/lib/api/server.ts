export const SERVER_KEY = 'rpg.server';
export const TOKEN_KEY = 'rpg.token';

export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Origem HTTP do servidor. No navegador é a própria origem; no Tauri vem de `/connect`. */
export function serverUrl(): string {
  if (isTauri()) {
    return (localStorage.getItem(SERVER_KEY) ?? '').replace(/\/+$/, '');
  }
  return location.origin;
}

export function wsUrl(token: string): string {
  const base = serverUrl();
  const url = base === '' ? new URL(location.href) : new URL(base);
  url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
  url.pathname = '/api/ws';
  url.search = `?token=${encodeURIComponent(token)}`;
  return url.toString();
}
