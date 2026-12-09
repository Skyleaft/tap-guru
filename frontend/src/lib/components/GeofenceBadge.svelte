<script lang="ts">
	import { scale } from 'svelte/transition';
	import { scaleModalPreset } from '$lib/motion/presets';

	interface Props {
		enabled: boolean;
		radiusMeters?: number;
	}

	let { enabled, radiusMeters }: Props = $props();
</script>

{#key enabled}
	<span
		class="geofence-badge"
		class:locked={enabled}
		class:bypassed={!enabled}
		in:scale={scaleModalPreset}
	>
		<span class="dot"></span>
		{#if enabled}
			Lock Location Aktif{radiusMeters ? ` (${radiusMeters}m)` : ''}
		{:else}
			Geofence Nonaktif (Bypass)
		{/if}
	</span>
{/key}

<style>
	.geofence-badge {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		padding: 6px 14px;
		border-radius: 999px;
		font-size: 0.82rem;
		font-weight: 600;
		border: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 50%, transparent);
	}

	.geofence-badge.locked {
		background: color-mix(in srgb, var(--m3c-primary-container) 80%, transparent);
		color: var(--m3c-on-primary-container);
	}

	.geofence-badge.bypassed {
		background: color-mix(in srgb, var(--m3c-tertiary-container) 80%, transparent);
		color: var(--m3c-on-tertiary-container);
	}

	.dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		background: currentColor;
	}
</style>
