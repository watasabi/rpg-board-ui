const THEME_KEY = 'rpg.theme';
const DEFAULT_THEME: ThemeId = 'safira';

export type ThemeId = 'safira' | 'taverna' | 'pergaminho' | 'arcano';

export const THEMES: { id: ThemeId; label: string; swatch: [string, string, string] }[] = [
	{ id: 'safira', label: 'Safira', swatch: ['#0a0f1e', '#4f8ff7', '#a78bfa'] },
	{ id: 'taverna', label: 'Taverna', swatch: ['#14110f', '#c9a45c', '#e8dcc8'] },
	{ id: 'pergaminho', label: 'Pergaminho', swatch: ['#ece0c6', '#8a5a2b', '#3b2a1a'] },
	{ id: 'arcano', label: 'Arcano', swatch: ['#0b0a14', '#d8b968', '#a855f7'] }
];

class Theme {
	current = $state<ThemeId>(DEFAULT_THEME);

	/** Lê o tema salvo e aplica no `<html>`. Chamar uma vez no layout raiz. */
	init(): void {
		const saved = typeof localStorage !== 'undefined' ? localStorage.getItem(THEME_KEY) : null;
		this.set((saved as ThemeId) ?? DEFAULT_THEME, false);
	}

	set(id: ThemeId, persist = true): void {
		if (!THEMES.some((t) => t.id === id)) id = DEFAULT_THEME;
		this.current = id;
		if (typeof document !== 'undefined') document.documentElement.setAttribute('data-theme', id);
		if (persist && typeof localStorage !== 'undefined') localStorage.setItem(THEME_KEY, id);
	}
}

export const theme = new Theme();
