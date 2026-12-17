import { num } from './api/client';

function decimalPt(v: number): string {
  return Number.isInteger(v) ? String(v) : v.toFixed(1).replace('.', ',');
}

/** Distância em decímetros → "1,5 m". */
export function formatDm(dm: number | bigint): string {
  return `${decimalPt(num(dm) / 10)} m`;
}

/** Peso em gramas → "6,5 kg" (abaixo de 1 kg, "500 g"). */
export function formatGrams(g: number | bigint): string {
  const v = num(g);
  if (Math.abs(v) < 1000) return `${v} g`;
  return `${decimalPt(v / 1000)} kg`;
}

const COIN_ORDER = [
  { key: 'pl', label: 'PL', pc: 1000 },
  { key: 'po', label: 'PO', pc: 100 },
  { key: 'pe', label: 'PE', pc: 50 },
  { key: 'pp', label: 'PP', pc: 10 },
  { key: 'pc', label: 'PC', pc: 1 }
] as const;

export type CoinKey = (typeof COIN_ORDER)[number]['key'];
export type CoinAmounts = Record<CoinKey, number | bigint>;

/** Moedas explícitas → "1 PO 5 PP", ignorando zeros. */
export function formatCoins(c: CoinAmounts): string {
  const parts = COIN_ORDER.filter((coin) => num(c[coin.key]) !== 0).map((coin) => `${num(c[coin.key])} ${coin.label}`);
  return parts.length === 0 ? '0 PC' : parts.join(' ');
}

/** Total em PC → menor número de moedas, em ordem decrescente. */
export function coinsFromPc(total: number): Record<CoinKey, number> {
  let rest = total;
  const out = { pl: 0, po: 0, pe: 0, pp: 0, pc: 0 };
  for (const coin of COIN_ORDER) {
    const count = Math.floor(rest / coin.pc);
    out[coin.key] = count;
    rest -= count * coin.pc;
  }
  return out;
}

export function formatPc(total: number | bigint): string {
  return formatCoins(coinsFromPc(num(total)));
}

/** Moedas separadas (pl/po/pe/pp/pc) → total em PC, o inverso de `coinsFromPc`. */
export function pcFromCoins(c: CoinAmounts): number {
  return COIN_ORDER.reduce((sum, coin) => sum + num(c[coin.key]) * coin.pc, 0);
}

/** Total em PC → só em peças de ouro ("155 PO", "1,5 PO"). Usado onde o valor é sempre
 * tratado em ouro (ex.: ouro inicial de classe/antecedente), em vez de quebrado em várias
 * moedas como no inventário. */
export function formatGoldPc(total: number | bigint): string {
  return `${decimalPt(num(total) / 100)} PO`;
}

export function formatSigned(v: number | bigint): string {
  const n = num(v);
  return n >= 0 ? `+${n}` : String(n);
}

/** Minúsculas, sem acento: para busca no compêndio. */
export function normalizeSearch(s: string): string {
  return s.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();
}
