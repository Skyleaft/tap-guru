<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { Button, Icon, NavigationRail, NavigationRailItem, snackbar } from 'm3-svelte';
	import iconDashboard from '@ktibow/iconset-material-symbols/dashboard';
	import iconCalendarMonth from '@ktibow/iconset-material-symbols/calendar-month';
	import iconEventAvailable from '@ktibow/iconset-material-symbols/event-available';
	import iconCampaign from '@ktibow/iconset-material-symbols/campaign';
	import iconGroup from '@ktibow/iconset-material-symbols/group';
	import iconSettings from '@ktibow/iconset-material-symbols/settings';
	import iconLogout from '@ktibow/iconset-material-symbols/logout';
	import AuroraBackground from '$lib/components/AuroraBackground.svelte';
	import { apiFetch } from '$lib/api/client';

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
	<aside class="rail-pane">
		<NavigationRail collapse="no" alignment="top">
			<div class="rail-brand">
				{#if data.settings?.profile.logo_url}
					<img
						src={data.settings.profile.logo_url}
						alt="Logo Sekolah"
						class="school-logo"
					/>
				{:else}
					<div class="school-fallback">TG</div>
				{/if}
			</div>

			{#each navItems as item}
				<NavigationRailItem
					href={item.href}
					label={item.label}
					icon={item.icon}
					active={page.url.pathname.startsWith(item.href)}
				/>
			{/each}
		</NavigationRail>
	</aside>

	<div class="content-pane">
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

		<nav class="mobile-nav glass-surface" aria-label="Navigasi Portal">
			{#each navItems as item}
				<a
					href={item.href}
					class="mobile-nav-link"
					class:active={page.url.pathname.startsWith(item.href)}
				>
					<Icon icon={item.icon} />
					<span>{item.label}</span>
				</a>
			{/each}
		</nav>

		<main class="main-area">
			{@render children()}
		</main>
	</div>
</div>

<style>
	.app-shell {
		min-height: 100vh;
		display: flex;
		gap: 16px;
		padding: 16px;
		max-width: 1480px;
		margin: 0 auto;
	}

	.rail-pane {
		flex-shrink: 0;
		position: sticky;
		top: 16px;
		height: calc(100vh - 32px);
		display: flex;
	}

	.rail-brand {
		display: grid;
		place-items: center;
		padding: 8px 0 16px;
	}

	.school-logo {
		width: 44px;
		height: 44px;
		border-radius: 14px;
		object-fit: cover;
		border: 1px solid var(--m3c-outline-variant);
	}

	.school-fallback {
		width: 44px;
		height: 44px;
		border-radius: 14px;
		display: grid;
		place-items: center;
		font-weight: 800;
		background: var(--m3c-primary);
		color: var(--m3c-on-primary);
	}

	.content-pane {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 18px;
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
	}

	.school-name {
		font-weight: 700;
		font-size: 1.05rem;
	}

	.school-meta {
		font-size: 0.8rem;
		color: var(--m3c-on-surface-variant);
	}

	.user-controls {
		display: flex;
		align-items: center;
		gap: 12px;
		flex-wrap: wrap;
	}

	.user-chip {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 12px;
		border-radius: 999px;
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
		border-radius: 999px;
		background: var(--m3c-primary-container);
		color: var(--m3c-on-primary-container);
	}

	.mobile-nav {
		display: none;
		padding: 8px;
		gap: 6px;
		overflow-x: auto;
	}

	.mobile-nav-link {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 8px 12px;
		border-radius: 999px;
		text-decoration: none;
		color: var(--m3c-on-surface-variant);
		font-size: 0.84rem;
		font-weight: 600;
		white-space: nowrap;
	}

	.mobile-nav-link.active {
		background: var(--m3c-secondary-container);
		color: var(--m3c-on-secondary-container);
	}

	.main-area {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: 18px;
		padding-bottom: 32px;
	}

	@media (max-width: 900px) {
		.rail-pane {
			display: none;
		}
		.mobile-nav {
			display: flex;
		}
	}
</style>
