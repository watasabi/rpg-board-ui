import { initServer } from '$lib/api/server';
import { session } from '$lib/stores/session.svelte';

export const ssr = false;
export const prerender = false;

/** Roda antes de qualquer página: nenhuma delas pode chamar a API sem o servidor de pé. */
export async function load(): Promise<void> {
  await initServer();
  session.sync();
}
