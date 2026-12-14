import type { LinkKind } from '$lib/richtext';

export type TipKey = { kind: LinkKind; id: string };
export type HoverTip = TipKey & { x: number; y: number };

const OPEN_DELAY_MS = 300;
const CLOSE_DELAY_MS = 200;
const MAX_PINNED = 5;

class Tooltips {
  /** Pilha de cartões de hover; cada nível aninhado é um item extra. */
  hover = $state<HoverTip[]>([]);
  pinned = $state<TipKey[]>([]);

  private openTimer: ReturnType<typeof setTimeout> | undefined;
  private closeTimer: ReturnType<typeof setTimeout> | undefined;

  /** Hover num chip de nível `depth` (0 = conteúdo da página, 1+ = dentro de um cartão). */
  hoverStart(depth: number, key: TipKey, x: number, y: number): void {
    this.cancelClose();
    clearTimeout(this.openTimer);
    this.openTimer = setTimeout(() => {
      this.hover = [...this.hover.slice(0, depth), { ...key, x, y }];
    }, OPEN_DELAY_MS);
  }

  hoverLeave(): void {
    clearTimeout(this.openTimer);
    this.closeTimer = setTimeout(() => {
      this.hover = [];
    }, CLOSE_DELAY_MS);
  }

  /** Entrar num cartão cancela o fechamento pendente. */
  cardEnter(): void {
    this.cancelClose();
  }

  pin(key: TipKey): void {
    if (this.pinned.some((p) => p.kind === key.kind && p.id === key.id)) return;
    this.pinned = [...this.pinned, key].slice(-MAX_PINNED);
    this.hover = [];
  }

  unpin(index: number): void {
    this.pinned = this.pinned.filter((_, i) => i !== index);
  }

  closeAll(): void {
    this.pinned = [];
    this.hover = [];
  }

  private cancelClose(): void {
    clearTimeout(this.closeTimer);
    this.closeTimer = undefined;
  }
}

export const tooltips = new Tooltips();
