import type { Ability, DamageType, FeatCategory, ItemKind, Size, Skill, SpellDef } from './api/generated';

export const ABILITIES: Ability[] = ['for', 'des', 'con', 'int', 'sab', 'car'];

export const ABILITY_LABEL: Record<Ability, string> = {
	for: 'Força',
	des: 'Destreza',
	con: 'Constituição',
	int: 'Inteligência',
	sab: 'Sabedoria',
	car: 'Carisma'
};

export const ABILITY_SHORT: Record<Ability, string> = {
	for: 'FOR',
	des: 'DES',
	con: 'CON',
	int: 'INT',
	sab: 'SAB',
	car: 'CAR'
};

export const SKILLS: Skill[] = [
	'acrobacia',
	'arcanismo',
	'atletismo',
	'atuacao',
	'enganacao',
	'furtividade',
	'historia',
	'intimidacao',
	'intuicao',
	'investigacao',
	'lidar-com-animais',
	'medicina',
	'natureza',
	'percepcao',
	'persuasao',
	'prestidigitacao',
	'religiao',
	'sobrevivencia'
];

export const SKILL_LABEL: Record<Skill, string> = {
	acrobacia: 'Acrobacia',
	arcanismo: 'Arcanismo',
	atletismo: 'Atletismo',
	atuacao: 'Atuação',
	enganacao: 'Enganação',
	furtividade: 'Furtividade',
	historia: 'História',
	intimidacao: 'Intimidação',
	intuicao: 'Intuição',
	investigacao: 'Investigação',
	'lidar-com-animais': 'Lidar com Animais',
	medicina: 'Medicina',
	natureza: 'Natureza',
	percepcao: 'Percepção',
	persuasao: 'Persuasão',
	prestidigitacao: 'Prestidigitação',
	religiao: 'Religião',
	sobrevivencia: 'Sobrevivência'
};

export const SKILL_ABILITY: Record<Skill, Ability> = {
	acrobacia: 'des',
	arcanismo: 'int',
	atletismo: 'for',
	atuacao: 'car',
	enganacao: 'car',
	furtividade: 'des',
	historia: 'int',
	intimidacao: 'car',
	intuicao: 'sab',
	investigacao: 'int',
	'lidar-com-animais': 'sab',
	medicina: 'sab',
	natureza: 'int',
	percepcao: 'sab',
	persuasao: 'car',
	prestidigitacao: 'des',
	religiao: 'int',
	sobrevivencia: 'sab'
};

export const DAMAGE_LABEL: Record<DamageType, string> = {
	acido: 'Ácido',
	contundente: 'Contundente',
	cortante: 'Cortante',
	eletrico: 'Elétrico',
	energetico: 'Energético',
	gelido: 'Gélido',
	igneo: 'Ígneo',
	necrotico: 'Necrótico',
	perfurante: 'Perfurante',
	psiquico: 'Psíquico',
	radiante: 'Radiante',
	trovejante: 'Trovejante',
	venenoso: 'Venenoso'
};

export const DAMAGE_TYPES: DamageType[] = Object.keys(DAMAGE_LABEL) as DamageType[];

/** Rótulo curto do tipo de dano/cura de uma magia, para exibir junto do círculo e da escola. */
export function spellDamageLabel(s: SpellDef): string | null {
	if (s.damage) return `Dano ${DAMAGE_LABEL[s.damage.dtype]}`;
	if (s.heal) return 'Cura';
	return null;
}

export const SIZE_LABEL: Record<Size, string> = {
	minusculo: 'Minúsculo',
	pequeno: 'Pequeno',
	medio: 'Médio',
	grande: 'Grande',
	enorme: 'Enorme',
	imenso: 'Imenso'
};

/** Nomes conhecidos de sentidos (`Grant::Sense.id`, um `Id` livre, não um enum fechado). */
const SENSE_LABEL: Record<string, string> = {
	'visao-no-escuro': 'Visão no Escuro',
	'visao-as-cegas': 'Visão às Cegas',
	'visao-verdadeira': 'Visão Verdadeira'
};

export function senseLabel(id: string): string {
	return SENSE_LABEL[id] ?? id.replace(/-/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase());
}

export const ITEM_KIND_LABEL: Record<ItemKind, string> = {
	weapon: 'Arma',
	armor: 'Armadura',
	shield: 'Escudo',
	gear: 'Equipamento',
	tool: 'Ferramenta',
	pack: 'Pacote',
	ammo: 'Munição',
	focus: 'Foco',
	magic: 'Item Mágico',
	mount: 'Montaria',
	vehicle: 'Veículo'
};

export const FEAT_CATEGORY_LABEL: Record<FeatCategory, string> = {
	origin: 'Talento de Origem',
	general: 'Talento Geral',
	fighting_style: 'Estilo de Luta',
	epic_boon: 'Dádiva Épica',
	dragonmark: 'Marca Dracônica',
	planar_pact: 'Pacto Planar',
	dark_gift: 'Dádiva Sombria'
};

export const ALIGNMENTS: [string, string][] = [
	['', 'Sem alinhamento'],
	['leal-bom', 'Leal e Bom'],
	['neutro-bom', 'Neutro e Bom'],
	['caotico-bom', 'Caótico e Bom'],
	['leal-neutro', 'Leal e Neutro'],
	['neutro', 'Neutro'],
	['caotico-neutro', 'Caótico e Neutro'],
	['leal-mau', 'Leal e Mau'],
	['neutro-mau', 'Neutro e Mau'],
	['caotico-mau', 'Caótico e Mau']
];
