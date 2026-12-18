import { api, getToken, setToken } from '$lib/api/client';
import type { AuthResponse, User } from '$lib/api/wire';

class Session {
  token = $state<string | null>(getToken());
  user = $state<User | null>(null);

  get signedIn(): boolean {
    return this.token !== null;
  }

  /** Relê o token depois que o servidor (local ou remoto) é escolhido. */
  sync(): void {
    this.token = getToken();
  }

  private accept(res: AuthResponse): void {
    setToken(res.token);
    this.token = res.token;
    this.user = res.user;
  }

  async login(username: string, password: string): Promise<void> {
    this.accept(await api<AuthResponse>('/auth/login', { method: 'POST', body: { username, password } }));
  }

  async register(username: string, password: string): Promise<void> {
    this.accept(await api<AuthResponse>('/auth/register', { method: 'POST', body: { username, password } }));
  }

  async loadMe(): Promise<void> {
    this.user = await api<User>('/me');
  }

  async logout(): Promise<void> {
    if (this.token !== null) await api<void>('/auth/logout', { method: 'POST' }).catch(() => undefined);
    setToken(null);
    this.token = null;
    this.user = null;
  }
}

export const session = new Session();
