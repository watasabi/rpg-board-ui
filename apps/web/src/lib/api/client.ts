import type { Issue } from './generated';
import { TOKEN_KEY, serverUrl } from './server';
import type { ApiErrorBody } from './wire';

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly issues: Issue[];

  constructor(status: number, code: string, message: string, issues: Issue[] = []) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
    this.issues = issues;
  }
}

export function getToken(): string | null {
  return localStorage.getItem(TOKEN_KEY);
}

export function setToken(token: string | null): void {
  if (token === null) localStorage.removeItem(TOKEN_KEY);
  else localStorage.setItem(TOKEN_KEY, token);
}

export type RequestOptions = {
  method?: 'GET' | 'POST' | 'PUT' | 'DELETE';
  body?: unknown;
  headers?: Record<string, string>;
};

export async function api<T>(path: string, opts: RequestOptions = {}): Promise<T> {
  const headers: Record<string, string> = { ...opts.headers };
  const token = getToken();
  if (token) headers.authorization = `Bearer ${token}`;
  if (opts.body !== undefined) headers['content-type'] = 'application/json';

  const res = await fetch(`${serverUrl()}/api${path}`, {
    method: opts.method ?? 'GET',
    headers,
    body: opts.body === undefined ? undefined : JSON.stringify(opts.body, (_k, v: unknown) => (typeof v === 'bigint' ? Number(v) : v))
  });

  if (res.status === 204) return undefined as T;
  const text = await res.text();
  const data: unknown = text === '' ? undefined : JSON.parse(text);

  if (!res.ok) {
    const body = (data ?? {}) as ApiErrorBody;
    if (res.status === 401 && token) {
      setToken(null);
      if (location.pathname !== '/login') location.assign('/login');
    }
    throw new ApiError(res.status, body.error ?? 'error', body.message ?? res.statusText, body.issues ?? []);
  }
  return data as T;
}

/** Converte `number | bigint` (JSON entrega number; ts-rs tipa i64 como bigint). */
export function num(v: number | bigint | null | undefined): number {
  return v === null || v === undefined ? 0 : Number(v);
}
