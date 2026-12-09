<script lang="ts">
	import { goto } from '$app/navigation';
	import { fly } from 'svelte/transition';
	import { z } from 'zod';
	import { Button, Card, Icon, TextFieldOutlined, snackbar } from 'm3-svelte';
	import iconLogin from '@ktibow/iconset-material-symbols/login';
	import AuroraBackground from '$lib/components/AuroraBackground.svelte';
	import { apiFetch, ApiError, type AuthUser } from '$lib/api/client';
	import { flyRowPreset } from '$lib/motion/presets';

	const loginSchema = z.object({
		email: z.string().email('Format email tidak valid'),
		password: z.string().min(6, 'Kata sandi minimal 6 karakter')
	});

	let email = $state('');
	let password = $state('');
	let loading = $state(false);
	let errorMessage = $state<string | null>(null);

	async function handleLogin(e: SubmitEvent) {
		e.preventDefault();
		errorMessage = null;

		const parsed = loginSchema.safeParse({ email, password });
		if (!parsed.success) {
			errorMessage = parsed.error.issues[0]?.message ?? 'Input tidak valid.';
			return;
		}

		loading = true;
		try {
			await apiFetch<{ user: AuthUser }>('/auth/login', {
				method: 'POST',
				body: JSON.stringify({ email: parsed.data.email, password: parsed.data.password })
			});
			snackbar('Berhasil masuk ke Portal TapGuru');
			await goto('/monitoring', { invalidateAll: true });
		} catch (err) {
			if (err instanceof ApiError) {
				errorMessage = err.message;
			} else {
				errorMessage = 'Tidak dapat terhubung ke server backend.';
			}
		} finally {
			loading = false;
		}
	}
</script>

<AuroraBackground intense />

<main class="login-shell">
	<div class="login-container" in:fly={flyRowPreset}>
		<Card variant="elevated">
			<div class="login-card-body">
				<div class="brand-header">
					<div class="brand-mark">TG</div>
					<div>
						<h1 class="m3-font-headline-medium">TapGuru Portal</h1>
						<p class="subtitle">Manajemen Kehadiran Guru Sekolah Dasar</p>
					</div>
				</div>

				{#if errorMessage}
					<div class="error-banner" transition:fly={flyRowPreset}>
						{errorMessage}
					</div>
				{/if}

				<form class="login-form" onsubmit={handleLogin}>
					<TextFieldOutlined
						label="Email Operator / Kepsek / Admin"
						type="email"
						bind:value={email}
						required
						disabled={loading}
					/>
					<TextFieldOutlined
						label="Kata Sandi"
						type="password"
						bind:value={password}
						required
						disabled={loading}
					/>

					<div class="submit-row">
						<Button variant="filled" size="l" iconType="left" disabled={loading}>
							<Icon icon={iconLogin} />
							{loading ? 'Memproses...' : 'Masuk ke Portal'}
						</Button>
					</div>
				</form>

				<p class="hint">
					Guru login menggunakan akun <code>@guru.sd.belajar.id</code> melalui Aplikasi Mobile TapGuru.
				</p>
			</div>
		</Card>
	</div>
</main>

<style>
	.login-shell {
		min-height: 100vh;
		display: grid;
		place-items: center;
		padding: 24px;
	}

	.login-container {
		width: 100%;
		max-width: 440px;
	}

	.login-card-body {
		padding: 8px;
		display: flex;
		flex-direction: column;
		gap: 18px;
	}

	.brand-header {
		display: flex;
		align-items: center;
		gap: 14px;
	}

	.brand-mark {
		width: 52px;
		height: 52px;
		border-radius: 16px;
		display: grid;
		place-items: center;
		font-weight: 800;
		font-size: 1.25rem;
		background: var(--m3c-primary);
		color: var(--m3c-on-primary);
	}

	h1 {
		margin: 0;
		font-size: 1.5rem;
		font-weight: 700;
	}

	.subtitle {
		margin: 2px 0 0;
		font-size: 0.88rem;
		color: var(--m3c-on-surface-variant);
	}

	.error-banner {
		padding: 12px 14px;
		border-radius: 14px;
		background: var(--m3c-error-container);
		color: var(--m3c-on-error-container);
		font-size: 0.9rem;
		font-weight: 500;
	}

	.login-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.login-form > :global(.m3-container) {
		width: 100%;
		min-width: 0;
	}

	.submit-row {
		display: flex;
		justify-content: stretch;
		margin-top: 4px;
	}

	.submit-row :global(button) {
		width: 100%;
	}

	.hint {
		margin: 0;
		font-size: 0.82rem;
		color: var(--m3c-on-surface-variant);
		line-height: 1.45;
	}
</style>
