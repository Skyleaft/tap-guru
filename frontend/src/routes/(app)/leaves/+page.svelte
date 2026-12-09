<script lang="ts">
	import { onMount } from 'svelte';
	import { flip } from 'svelte/animate';
	import { fly } from 'svelte/transition';
	import { Button, Tabs, snackbar } from 'm3-svelte';
	import LeaveDialog from '$lib/components/LeaveDialog.svelte';
	import { apiFetch, type LeaveRequestItem, type LeaveStatus } from '$lib/api/client';
	import { flipPreset, flyRowPreset } from '$lib/motion/presets';

	let { data } = $props();

	let statusFilter = $state<string>('PENDING');
	let leaves = $state<LeaveRequestItem[]>([]);
	let loading = $state(false);

	let dialogOpen = $state(false);
	let selectedLeave = $state<LeaveRequestItem | null>(null);
	let dialogAction = $state<'APPROVED' | 'REJECTED'>('APPROVED');
	let submitting = $state(false);

	const canReview = $derived(data.user.role === 'KEPALA_SEKOLAH' || data.user.role === 'ADMIN');

	async function loadLeaves() {
		loading = true;
		try {
			const query = statusFilter === 'ALL' ? '' : `?status=${statusFilter}`;
			leaves = await apiFetch<LeaveRequestItem[]>(`/web/leaves${query}`);
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal memuat pengajuan.');
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		void statusFilter;
		void loadLeaves();
	});

	function openReview(item: LeaveRequestItem, action: 'APPROVED' | 'REJECTED') {
		selectedLeave = item;
		dialogAction = action;
		dialogOpen = true;
	}

	async function submitReview(note: string) {
		if (!selectedLeave) return;
		submitting = true;
		try {
			await apiFetch(`/web/leaves/${selectedLeave.id}/review`, {
				method: 'PATCH',
				body: JSON.stringify({
					status: dialogAction as LeaveStatus,
					review_note: note
				})
			});
			snackbar(
				dialogAction === 'APPROVED'
					? 'Pengajuan disetujui & notifikasi dikirim ke guru.'
					: 'Pengajuan ditolak & notifikasi dikirim ke guru.'
			);
			dialogOpen = false;
			await loadLeaves();
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal menyimpan tinjauan.');
		} finally {
			submitting = false;
		}
	}

	onMount(() => {
		void loadLeaves();
	});
</script>

<section class="page-header">
	<div>
		<h1>Persetujuan Cuti, Izin & Sakit</h1>
		<p class="subtitle">
			{#if canReview}
				Kepala Sekolah dan Admin dapat menyetujui atau menolak pengajuan beserta catatan.
			{:else}
				Mode baca saja untuk Operator. Persetujuan dilakukan oleh Kepala Sekolah atau Admin.
			{/if}
		</p>
	</div>
	<Button variant="tonal" onclick={loadLeaves} disabled={loading}>Muat Ulang</Button>
</section>

<Tabs
	bind:tab={statusFilter}
	items={[
		{ name: 'Menunggu (Pending)', value: 'PENDING' },
		{ name: 'Disetujui', value: 'APPROVED' },
		{ name: 'Ditolak', value: 'REJECTED' },
		{ name: 'Semua', value: 'ALL' }
	]}
/>

<div class="leaves-grid">
	{#each leaves as item (item.id)}
		<article class="glass-surface leave-card" animate:flip={flipPreset} in:fly={flyRowPreset}>
			<div class="leave-head">
				<div>
					<h3>{item.full_name ?? item.email ?? 'Guru'}</h3>
					<span class="leave-dates">
						{item.leave_type} • {item.start_date} s.d. {item.end_date}
					</span>
				</div>
				<span class={`status-pill status-${item.status.toLowerCase()}`}>{item.status}</span>
			</div>

			<p class="leave-reason">{item.reason}</p>

			{#if item.review_note}
				<p class="review-note"><strong>Catatan Peninjau:</strong> {item.review_note}</p>
			{/if}

			<div class="leave-footer">
				{#if item.attachment_url}
					<Button variant="text" href={item.attachment_url} target="_blank">
						Lihat Lampiran
					</Button>
				{:else}
					<span class="no-attach">Tanpa lampiran</span>
				{/if}

				{#if canReview && item.status === 'PENDING'}
					<div class="review-buttons">
						<Button variant="outlined" onclick={() => openReview(item, 'REJECTED')}>
							Tolak
						</Button>
						<Button variant="filled" onclick={() => openReview(item, 'APPROVED')}>
							Setujui
						</Button>
					</div>
				{/if}
			</div>
		</article>
	{:else}
		<div class="glass-surface empty-state">
			Tidak ada pengajuan pada kategori ini.
		</div>
	{/each}
</div>

<LeaveDialog
	bind:open={dialogOpen}
	leave={selectedLeave}
	action={dialogAction}
	{submitting}
	onSubmit={submitReview}
/>

<style>
	.page-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 16px;
		flex-wrap: wrap;
	}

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

	.leaves-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
		gap: 16px;
	}

	.leave-card {
		padding: 18px 20px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.leave-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 10px;
	}

	.leave-head h3 {
		margin: 0;
		font-size: 1.05rem;
	}

	.leave-dates {
		font-size: 0.82rem;
		color: var(--m3c-on-surface-variant);
	}

	.leave-reason {
		margin: 0;
		font-size: 0.92rem;
		line-height: 1.45;
	}

	.review-note {
		margin: 0;
		padding: 8px 12px;
		border-radius: 12px;
		background: var(--m3c-surface-container);
		font-size: 0.85rem;
	}

	.leave-footer {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 10px;
		margin-top: auto;
	}

	.no-attach {
		font-size: 0.8rem;
		color: var(--m3c-on-surface-variant);
	}

	.review-buttons {
		display: flex;
		gap: 8px;
	}

	.empty-state {
		grid-column: 1 / -1;
		padding: 40px;
		text-align: center;
		color: var(--m3c-on-surface-variant);
	}
</style>
