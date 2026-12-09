<script lang="ts">
	import { onMount } from 'svelte';
	import { flip } from 'svelte/animate';
	import { slide } from 'svelte/transition';
	import {
		Button,
		Card,
		SelectOutlined,
		Switch,
		Tabs,
		TextFieldOutlined,
		TextFieldOutlinedMultiline,
		snackbar
	} from 'm3-svelte';
	import GeofenceBadge from '$lib/components/GeofenceBadge.svelte';
	import {
		apiFetch,
		type HolidayItem,
		type SchoolSettingsResponse
	} from '$lib/api/client';
	import { flipPreset, slideTabPreset } from '$lib/motion/presets';

	let { data } = $props();

	let activeTab = $state('profile');
	let settings = $state<SchoolSettingsResponse | null>(null);
	let holidays = $state<HolidayItem[]>([]);
	let saving = $state(false);

	// Profile fields
	let schoolName = $state('');
	let npsn = $state('');
	let accreditation = $state('');
	let address = $state('');
	let city = $state('');
	let province = $state('');
	let postalCode = $state('');
	let phone = $state('');
	let email = $state('');
	let website = $state('');
	let principalName = $state('');
	let principalNip = $state('');
	let logoFile = $state<File | null>(null);

	// Geofence fields
	let latitude = $state('-6.200000');
	let longitude = $state('106.816666');
	let radiusMeters = $state('100');
	let geofenceEnabled = $state(true);

	// Schedule fields
	let checkInStart = $state('06:00:00');
	let checkInDeadline = $state('07:15:00');
	let checkOutStart = $state('14:00:00');
	let timezone = $state('Asia/Jakarta');

	// Holiday fields
	let newHolidayDate = $state('');
	let newHolidayDesc = $state('');

	const canEdit = $derived(data.user.role === 'ADMIN' || data.user.role === 'OPERATOR');
	const canEditGeofence = $derived(
		data.user.role === 'ADMIN' ||
			(data.user.role === 'OPERATOR' && (settings?.geofence.operator_can_toggle_geofence ?? false))
	);

	function hydrate(s: SchoolSettingsResponse) {
		settings = s;
		schoolName = s.profile.school_name;
		npsn = s.profile.npsn ?? '';
		accreditation = s.profile.accreditation ?? '';
		address = s.profile.address;
		city = s.profile.city;
		province = s.profile.province;
		postalCode = s.profile.postal_code ?? '';
		phone = s.profile.phone ?? '';
		email = s.profile.email ?? '';
		website = s.profile.website ?? '';
		principalName = s.profile.principal_name ?? '';
		principalNip = s.profile.principal_nip ?? '';

		latitude = String(s.geofence.latitude);
		longitude = String(s.geofence.longitude);
		radiusMeters = String(s.geofence.radius_meters);
		geofenceEnabled = s.geofence.geofence_enabled;

		checkInStart = s.schedule.check_in_start;
		checkInDeadline = s.schedule.check_in_deadline;
		checkOutStart = s.schedule.check_out_start;
		timezone = s.schedule.timezone;
	}

	async function loadAll() {
		try {
			const [s, h] = await Promise.all([
				apiFetch<SchoolSettingsResponse>('/web/settings'),
				apiFetch<HolidayItem[]>('/web/holidays')
			]);
			hydrate(s);
			holidays = h;
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal memuat pengaturan sekolah.');
		}
	}

	async function saveProfile(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		try {
			const updated = await apiFetch<SchoolSettingsResponse>('/web/settings/school', {
				method: 'PUT',
				body: JSON.stringify({
					school_name: schoolName,
					npsn: npsn || null,
					accreditation: accreditation || null,
					address,
					city,
					province,
					postal_code: postalCode || null,
					phone: phone || null,
					email: email || null,
					website: website || null,
					principal_name: principalName || null,
					principal_nip: principalNip || null
				})
			});
			hydrate(updated);
			snackbar('Profil & data sekolah berhasil disimpan.');
		} catch (err) {
			snackbar(err instanceof Error ? err.message : 'Gagal menyimpan profil.');
		} finally {
			saving = false;
		}
	}

	async function uploadLogo() {
		if (!logoFile) return;
		saving = true;
		try {
			const fd = new FormData();
			fd.append('logo', logoFile);
			const updated = await apiFetch<SchoolSettingsResponse>('/web/settings/school/logo', {
				method: 'POST',
				body: fd
			});
			hydrate(updated);
			logoFile = null;
			snackbar('Logo sekolah diperbarui.');
		} catch (err) {
			snackbar(err instanceof Error ? err.message : 'Gagal mengunggah logo.');
		} finally {
			saving = false;
		}
	}

	async function saveGeofence(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		try {
			const updated = await apiFetch<SchoolSettingsResponse>('/web/settings/geofence', {
				method: 'PUT',
				body: JSON.stringify({
					latitude: Number(latitude),
					longitude: Number(longitude),
					radius_meters: Number(radiusMeters),
					geofence_enabled: geofenceEnabled
				})
			});
			hydrate(updated);
			snackbar('Konfigurasi geofence & Lock Location disimpan.');
		} catch (err) {
			snackbar(err instanceof Error ? err.message : 'Gagal menyimpan geofence.');
		} finally {
			saving = false;
		}
	}

	function useBrowserCoordinates() {
		if (!navigator.geolocation) {
			snackbar('Browser tidak mendukung geolokasi.');
			return;
		}
		navigator.geolocation.getCurrentPosition(
			(pos) => {
				latitude = pos.coords.latitude.toFixed(6);
				longitude = pos.coords.longitude.toFixed(6);
				snackbar('Koordinat GPS perangkat diisi ke form.');
			},
			() => snackbar('Gagal mengambil lokasi browser.')
		);
	}

	async function saveSchedule(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		try {
			const normalizeTime = (t: string) => (t.length === 5 ? `${t}:00` : t);
			const updated = await apiFetch<SchoolSettingsResponse>('/web/settings/schedule', {
				method: 'PUT',
				body: JSON.stringify({
					check_in_start: normalizeTime(checkInStart),
					check_in_deadline: normalizeTime(checkInDeadline),
					check_out_start: normalizeTime(checkOutStart),
					timezone
				})
			});
			hydrate(updated);
			snackbar('Jam kerja & zona waktu berhasil disimpan.');
		} catch (err) {
			snackbar(err instanceof Error ? err.message : 'Gagal menyimpan jam kerja.');
		} finally {
			saving = false;
		}
	}

	async function addHoliday(e: SubmitEvent) {
		e.preventDefault();
		if (!newHolidayDate || !newHolidayDesc.trim()) return;
		saving = true;
		try {
			const created = await apiFetch<HolidayItem>('/web/holidays', {
				method: 'POST',
				body: JSON.stringify({
					holiday_date: newHolidayDate,
					description: newHolidayDesc
				})
			});
			holidays = [...holidays, created].sort((a, b) =>
				a.holiday_date.localeCompare(b.holiday_date)
			);
			newHolidayDate = '';
			newHolidayDesc = '';
			snackbar('Hari libur ditambahkan.');
		} catch (err) {
			snackbar(err instanceof Error ? err.message : 'Gagal menambah hari libur.');
		} finally {
			saving = false;
		}
	}

	async function deleteHoliday(id: string) {
		try {
			await apiFetch(`/web/holidays/${id}`, { method: 'DELETE' });
			holidays = holidays.filter((h) => h.id !== id);
			snackbar('Hari libur dihapus.');
		} catch (err) {
			snackbar(err instanceof Error ? err.message : 'Gagal menghapus hari libur.');
		}
	}

	onMount(() => {
		void loadAll();
	});
