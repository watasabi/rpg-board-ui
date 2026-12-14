<script lang="ts">
	import { describeKeyword } from '$lib/keywords';
	import KeywordChip from './KeywordChip.svelte';

	type Props = { id: string; rounds?: number | null; depth?: number; onRemove?: () => void };
	let { id, rounds = null, depth = 0, onRemove }: Props = $props();

	const info = $derived(describeKeyword('cond', id));
</script>

<span class="cond">
	<KeywordChip kind="cond" {id} label={info?.title ?? id} {depth} />
	{#if rounds !== null}<span class="small muted">{rounds} rd.</span>{/if}
	{#if onRemove}<button class="ghost x" aria-label="Remover condição" onclick={onRemove}>×</button>{/if}
</span>

<style>
	.cond {
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
	}
	.x {
		padding: 0 0.3rem;
	}
</style>
