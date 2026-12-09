<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { fade, fly } from 'svelte/transition';
	import { Button, Icon, NavCMLX, NavCMLXItem, snackbar } from 'm3-svelte';
	import iconDashboard from '@ktibow/iconset-material-symbols/dashboard';
	import iconCalendarMonth from '@ktibow/iconset-material-symbols/calendar-month';
	import iconEventAvailable from '@ktibow/iconset-material-symbols/event-available';
	import iconCampaign from '@ktibow/iconset-material-symbols/campaign';
	import iconGroup from '@ktibow/iconset-material-symbols/group';
	import iconSettings from '@ktibow/iconset-material-symbols/settings';
	import iconLogout from '@ktibow/iconset-material-symbols/logout';
	import AuroraBackground from '$lib/components/AuroraBackground.svelte';
	import { apiFetch } from '$lib/api/client';
	import { pageEnterPreset, pageExitPreset } from '$lib/motion/presets';

	let { data, children } = $props();

	const navItems = [
		{ href: '/monitoring', label: 'Monitoring', icon: iconDashboard },
		{ href: '/recap', label: 'Rekap', icon: iconCalendarMonth },
		{ href: '/leaves', label: 'Cuti & Izin', icon: iconEventAvailable },
		{ href: '/notifications', label: 'Broadcast', icon: iconCampaign },
		{ href: '/users', label: 'Pengguna', icon: iconGroup },
		{ href: '/settings', label: 'Sekolah', icon: iconSettings }
	];

	async function handleLogout() {
		try {
			await apiFetch('/auth/logout', { method: 'POST' });
		} catch {
			// ignore
		}
		snackbar('Anda telah keluar.');
		await goto('/login');
	}
</script>

<AuroraBackground />

<div class="app-shell">
	<aside class="nav-pane" aria-label="Navigasi Portal">
		<div class="nav-brand">
			{#if data.settings?.profile.logo_url}
				<img
					src={data.settings.profile.logo_url}
					alt="Logo Sekolah"
					class="school-logo"
				/>
			{:else}
				<img src="/tap-guru.png" alt="Logo TapGuru" class="school-logo" />
			{/if}
			<span class="brand-title">TapGuru</span>
		</div>

		<div class="nav-cmlx-wrap">
			<NavCMLX variant="auto">
				{#each navItems as item (item.href)}
					<NavCMLXItem
						variant="auto"
						href={item.href}
						text={item.label}
						icon={item.icon}
						selected={page.url.pathname.startsWith(item.href)}
					/>
				{/each}
			</NavCMLX>
		</div>
	</aside>

	<div class="content-pane">
		<div class="content-inner">
			<header class="topbar glass-surface">
				<div class="school-identity">
					<span class="school-name">
						{data.settings?.profile.school_name ?? 'TapGuru Sekolah Dasar'}
					</span>
					<span class="school-meta">
						NPSN {data.settings?.profile.npsn ?? '-'} • {data.settings?.profile.city ?? 'Indonesia'}
					</span>
				</div>

				<div class="user-controls">
					<div class="user-chip">
						<span class="user-name">{data.user.full_name}</span>
						<span class="role-badge">{data.user.role}</span>
					</div>
					<Button variant="outlined" size="s" iconType="left" onclick={handleLogout}>
						<Icon icon={iconLogout} />
						Keluar
					</Button>
				</div>
			</header>

			<main class="main-area">
				{#key page.url.pathname}
					<div
						class="page-stage"
						in:fly={pageEnterPreset}
						out:fade={pageExitPreset}
					>
						{@render children()}
					</div>
				{/key}
			</main>
		</div>
	</div>
</div>

<style>
	.app-shell {
		min-height: 100dvh;
		display: flex;
		flex-direction: row;
	}

	.nav-pane {
		flex-shrink: 0;
		position: sticky;
		top: 0;
		height: 100dvh;
		display: flex;
		flex-direction: column;
		padding-top: 16px;
		gap: 12px;
		background-color: color-mix(in srgb, var(--m3c-surface-container) 86%, transparent);
		backdrop-filter: blur(18px);
		-webkit-backdrop-filter: blur(18px);
		border-inline-end: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 45%, transparent);
		z-index: 30;
	}

	.nav-brand {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 10px;
		padding: 4px 12px;
	}

	.brand-title {
		display: none;
		font-weight: 700;
		font-size: 1.05rem;
		letter-spacing: -0.01em;
	}

	.school-logo {
		width: 42px;
		height: 42px;
		border-radius: 14px;
		object-fit: cover;
		border: 1px solid var(--m3c-outline-variant);
		flex-shrink: 0;
	}

	.nav-cmlx-wrap {
		flex: 1;
		overflow-y: auto;
	}

	.content-pane {
		flex: 1;
		min-width: 0;
		padding: 18px 24px 36px;
	}

	.content-inner {
		max-width: 1320px;
		margin: 0 auto;
		display: flex;
		flex-direction: column;
		gap: 20px;
	}

	.topbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 14px 20px;
		flex-wrap: wrap;
	}

	.school-identity {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}

	.school-name {
		font-weight: 700;
		font-size: 1.05rem;
	}

	.school-meta {
		font-size: 0.82rem;
		color: var(--m3c-on-surface-variant);
	}

	.user-controls {
		display: flex;
		align-items: center;
		gap: 10px;
		flex-wrap: wrap;
	}

	.user-chip {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 12px;
		border-radius: var(--m3-shape-full);
		background: var(--m3c-surface-container-high);
	}

	.user-name {
		font-size: 0.88rem;
		font-weight: 600;
	}

	.role-badge {
		font-size: 0.72rem;
		font-weight: 700;
		padding: 2px 8px;
		border-radius: var(--m3-shape-full);
		background: var(--m3c-primary-container);
		color: var(--m3c-on-primary-container);
	}

	.main-area {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		min-width: 0;
	}

	.page-stage {
		grid-area: 1 / 1;
		display: flex;
		flex-direction: column;
		gap: 18px;
		min-width: 0;
	}

	@media (width >= 100rem) {
		.nav-brand {
			justify-content: flex-start;
			padding-inline: 20px;
		}
		.brand-title {
			display: inline;
		}
	}

	@media (width < 52.5rem) {
		.app-shell {
			flex-direction: column;
		}

		.nav-pane {
			position: fixed;
			top: auto;
			bottom: 0;
			left: 0;
			right: 0;
			height: auto;
			padding-top: 0;
			border-inline-end: none;
			border-top: 1px solid color-mix(in srgb, var(--m3c-outline-variant) 45%, transparent);
		}

		.nav-brand {
			display: none;
		}

		.nav-cmlx-wrap {
			overflow: visible;
		}

		.content-pane {
			padding: 14px 14px 96px;
		}
	}
</style>
