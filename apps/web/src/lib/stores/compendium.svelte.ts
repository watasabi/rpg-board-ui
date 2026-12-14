import { api } from '$lib/api/client';
import type { Compendium } from '$lib/api/generated';

class CompendiumStore {
  data = $state.raw<Compendium | null>(null);

  async load(): Promise<Compendium> {
    if (this.data === null) this.data = await api<Compendium>('/compendium');
    return this.data;
  }

  get ready(): boolean {
    return this.data !== null;
  }

  get all(): Compendium {
    if (this.data === null) throw new Error('Compêndio ainda não carregado');
    return this.data;
  }
}

export const compendium = new CompendiumStore();
