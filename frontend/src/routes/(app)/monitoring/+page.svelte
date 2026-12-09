<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { flip } from 'svelte/animate';
	import { fly } from 'svelte/transition';
	import { Button, Card, LinearProgress } from 'm3-svelte';
	import GeofenceBadge from '$lib/components/GeofenceBadge.svelte';
	import { flipPreset, flyRowPreset, createKpiSpring } from '$lib/motion/presets';
	import { monitoringStore } from '$lib/stores/monitoring.svelte';

	const hadirSpring = createKpiSpring(0);
	const terlambatSpring = createKpiSpring(0);
	const izinSpring = createKpiSpring(0);
	const belumSpring = createKpiSpring(0);
	const progressSpring = createKpiSpring(0);

	$effect(() => {
		const kpi = monitoringStore.data?.kpi;
		if (!kpi) return;
		hadirSpring.target = kpi.hadir;
		terlambatSpring.target = kpi.terlambat;
		izinSpring.target = kpi.izin_cuti_sakit;
		belumSpring.target = kpi.belum_absen;
		const attended = kpi.hadir + kpi.terlambat;
		progressSpring.target = kpi.total_teachers > 0 ? (attended / kpi.total_teachers) * 100 : 0;
	});

	onMount(() => {
		void monitoringStore.refresh();
		monitoringStore.connectSse();
	});

	onDestroy(() => {
		monitoringStore.disconnectSse();
	});

	function formatTime(iso: string | null, tz: string | undefined) {
		if (!iso) return '-';
		try {
			return new Date(iso).toLocaleTimeString('id-ID', {
				hour: '2-digit',
				minute: '2-digit',
				second: '2-digit',
				timeZone: tz ?? 'Asia/Jakarta'
			});
		} catch {
			return iso;
		}
	}

	function statusClass(status: string | null) {
		if (!status) return 'status-belum';
		return `status-${status.toLowerCase()}`;
	}
</script>

