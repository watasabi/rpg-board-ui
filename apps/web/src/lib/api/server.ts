import { startLocalServer, type LocalServer } from './desktop';

/** Último servidor remoto usado no app desktop. */
export const SERVER_KEY = 'rpg.server';
export const TOKEN_KEY = 'rpg.token';
/** `remote` quando o app desktop está na mesa de outra pessoa; ausente = servidor deste PC. */
const MODE_KEY = 'rpg.mode';

let local: LocalServer | null = null;
let localError: string | null = null;

export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** App desktop usando o servidor embutido (sem login). */
export function isLocalMode(): boolean {
  return isTauri() && localStorage.getItem(MODE_KEY) !== 'remote';
}

/** Sobe o servidor embutido, se for o caso. Precisa terminar antes de qualquer chamada à API. */
export async function initServer(): Promise<void> {
  if (!isLocalMode() || local !== null) return;
  try {
    local = await startLocalServer();
    localError = null;
  } catch (e) {
    localError = e instanceof Error ? e.message : String(e);
  }
}

export function localServerError(): string | null {
  return localError;
}

/** Servidor deste PC, mesmo com o app conectado à mesa de outra pessoa. */
export async function localServer(): Promise<LocalServer> {
  local ??= await startLocalServer();
  return local;
}

/** Limpa o endereço digitado. Sem `http://`, o `fetch` trataria o valor como caminho dentro do app. */
export function normalizeServerUrl(raw: string): string {
  const url = raw.trim().replace(/\/+$/, '');
  if (url === '' || /^https?:\/\//i.test(url)) return url;
  return `http://${url}`;
}

/** Origem HTTP do servidor. No Tauri é o servidor embutido ou o remoto; vazia se não houver nenhum. */
export function serverUrl(): string {
  if (!isTauri()) return location.origin;
  if (isLocalMode()) return local?.url ?? '';
  return normalizeServerUrl(localStorage.getItem(SERVER_KEY) ?? '');
}

/** Token da sessão. O local fica só em memória, para não apagar o login do servidor remoto. */
export function getToken(): string | null {
  return isLocalMode() ? (local?.token ?? null) : localStorage.getItem(TOKEN_KEY);
}

export function setToken(token: string | null): void {
  if (isLocalMode()) return;
  if (token === null) localStorage.removeItem(TOKEN_KEY);
  else localStorage.setItem(TOKEN_KEY, token);
}

/** Passa a usar um servidor remoto. O token só vale no servidor que o emitiu. */
export function useRemoteServer(url: string): void {
  if (localStorage.getItem(SERVER_KEY) !== url) localStorage.removeItem(TOKEN_KEY);
  localStorage.setItem(SERVER_KEY, url);
  localStorage.setItem(MODE_KEY, 'remote');
}

export function useLocalServer(): void {
  localStorage.removeItem(MODE_KEY);
}

export function wsUrl(token: string): string {
  const url = new URL(serverUrl());
  url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
  url.pathname = '/api/ws';
  url.search = `?token=${encodeURIComponent(token)}`;
  return url.toString();
}
