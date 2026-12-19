<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import {
		Button,
		Card,
		Checkbox,
		Icon,
		SelectOutlined,
		TextFieldOutlined,
		TextFieldOutlinedMultiline,
		snackbar
	} from 'm3-svelte';
	import iconCampaign from '@ktibow/iconset-material-symbols/campaign';
	import iconDelete from '@ktibow/iconset-material-symbols/delete';
	import DataTable from '$lib/components/DataTable.svelte';
	import {
		apiFetch,
		type AuthUser,
		type BroadcastHistoryItem
	} from '$lib/api/client';
	import { flyRowPreset } from '$lib/motion/presets';

	let title = $state('');
	let body = $state('');
	let targetScope = $state<'ALL_GURU' | 'SELECTED_USERS'>('ALL_GURU');
	let selectedUserIds = $state<string[]>([]);
	let teachers = $state<AuthUser[]>([]);
	let history = $state<BroadcastHistoryItem[]>([]);
	let sending = $state(false);
	let deletingBatchId = $state<string | null>(null);

	async function loadInitial() {
		try {
			const [usersResp, histResp] = await Promise.all([
				apiFetch<AuthUser[]>('/web/users'),
				apiFetch<BroadcastHistoryItem[]>('/web/notifications/history')
			]);
			teachers = usersResp.filter((u) => u.is_active && u.role === 'GURU');
			history = histResp;
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal memuat riwayat pengumuman.');
		}
	}

	function toggleTeacher(id: string) {
		if (selectedUserIds.includes(id)) {
			selectedUserIds = selectedUserIds.filter((x) => x !== id);
		} else {
			selectedUserIds = [...selectedUserIds, id];
		}
	}

	async function handleSend(e: SubmitEvent) {
		e.preventDefault();
		if (!title.trim() || !body.trim()) {
			snackbar('Judul dan isi pengumuman wajib diisi.');
			return;
		}
		if (targetScope === 'SELECTED_USERS' && selectedUserIds.length === 0) {
			snackbar('Pilih minimal 1 guru penerima.');
			return;
		}

		sending = true;
		try {
			const res = await apiFetch<{ recipients_count: number }>('/web/notifications/broadcast', {
				method: 'POST',
				body: JSON.stringify({
					title,
					body,
					target_scope: targetScope,
					user_ids: targetScope === 'SELECTED_USERS' ? selectedUserIds : undefined
				})
			});
			snackbar(`Pengumuman terkirim ke ${res.recipients_count} guru.`);
			title = '';
			body = '';
			selectedUserIds = [];
			await loadInitial();
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal mengirim pengumuman.');
		} finally {
			sending = false;
		}
	}

	async function handleDelete(item: BroadcastHistoryItem) {
		if (!item.batch_id) {
			snackbar('Broadcast lama ini tidak memiliki batch ID untuk dihapus.');
			return;
		}
		if (!confirm(`Hapus broadcast "${item.title}" dari riwayat dan inbox guru?`)) {
			return;
		}
		deletingBatchId = item.batch_id;
		try {
			await apiFetch(`/web/notifications/history/${item.batch_id}`, {
				method: 'DELETE'
			});
			history = history.filter((h) => h.batch_id !== item.batch_id);
			snackbar('Broadcast berhasil dihapus.');
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal menghapus broadcast.');
		} finally {
			deletingBatchId = null;
		}
	}

	onMount(() => {
		void loadInitial();
	});
</script>

<section class="page-header">
	<div>
		<h1>Broadcast Notifikasi & Pengumuman</h1>
		<p class="subtitle">
			Notifikasi tersimpan di Inbox aplikasi mobile guru sekaligus dikirim via FCM push notification.
		</p>
	</div>
</section>

