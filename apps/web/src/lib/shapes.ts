/** Gera um `clip-path: polygon(...)` para um polígono regular de N lados, com um vértice para cima. */
export function polygonClipPath(sides: number): string {
	const n = Math.max(3, Math.round(sides));
	const pts: string[] = [];
	for (let i = 0; i < n; i++) {
		const angle = (Math.PI * 2 * i) / n - Math.PI / 2;
		const x = 50 + 50 * Math.cos(angle);
		const y = 50 + 50 * Math.sin(angle);
		pts.push(`${x.toFixed(2)}% ${y.toFixed(2)}%`);
	}
	return `polygon(${pts.join(', ')})`;
}

export type PipShapeKind = 'ring' | 'circle' | 'polygon';

/**
 * Forma do pip de espaço de magia por círculo: 1º grau = circunferência (anel),
 * 2º grau = círculo preenchido, 3º grau em diante = polígono regular com N lados
 * (triângulo, quadrado, pentágono, hexágono…).
 */
export function slotShape(level: number): { kind: PipShapeKind; sides: number } {
	if (level <= 1) return { kind: 'ring', sides: 0 };
	if (level === 2) return { kind: 'circle', sides: 0 };
	return { kind: 'polygon', sides: level };
}
