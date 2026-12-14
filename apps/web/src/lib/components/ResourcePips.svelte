<script lang="ts">
	type Props = {
		name: string;
		max: number;
		used: number;
		onSpend: () => void;
		onRestore: () => void;
	};
	let { name, max, used, onSpend, onRestore }: Props = $props();

	const left = $derived(Math.max(0, max - used));
	const pips = $derived(Array.from({ length: max }, (_, i) => i));
</script>

<div class="resource">
	<span class="name">{name}</span>
	<div class="pips">
		{#each pips as i (i)}
			<button
				class="pip"
				class:on={i < left}
				aria-label={i < left ? 'Gastar' : 'Recuperar'}
				onclick={i < left ? onSpend : onRestore}
			></button>
		{/each}
	</div>
	<span class="small muted">{left}/{max}</span>
</div>

<style>
	.resource {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}
	.name {
		font-weight: 600;
	}
	.pips {
		display: flex;
		gap: 0.25rem;
	}
	button.pip {
		padding: 0;
		cursor: pointer;
	}
</style>