<section class="page-header">
	<div>
		<h1>Monitoring Realtime</h1>
		<p class="subtitle">
			Pemantauan kehadiran guru hari ini ({monitoringStore.data?.date ?? '-'}) •
			<span class:live-ok={monitoringStore.sseConnected} class="sse-dot">
				{monitoringStore.sseConnected ? 'SSE Live Terhubung' : 'Menghubungkan SSE...'}
			</span>
		</p>
	</div>

	<div class="header-actions">
		{#if monitoringStore.data}
			<GeofenceBadge enabled={monitoringStore.data.geofence_enabled} />
		{/if}
		<Button variant="tonal" onclick={() => monitoringStore.refresh()} disabled={monitoringStore.loading}>
			{monitoringStore.loading ? 'Memuat...' : 'Muat Ulang'}
		</Button>
	</div>
</section>

<section class="kpi-grid">
	<Card variant="filled">
		<div class="kpi-card">
			<span class="kpi-label">Hadir Tepat Waktu</span>
			<strong class="kpi-value">{Math.round(hadirSpring.current)}</strong>
		</div>
	</Card>
	<Card variant="filled">
		<div class="kpi-card">
			<span class="kpi-label">Terlambat</span>
			<strong class="kpi-value warn">{Math.round(terlambatSpring.current)}</strong>
		</div>
	</Card>
	<Card variant="filled">
		<div class="kpi-card">
			<span class="kpi-label">Izin / Sakit / Cuti</span>
			<strong class="kpi-value info">{Math.round(izinSpring.current)}</strong>
		</div>
	</Card>
	<Card variant="filled">
		<div class="kpi-card">
			<span class="kpi-label">Belum Absen</span>
			<strong class="kpi-value muted">{Math.round(belumSpring.current)}</strong>
		</div>
	</Card>
</section>

<div class="glass-surface progress-card">
	<div class="progress-head">
		<span id="attendance-progress-label">Tingkat Kehadiran Hari Ini</span>
		<strong>{Math.round(progressSpring.current)}% ({(monitoringStore.data?.kpi.hadir ?? 0) + (monitoringStore.data?.kpi.terlambat ?? 0)} / {monitoringStore.data?.kpi.total_teachers ?? 0} guru)</strong>
	</div>
	<LinearProgress percent={progressSpring.current} aria-labelledby="attendance-progress-label" />
</div>

{#if monitoringStore.error}
	<div class="error-box">{monitoringStore.error}</div>
{/if}

<div class="glass-surface list-card">
	<div class="list-head">
		<h2>Daftar Kehadiran Guru</h2>
		{#if monitoringStore.lastEvent}
			<span class="event-pill" transition:fly={flyRowPreset}>
				Event terbaru: {monitoringStore.lastEvent.full_name} ({monitoringStore.lastEvent.event_type})
			</span>
		{/if}
	</div>

	<div class="teacher-list">
		{#each monitoringStore.data?.records ?? [] as row (row.user_id)}
			<div class="teacher-row" animate:flip={flipPreset} in:fly={flyRowPreset}>
				<div class="teacher-main">
					<div class="avatar">{row.full_name.slice(0, 1).toUpperCase()}</div>
					<div>
						<div class="teacher-name">{row.full_name}</div>
						<div class="teacher-meta">
							{row.nip ? `NIP ${row.nip}` : row.email}
							{#if row.check_in_distance_m !== null}
								• Jarak {Math.round(row.check_in_distance_m)}m
							{/if}
							{#if row.geofence_bypassed}
								• Bypass Geofence
							{/if}
						</div>
					</div>
				</div>

				<div class="teacher-times">
					<span>Masuk: <strong>{formatTime(row.check_in_at, monitoringStore.data?.timezone)}</strong></span>
					<span>Pulang: <strong>{formatTime(row.check_out_at, monitoringStore.data?.timezone)}</strong></span>
				</div>

				<div class="teacher-status">
					<span class={`status-pill ${statusClass(row.status)}`}>
						{row.status ?? 'BELUM ABSEN'}
						{#if row.status === 'TERLAMBAT' && row.late_minutes > 0}
							(+{row.late_minutes}m)
						{/if}
					</span>
				</div>
			</div>
		{:else}
			<div class="empty-msg">Belum ada guru aktif terdaftar.</div>
		{/each}
	</div>
</div>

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

	.sse-dot {
		font-weight: 600;
		color: var(--m3c-error);
	}

	.sse-dot.live-ok {
		color: light-dark(#15803d, #86efac);
	}

	.header-actions {
		display: flex;
		align-items: center;
		gap: 10px;
		flex-wrap: wrap;
	}

	.kpi-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
		gap: 14px;
	}

	.kpi-card {
		padding: 16px 18px;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.kpi-label {
		font-size: 0.84rem;
		color: var(--m3c-on-surface-variant);
		font-weight: 500;
	}

	.kpi-value {
		font-size: 2rem;
		line-height: 1.1;
		color: var(--m3c-primary);
	}

	.kpi-value.warn {
		color: light-dark(#b45309, #fbbf24);
	}

	.kpi-value.info {
		color: var(--m3c-tertiary);
	}

	.kpi-value.muted {
		color: var(--m3c-on-surface-variant);
	}

	.progress-card {
		padding: 16px 20px;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.progress-head {
		display: flex;
		justify-content: space-between;
		font-size: 0.9rem;
		gap: 12px;
		flex-wrap: wrap;
	}

	.error-box {
		padding: 14px 18px;
		border-radius: 16px;
		background: var(--m3c-error-container);
		color: var(--m3c-on-error-container);
	}

	.list-card {
		padding: 18px 20px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.list-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 12px;
		flex-wrap: wrap;
	}

	.list-head h2 {
		margin: 0;
		font-size: 1.12rem;
	}

	.event-pill {
		font-size: 0.8rem;
		padding: 5px 12px;
		border-radius: 999px;
		background: var(--m3c-primary-container);
		color: var(--m3c-on-primary-container);
		font-weight: 600;
	}

	.teacher-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.teacher-row {
		display: grid;
		grid-template-columns: minmax(220px, 1.4fr) minmax(180px, 1fr) auto;
		align-items: center;
		gap: 14px;
		padding: 12px 16px;
		border-radius: 16px;
		background: color-mix(in srgb, var(--m3c-surface) 75%, transparent);
		border: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 35%, transparent);
	}

	.teacher-main {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.avatar {
		width: 40px;
		height: 40px;
		border-radius: 50%;
		display: grid;
		place-items: center;
		font-weight: 700;
		background: var(--m3c-secondary-container);
		color: var(--m3c-on-secondary-container);
		flex-shrink: 0;
	}

	.teacher-name {
		font-weight: 600;
	}

	.teacher-meta {
		font-size: 0.8rem;
		color: var(--m3c-on-surface-variant);
	}

	.teacher-times {
		display: flex;
		gap: 16px;
		font-size: 0.86rem;
		color: var(--m3c-on-surface-variant);
		flex-wrap: wrap;
	}

	.empty-msg {
		text-align: center;
		padding: 32px;
		color: var(--m3c-on-surface-variant);
	}

	@media (max-width: 760px) {
		.teacher-row {
			grid-template-columns: 1fr;
		}
	}
</style>
