<script lang="ts">
	import { connection, type ConnectionStatus } from '$lib/stores/connection.svelte';

	const LABEL: Record<ConnectionStatus, string> = {
		online: 'Conectado',
		reconnecting: 'Reconectando…',
		offline: 'Sem conexão'
	};
</script>

<span class="dot {connection.status}" title={LABEL[connection.status]} aria-label={LABEL[connection.status]}></span>

<style>
	.dot {
		display: inline-block;
		width: 0.6rem;
		height: 0.6rem;
		border-radius: 50%;
		background: var(--muted);
	}
	.online {
		background: var(--good);
	}
	.reconnecting {
		background: var(--warn);
	}
	.offline {
		background: var(--hp);
	}
</style>
