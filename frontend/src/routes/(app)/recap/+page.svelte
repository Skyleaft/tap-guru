<script lang="ts">
	import { onMount } from 'svelte';
	import { Button, Icon, Tabs, TextFieldOutlined, snackbar } from 'm3-svelte';
	import iconDownload from '@ktibow/iconset-material-symbols/download';
	import DataTable from '$lib/components/DataTable.svelte';
	import { apiFetch, type AuthUser, type RecapResponse } from '$lib/api/client';

	const now = new Date();
	const firstDay = new Date(now.getFullYear(), now.getMonth(), 1).toISOString().slice(0, 10);
	const today = now.toISOString().slice(0, 10);

	let startDate = $state(firstDay);
	let endDate = $state(today);
	let selectedUserId = $state('');
	let teachers = $state<AuthUser[]>([]);
	let recap = $state<RecapResponse | null>(null);
	let loading = $state(false);
	let activeTab = $state('summary');

	async function loadTeachers() {
		try {
			const list = await apiFetch<AuthUser[]>('/web/users');
			teachers = list.filter((u) => u.can_attend);
		} catch {
			// ignore
		}
	}

	async function loadRecap() {
		loading = true;
		try {
			const params = new URLSearchParams({ start_date: startDate, end_date: endDate });
			if (selectedUserId) params.set('user_id', selectedUserId);
			recap = await apiFetch<RecapResponse>(`/web/recap?${params.toString()}`);
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal memuat rekap.');
		} finally {
			loading = false;
		}
	}

	function exportUrl(format: 'xlsx' | 'pdf') {
		const params = new URLSearchParams({
			format,
			start_date: startDate,
			end_date: endDate
		});
		if (selectedUserId) params.set('user_id', selectedUserId);
		return `/api/v1/web/recap/export?${params.toString()}`;
	}

	onMount(() => {
		void loadTeachers();
		void loadRecap();
	});
</script>

<section class="page-header">
	<div>
		<h1>Rekap & Ekspor Laporan</h1>
		<p class="subtitle">
			Perhitungan hari kerja efektif otomatis mengecualikan akhir pekan dan hari libur sekolah.
		</p>
	</div>

	<div class="export-actions">
		<Button variant="tonal" iconType="left" href={exportUrl('xlsx')} target="_blank">
			<Icon icon={iconDownload} />
			Ekspor XLSX
		</Button>
		<Button variant="filled" iconType="left" href={exportUrl('pdf')} target="_blank">
			<Icon icon={iconDownload} />
			Ekspor PDF (Kop Sekolah)
		</Button>
	</div>
</section>

<div class="glass-surface filter-bar">
	<TextFieldOutlined label="Tanggal Mulai" type="date" bind:value={startDate} />
	<TextFieldOutlined label="Tanggal Selesai" type="date" bind:value={endDate} />

	<label class="native-select">
		<span>Filter Guru</span>
		<select bind:value={selectedUserId}>
			<option value="">Semua Guru</option>
			{#each teachers as t}
				<option value={t.id}>{t.full_name}</option>
			{/each}
		</select>
	</label>

	<Button variant="filled" onclick={loadRecap} disabled={loading}>
		{loading ? 'Memuat...' : 'Tampilkan Rekap'}
	</Button>
</div>

<Tabs
	bind:tab={activeTab}
	items={[
		{ name: 'Ringkasan per Guru', value: 'summary' },
		{ name: 'Detail Harian', value: 'daily' }
	]}
/>

{#if activeTab === 'summary'}
	<DataTable
		headers={['NIP', 'Nama Guru', 'Hari Efektif', 'Hadir', 'Terlambat', 'Izin', 'Sakit', 'Cuti', 'Alpha', 'Total Telat']}
		isEmpty={!recap || recap.summary.length === 0}
		emptyText="Tidak ada data rekap untuk rentang tanggal ini."
	>
		{#each recap?.summary ?? [] as row (row.user_id)}
			<tr>
				<td>{row.nip ?? '-'}</td>
				<td><strong>{row.full_name}</strong></td>
				<td>{row.effective_days}</td>
				<td>{row.hadir}</td>
				<td>{row.terlambat}</td>
				<td>{row.izin}</td>
				<td>{row.sakit}</td>
				<td>{row.cuti}</td>
				<td>{row.alpha}</td>
				<td>{row.total_late_minutes} mnt</td>
			</tr>
		{/each}
	</DataTable>
{:else}
	<DataTable
		headers={['Tanggal', 'NIP', 'Nama Guru', 'Status', 'Terlambat', 'Bypass Geofence']}
		isEmpty={!recap || recap.daily.length === 0}
		emptyText="Tidak ada detail harian pada rentang tanggal ini."
	>
		{#each recap?.daily ?? [] as row (`${row.user_id}-${row.work_date}`)}
			<tr>
				<td>{row.work_date}</td>
				<td>{row.nip ?? '-'}</td>
				<td>{row.full_name}</td>
				<td>
					<span class={`status-pill status-${row.effective_status.toLowerCase()}`}>
						{row.effective_status}
					</span>
				</td>
				<td>{row.late_minutes > 0 ? `${row.late_minutes} mnt` : '-'}</td>
				<td>{row.geofence_bypassed ? 'Ya' : 'Tidak'}</td>
			</tr>
		{/each}
	</DataTable>
{/if}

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

	.export-actions {
		display: flex;
		gap: 10px;
		flex-wrap: wrap;
	}

	.filter-bar {
		padding: 16px 20px;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
		align-items: end;
		gap: 14px;
	}

	.filter-bar > :global(.m3-container) {
		width: 100%;
		min-width: 0;
	}

	.native-select {
		display: flex;
		flex-direction: column;
		gap: 6px;
		min-width: 0;
		width: 100%;
		font-size: 0.78rem;
		color: var(--m3c-on-surface-variant);
	}

	.native-select select {
		height: 52px;
		padding: 0 12px;
		border-radius: 8px;
		border: 1px solid var(--m3c-outline);
		background: var(--m3c-surface);
		color: var(--m3c-on-surface);
		font-size: 0.94rem;
	}
</style>