</script>

<section class="page-header">
	<div>
		<h1>Data & Pengaturan Sekolah</h1>
		<p class="subtitle">
			Identitas sekolah untuk Kop Surat Laporan, konfigurasi Lock Location, jam kerja, dan hari libur.
		</p>
	</div>
	{#if settings}
		<GeofenceBadge
			enabled={settings.geofence.geofence_enabled}
			radiusMeters={settings.geofence.radius_meters}
		/>
	{/if}
</section>

<Tabs
	bind:tab={activeTab}
	items={[
		{ name: 'Profil & Logo', value: 'profile' },
		{ name: 'Geofence & Lokasi', value: 'geofence' },
		{ name: 'Jam Kerja', value: 'schedule' },
		{ name: 'Hari Libur', value: 'holidays' }
	]}
/>

{#if activeTab === 'profile'}
	<div transition:slide={slideTabPreset}>
		<Card variant="elevated">
			<div class="section-body">
				<div class="logo-row">
					{#if settings?.profile.logo_url}
						<img src={settings.profile.logo_url} alt="Logo Sekolah" class="logo-preview" />
					{:else}
						<div class="logo-placeholder">Belum Ada Logo</div>
					{/if}
					{#if canEdit}
						<div class="logo-upload">
							<input
								type="file"
								accept="image/png,image/jpeg"
								onchange={(e) => {
									const target = e.currentTarget;
									logoFile = target.files?.[0] ?? null;
								}}
							/>
							<Button variant="tonal" onclick={uploadLogo} disabled={!logoFile || saving}>
								Unggah Logo (PNG/JPG, maks 2 MB)
							</Button>
						</div>
					{/if}
				</div>

				<form class="form-grid" onsubmit={saveProfile}>
					<TextFieldOutlined label="Nama Sekolah" bind:value={schoolName} required disabled={!canEdit} />
					<TextFieldOutlined label="NPSN" bind:value={npsn} disabled={!canEdit} />
					<TextFieldOutlined label="Akreditasi" bind:value={accreditation} disabled={!canEdit} />
					<TextFieldOutlined label="Kota / Kabupaten" bind:value={city} disabled={!canEdit} />
					<TextFieldOutlined label="Provinsi" bind:value={province} disabled={!canEdit} />
					<TextFieldOutlined label="Kode Pos" bind:value={postalCode} disabled={!canEdit} />
					<TextFieldOutlined label="Telepon" bind:value={phone} disabled={!canEdit} />
					<TextFieldOutlined label="Email Sekolah" bind:value={email} disabled={!canEdit} />
					<TextFieldOutlined label="Website" bind:value={website} disabled={!canEdit} />
					<TextFieldOutlined label="Nama Kepala Sekolah" bind:value={principalName} disabled={!canEdit} />
					<TextFieldOutlined label="NIP Kepala Sekolah" bind:value={principalNip} disabled={!canEdit} />
					<div class="full-span">
						<TextFieldOutlinedMultiline label="Alamat Lengkap" bind:value={address} disabled={!canEdit} />
					</div>
					{#if canEdit}
						<div class="full-span action-right">
							<Button variant="filled" disabled={saving}>
								{saving ? 'Menyimpan...' : 'Simpan Profil Sekolah'}
							</Button>
						</div>
					{/if}
				</form>
			</div>
		</Card>
	</div>
{:else if activeTab === 'geofence'}
	<div transition:slide={slideTabPreset}>
		<Card variant="elevated">
			<form class="section-body form-grid" onsubmit={saveGeofence}>
				<div class="full-span switch-banner">
					<div>
						<strong>Lock Location (Geofence Absensi)</strong>
						<p class="muted">
							Saat nonaktif, guru tetap bisa absen dari lokasi mana saja (tercatat sebagai bypass geofence).
						</p>
					</div>
					<Switch bind:checked={geofenceEnabled} disabled={!canEditGeofence} />
				</div>

				<TextFieldOutlined label="Latitude Sekolah" bind:value={latitude} required disabled={!canEditGeofence} />
				<TextFieldOutlined label="Longitude Sekolah" bind:value={longitude} required disabled={!canEditGeofence} />
				<TextFieldOutlined
					label="Radius Geofence (meter)"
					type="number"
					min="1"
					max="10000"
					bind:value={radiusMeters}
					required
					disabled={!canEditGeofence}
				/>

				<div class="full-span map-preview">
					<iframe
						title="Pratinjau Lokasi Sekolah"
						src={`https://www.openstreetmap.org/export/embed.html?bbox=${Number(longitude) - 0.004}%2C${Number(latitude) - 0.004}%2C${Number(longitude) + 0.004}%2C${Number(latitude) + 0.004}&layer=mapnik&marker=${latitude}%2C${longitude}`}
					></iframe>
				</div>

				{#if canEditGeofence}
					<div class="full-span action-between">
						<Button variant="outlined" onclick={useBrowserCoordinates}>
							Ambil Koordinat Perangkat Ini
						</Button>
						<Button variant="filled" disabled={saving}>
							{saving ? 'Menyimpan...' : 'Simpan Pengaturan Geofence'}
						</Button>
					</div>
				{/if}
			</form>
		</Card>
	</div>
{:else if activeTab === 'schedule'}
	<div transition:slide={slideTabPreset}>
		<Card variant="elevated">
			<form class="section-body form-grid" onsubmit={saveSchedule}>
				<TextFieldOutlined
					label="Jam Mulai Check-In"
					type="time"
					step="1"
					bind:value={checkInStart}
					disabled={!canEdit}
				/>
				<TextFieldOutlined
					label="Batas Tepat Waktu (Deadline)"
					type="time"
					step="1"
					bind:value={checkInDeadline}
					disabled={!canEdit}
				/>
				<TextFieldOutlined
					label="Jam Mulai Check-Out"
					type="time"
					step="1"
					bind:value={checkOutStart}
					disabled={!canEdit}
				/>
				<SelectOutlined
					label="Zona Waktu Sekolah"
					bind:value={timezone}
					disabled={!canEdit}
					options={[
						{ text: 'WIB — Asia/Jakarta', value: 'Asia/Jakarta' },
						{ text: 'WITA — Asia/Makassar', value: 'Asia/Makassar' },
						{ text: 'WIT — Asia/Jayapura', value: 'Asia/Jayapura' }
					]}
				/>

				{#if canEdit}
					<div class="full-span action-right">
						<Button variant="filled" disabled={saving}>
							{saving ? 'Menyimpan...' : 'Simpan Jam Kerja'}
						</Button>
					</div>
				{/if}
			</form>
		</Card>
	</div>
{:else}
	<div transition:slide={slideTabPreset} class="holiday-stack">
		{#if canEdit}
			<form class="glass-surface holiday-form" onsubmit={addHoliday}>
				<TextFieldOutlined label="Tanggal Libur" type="date" bind:value={newHolidayDate} required />
				<TextFieldOutlined label="Keterangan Libur" bind:value={newHolidayDesc} required />
				<Button variant="filled" disabled={saving}>+ Tambah Libur</Button>
			</form>
		{/if}

		<div class="glass-surface holiday-list">
			{#each holidays as h (h.id)}
				<div class="holiday-row" animate:flip={flipPreset}>
					<div>
						<strong>{h.holiday_date}</strong>
						<div class="muted">{h.description}</div>
					</div>
					{#if canEdit}
						<Button variant="text" onclick={() => deleteHoliday(h.id)}>Hapus</Button>
					{/if}
				</div>
			{:else}
				<div class="empty-msg">Belum ada hari libur terdaftar.</div>
			{/each}
		</div>
	</div>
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

	.subtitle,
	.muted {
		margin: 4px 0 0;
		color: var(--m3c-on-surface-variant);
		font-size: 0.88rem;
	}

	.section-body {
		padding: 12px;
		display: flex;
		flex-direction: column;
		gap: 18px;
	}

	.logo-row {
		display: flex;
		align-items: center;
		gap: 18px;
		flex-wrap: wrap;
		padding-bottom: 12px;
		border-bottom: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 40%, transparent);
	}

	.logo-preview {
		width: 84px;
		height: 84px;
		border-radius: 18px;
		object-fit: cover;
		border: 1px solid var(--m3c-outline-variant);
	}

	.logo-placeholder {
		width: 84px;
		height: 84px;
		border-radius: 18px;
		display: grid;
		place-items: center;
		text-align: center;
		font-size: 0.75rem;
		background: var(--m3c-surface-container-high);
		color: var(--m3c-on-surface-variant);
		padding: 8px;
	}

	.logo-upload {
		display: flex;
		align-items: center;
		gap: 12px;
		flex-wrap: wrap;
	}

	.form-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
		gap: 14px;
	}

	.full-span {
		grid-column: 1 / -1;
	}

	.switch-banner {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 16px;
		padding: 14px 16px;
		border-radius: 16px;
		background: var(--m3c-surface-container);
	}

	.map-preview iframe {
		width: 100%;
		height: 260px;
		border: 0;
		border-radius: 16px;
	}

	.action-right {
		display: flex;
		justify-content: flex-end;
	}

	.action-between {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.holiday-stack {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.holiday-form {
		padding: 16px 20px;
		display: flex;
		gap: 14px;
		align-items: flex-end;
		flex-wrap: wrap;
	}

	.holiday-list {
		padding: 12px 18px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.holiday-row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 10px 8px;
		border-bottom: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 30%, transparent);
	}

	.holiday-row:last-child {
		border-bottom: none;
	}

	.empty-msg {
		padding: 28px;
		text-align: center;
		color: var(--m3c-on-surface-variant);
	}
</style>
