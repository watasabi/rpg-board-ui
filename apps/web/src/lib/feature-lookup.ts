import type { Feature, RichText } from '$lib/api/generated';
import { compendium } from './stores/compendium.svelte';

export type FeatureLike = { name: string; level: number; text: RichText };

/** Busca uma característica por id em classes, subclasses, espécies, linhagens e opções. */
export function findFeature(id: string): FeatureLike | null {
  const c = compendium.all;
  const pool: Feature[] = [];
  for (const cls of Object.values(c.classes)) {
    if (!cls) continue;
    pool.push(...cls.features);
    for (const sub of cls.subclasses) pool.push(...sub.features);
  }
  for (const sp of Object.values(c.species)) {
    if (!sp) continue;
    pool.push(...sp.features);
    for (const lin of sp.lineages) pool.push(...lin.features);
  }
  const hit = pool.find((f) => f.id === id);
  if (hit) return hit;
  for (const cls of Object.values(c.classes)) {
    const opt = cls?.options.find((o) => o.id === id);
    if (opt) return { name: opt.name, level: opt.min_level, text: opt.text };
  }
  return null;
}
