<script lang="ts">
	import { onMount } from 'svelte';
	import type * as Leaflet from 'leaflet';
	import 'leaflet/dist/leaflet.css';
	import { Button, Icon, TextFieldOutlined, snackbar } from 'm3-svelte';
	import iconSearch from '@ktibow/iconset-material-symbols/search';

	let {
		latitude = -6.2,
		longitude = 106.816666,
		radiusMeters = 100,
		disabled = false,
		onChange
	}: {
		latitude: number;
		longitude: number;
		radiusMeters?: number;
		disabled?: boolean;
		onChange?: (lat: number, lng: number) => void;
	} = $props();

	let mapEl = $state<HTMLDivElement | null>(null);
	let searchQuery = $state('');
	let searching = $state(false);
	let mapReady = $state(false);

	let LRef: typeof Leaflet | null = null;
	let map: Leaflet.Map | null = null;
	let marker: Leaflet.Marker | null = null;
	let circle: Leaflet.Circle | null = null;

	function validCoord(lat: number, lng: number): boolean {
		return (
			Number.isFinite(lat) &&
			Number.isFinite(lng) &&
			lat >= -90 &&
			lat <= 90 &&
			lng >= -180 &&
			lng <= 180
		);
	}

	function createPinIcon(L: typeof Leaflet): Leaflet.DivIcon {
		return L.divIcon({
			className: 'tapguru-map-pin-wrap',
			html: '<div class="tapguru-map-pin"><div class="tapguru-map-pin-dot"></div></div>',
			iconSize: [32, 40],
			iconAnchor: [16, 40]
		});
	}

	function updateCoordinates(lat: number, lng: number) {
		const roundedLat = Number(lat.toFixed(6));
		const roundedLng = Number(lng.toFixed(6));
		marker?.setLatLng([roundedLat, roundedLng]);
		circle?.setLatLng([roundedLat, roundedLng]);
		onChange?.(roundedLat, roundedLng);
	}

	async function searchLocation() {
		const q = searchQuery.trim();
		if (!q || disabled) return;
		searching = true;
		try {
			const url = `https://nominatim.openstreetmap.org/search?format=json&limit=1&q=${encodeURIComponent(q)}`;
			const resp = await fetch(url, {
				headers: { Accept: 'application/json' }
			});
			if (!resp.ok) throw new Error('Gagal mencari lokasi.');
			const results = (await resp.json()) as Array<{ lat: string; lon: string; display_name: string }>;
			if (results.length === 0) {
				snackbar('Lokasi tidak ditemukan. Coba kata kunci lebih spesifik.');
				return;
			}
			const lat = Number(results[0].lat);
			const lng = Number(results[0].lon);
			if (validCoord(lat, lng)) {
				updateCoordinates(lat, lng);
				map?.setView([lat, lng], 17, { animate: true });
				snackbar('Titik peta dipindahkan ke hasil pencarian.');
			}
		} catch {
			snackbar('Gagal mencari lokasi.');
		} finally {
			searching = false;
		}
	}

	onMount(() => {
		let disposed = false;

		(async () => {
			if (!mapEl) return;
			const L = await import('leaflet');
			if (disposed || !mapEl) return;
			LRef = L;

			const initLat = validCoord(latitude, longitude) ? latitude : -6.2;
			const initLng = validCoord(latitude, longitude) ? longitude : 106.816666;

			map = L.map(mapEl, {
				center: [initLat, initLng],
				zoom: 17
			});

			L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
				attribution: '&copy; OpenStreetMap contributors',
				maxZoom: 19
			}).addTo(map);

			marker = L.marker([initLat, initLng], {
				draggable: !disabled,
				icon: createPinIcon(L)
			}).addTo(map);

			circle = L.circle([initLat, initLng], {
				radius: Math.max(10, radiusMeters),
				color: '#0786d5',
				fillColor: '#0786d5',
				fillOpacity: 0.16,
				weight: 2
			}).addTo(map);

			if (!disabled) {
				marker.on('dragend', () => {
					const pos = marker?.getLatLng();
					if (pos) updateCoordinates(pos.lat, pos.lng);
				});

				map.on('click', (e: Leaflet.LeafletMouseEvent) => {
					updateCoordinates(e.latlng.lat, e.latlng.lng);
				});
			}

			mapReady = true;
			setTimeout(() => map?.invalidateSize(), 150);
		})();

		return () => {
			disposed = true;
			mapReady = false;
			map?.remove();
			map = null;
			marker = null;
			circle = null;
		};
	});

	$effect(() => {
		const lat = latitude;
		const lng = longitude;
		const radius = Math.max(10, Number.isFinite(radiusMeters) ? radiusMeters : 100);
		if (!mapReady || !map || !marker || !circle || !LRef) return;

		if (validCoord(lat, lng)) {
			const current = marker.getLatLng();
			const changed = Math.abs(current.lat - lat) > 1e-6 || Math.abs(current.lng - lng) > 1e-6;
			if (changed) {
				marker.setLatLng([lat, lng]);
				circle.setLatLng([lat, lng]);
				map.panTo([lat, lng], { animate: true });
			}
		}
		circle.setRadius(radius);
	});
</script>

<div class="map-picker-wrap">
	{#if !disabled}
		<div class="map-search-bar">
			<TextFieldOutlined
				label="Cari Lokasi Sekolah / Alamat"
				bind:value={searchQuery}
				onkeydown={(e) => {
					if (e.key === 'Enter') {
						e.preventDefault();
						void searchLocation();
					}
				}}
			/>
			<Button
				type="button"
				variant="tonal"
				iconType="left"
				onclick={searchLocation}
				disabled={searching || !searchQuery.trim()}
			>
				<Icon icon={iconSearch} />
				{searching ? 'Mencari...' : 'Cari'}
			</Button>
		</div>
	{/if}

	<div class="map-frame" bind:this={mapEl}></div>

	{#if !disabled}
		<p class="map-hint">
			Klik langsung pada peta atau geser pin biru untuk menandai titik lokasi sekolah. Lingkaran biru menunjukkan area radius geofence ({Math.round(radiusMeters)} m).
		</p>
	{/if}
</div>

<style>
	.map-picker-wrap {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.map-search-bar {
		display: flex;
		gap: 10px;
		align-items: center;
		flex-wrap: wrap;
	}

	.map-search-bar > :global(.m3-container) {
		flex: 1 1 260px;
		min-width: 0;
	}

	.map-frame {
		width: 100%;
		height: 340px;
		border-radius: 16px;
		overflow: hidden;
		border: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 65%, transparent);
		z-index: 1;
	}

	.map-hint {
		margin: 0;
		font-size: 0.82rem;
		color: var(--m3c-on-surface-variant);
	}

	:global(.tapguru-map-pin-wrap) {
		background: transparent;
		border: none;
	}

	:global(.tapguru-map-pin) {
		width: 28px;
		height: 28px;
		border-radius: 50% 50% 50% 0;
		background: var(--m3c-primary, #0786d5);
		transform: rotate(-45deg);
		display: flex;
		align-items: center;
		justify-content: center;
		box-shadow: 0 4px 12px rgba(0, 0, 0, 0.35);
		border: 2px solid #ffffff;
	}

	:global(.tapguru-map-pin-dot) {
		width: 10px;
		height: 10px;
		border-radius: 50%;
		background: #ffffff;
		transform: rotate(45deg);
	}
</style>
