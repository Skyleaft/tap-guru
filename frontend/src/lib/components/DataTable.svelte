<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		headers: string[];
		emptyText?: string;
		isEmpty?: boolean;
		children: Snippet;
	}

	let { headers, emptyText = 'Belum ada data.', isEmpty = false, children }: Props = $props();
</script>

<div class="table-wrap glass-surface">
	<table>
		<thead>
			<tr>
				{#each headers as h}
					<th>{h}</th>
				{/each}
			</tr>
		</thead>
		<tbody>
			{#if isEmpty}
				<tr>
					<td colspan={headers.length} class="empty-cell">{emptyText}</td>
				</tr>
			{:else}
				{@render children()}
			{/if}
		</tbody>
	</table>
</div>

<style>
	.table-wrap {
		width: 100%;
		overflow-x: auto;
		padding: 4px;
	}

	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 0.92rem;
	}

	th {
		text-align: left;
		padding: 14px 16px;
		font-size: 0.78rem;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--m3c-on-surface-variant);
		border-bottom: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 50%, transparent);
	}

	:global(.table-wrap tbody td) {
		padding: 13px 16px;
		border-bottom: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 28%, transparent);
		vertical-align: middle;
	}

	:global(.table-wrap tbody tr:last-child td) {
		border-bottom: none;
	}

	.empty-cell {
		text-align: center;
		padding: 36px 16px !important;
		color: var(--m3c-on-surface-variant);
	}
</style>