<div class="broadcast-grid">
	<Card variant="elevated">
		<form class="broadcast-form" onsubmit={handleSend}>
			<h2>Kirim Pengumuman Baru</h2>

			<TextFieldOutlined label="Judul Pengumuman" bind:value={title} required />
			<TextFieldOutlinedMultiline label="Isi Pesan" bind:value={body} required />

			<SelectOutlined
				label="Target Penerima"
				bind:value={targetScope}
				options={[
					{ text: 'Semua Guru Aktif', value: 'ALL_GURU' },
					{ text: 'Pilih Guru Tertentu', value: 'SELECTED_USERS' }
				]}
			/>

			{#if targetScope === 'SELECTED_USERS'}
				<div class="picker-box" transition:fly={flyRowPreset}>
					<p class="picker-label">Pilih Guru ({selectedUserIds.length} dipilih):</p>
					<div class="picker-list">
						{#each teachers as t (t.id)}
							<label class="picker-item">
								<Checkbox>
									<input
										type="checkbox"
										checked={selectedUserIds.includes(t.id)}
										onchange={() => toggleTeacher(t.id)}
									/>
								</Checkbox>
								<span>{t.full_name}</span>
							</label>
						{:else}
							<span class="muted">Belum ada guru aktif.</span>
						{/each}
					</div>
				</div>
			{/if}

			<Button variant="filled" iconType="left" disabled={sending}>
				<Icon icon={iconCampaign} />
				{sending ? 'Mengirim...' : 'Kirim Broadcast'}
			</Button>
		</form>
	</Card>

	<div class="history-pane">
		<h2>Riwayat Broadcast</h2>
		<DataTable
			headers={['Waktu', 'Judul & Pesan', 'Penerima', 'Pengirim', 'Aksi']}
			isEmpty={history.length === 0}
			emptyText="Belum ada broadcast yang dikirim."
		>
			{#each history as item (item.batch_id ?? `${item.created_at}-${item.title}`)}
				<tr>
					<td>{new Date(item.created_at).toLocaleString('id-ID')}</td>
					<td>
						<strong>{item.title}</strong>
						<div class="hist-body">{item.body}</div>
					</td>
					<td>{item.recipients_count} guru</td>
					<td>{item.created_by_name ?? '-'}</td>
					<td>
						<Button
							variant="text"
							size="s"
							iconType="full"
							title={item.batch_id ? 'Hapus broadcast' : 'Batch ID tidak tersedia'}
							disabled={!item.batch_id || deletingBatchId === item.batch_id}
							onclick={() => handleDelete(item)}
						>
							<Icon icon={iconDelete} />
						</Button>
					</td>
				</tr>
			{/each}
		</DataTable>
	</div>
</div>

<style>
	h1 {
		margin: 0;
		font-size: 1.6rem;
		font-weight: 700;
	}

	.subtitle {
		margin: 4px 0 0;
		color: var(--m3c-on-surface-variant);
		font-size: 0.9rem;
	}

	.broadcast-grid {
		display: grid;
		grid-template-columns: minmax(320px, 430px) 1fr;
		gap: 18px;
		align-items: start;
	}

	.broadcast-form {
		padding: 8px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.broadcast-form > :global(.m3-container) {
		width: 100%;
		min-width: 0;
	}

	.broadcast-form h2,
	.history-pane h2 {
		margin: 0 0 8px;
		font-size: 1.12rem;
	}

	.picker-box {
		padding: 12px;
		border-radius: 14px;
		background: var(--m3c-surface-container);
	}

	.picker-label {
		margin: 0 0 8px;
		font-size: 0.84rem;
		font-weight: 600;
	}

	.picker-list {
		max-height: 200px;
		overflow-y: auto;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.picker-item {
		display: flex;
		align-items: center;
		gap: 10px;
		font-size: 0.9rem;
		cursor: pointer;
	}

	.hist-body {
		font-size: 0.84rem;
		color: var(--m3c-on-surface-variant);
		margin-top: 2px;
	}

	.muted {
		font-size: 0.85rem;
		color: var(--m3c-on-surface-variant);
	}

	@media (max-width: 960px) {
		.broadcast-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
