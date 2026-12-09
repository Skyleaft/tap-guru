<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Button,
		Dialog,
		SelectOutlined,
		Switch,
		Tabs,
		TextFieldOutlined,
		snackbar
	} from 'm3-svelte';
	import DataTable from '$lib/components/DataTable.svelte';
	import {
		apiFetch,
		type AuditLogItem,
		type AuthUser,
		type UserRole
	} from '$lib/api/client';

	let { data } = $props();

	let activeTab = $state('users');
	let users = $state<AuthUser[]>([]);
	let auditLogs = $state<AuditLogItem[]>([]);
	let loading = $state(false);

	let dialogOpen = $state(false);
	let editingUser = $state<AuthUser | null>(null);
	let formNip = $state('');
	let formName = $state('');
	let formEmail = $state('');
	let formPassword = $state('');
	let formRole = $state<UserRole>('GURU');
	let formCanAttend = $state(true);
	let formIsActive = $state(true);
	let saving = $state(false);

	const isAdmin = $derived(data.user.role === 'ADMIN');
	const canManageUsers = $derived(data.user.role === 'ADMIN' || data.user.role === 'OPERATOR');

	async function loadData() {
		loading = true;
		try {
			users = await apiFetch<AuthUser[]>('/web/users');
			if (isAdmin) {
				auditLogs = await apiFetch<AuditLogItem[]>('/web/audit-logs');
			}
		} catch (e) {
			snackbar(e instanceof Error ? e.message : 'Gagal memuat data pengguna.');
		} finally {
			loading = false;
		}
	}

	function openCreate() {
		editingUser = null;
		formNip = '';
		formName = '';
		formEmail = '';
		formPassword = '';
		formRole = 'GURU';
		formCanAttend = true;
		formIsActive = true;
		dialogOpen = true;
	}

	function openEdit(u: AuthUser) {
		editingUser = u;
		formNip = u.nip ?? '';
		formName = u.full_name;
		formEmail = u.email;
		formPassword = '';
		formRole = u.role;
		formCanAttend = u.can_attend;
		formIsActive = u.is_active;
		dialogOpen = true;
	}

	async function saveUser(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		try {
			if (editingUser) {
				await apiFetch(`/web/users/${editingUser.id}`, {
					method: 'PATCH',
					body: JSON.stringify({
						nip: formNip,
						full_name: formName,
						email: formEmail,
						password: formPassword || undefined,
						role: formRole,
						can_attend: formCanAttend,
						is_active: formIsActive
					})
				});
				snackbar('Akun pengguna diperbarui.');
			} else {
				await apiFetch('/web/users', {
					method: 'POST',
					body: JSON.stringify({
						nip: formNip || undefined,
						full_name: formName,
						email: formEmail,
						password: formRole === 'GURU' ? undefined : formPassword,
						role: formRole,
						can_attend: formCanAttend,
						is_active: formIsActive
					})
				});
				snackbar('Akun pengguna dibuat.');
			}
			dialogOpen = false;
			await loadData();
		} catch (err) {
			snackbar(err instanceof Error ? err.message : 'Gagal menyimpan akun.');
		} finally {
			saving = false;
		}
	}

	onMount(() => {
		void loadData();
	});
</script>

<section class="page-header">
	<div>
		<h1>Manajemen Pengguna{isAdmin ? ' & Audit Log' : ''}</h1>
		<p class="subtitle">
			{#if data.user.role === 'OPERATOR'}
				Operator mengelola akun Guru (<code>@guru.sd.belajar.id</code>).
			{:else if isAdmin}
				Admin dapat mengelola semua peran pengguna dan meninjau jejak audit sistem.
			{:else}
				Daftar akun sekolah (tampilan baca).
			{/if}
		</p>
	</div>

	{#if canManageUsers}
		<Button variant="filled" onclick={openCreate}>+ Tambah Akun</Button>
	{/if}
</section>

{#if isAdmin}
	<Tabs
		bind:tab={activeTab}
		items={[
			{ name: 'Daftar Pengguna', value: 'users' },
			{ name: 'Audit Logs', value: 'audit' }
		]}
	/>
{/if}

{#if activeTab === 'users'}
	<DataTable
		headers={['Nama Lengkap', 'NIP', 'Email', 'Peran', 'Absen Mobile', 'Status', 'Aksi']}
		isEmpty={users.length === 0}
		emptyText={loading ? 'Memuat...' : 'Belum ada pengguna.'}
	>
		{#each users as u (u.id)}
			<tr>
				<td><strong>{u.full_name}</strong></td>
				<td>{u.nip ?? '-'}</td>
				<td>{u.email}</td>
				<td><span class="status-pill status-pending">{u.role}</span></td>
				<td>{u.can_attend ? 'Ya' : 'Tidak'}</td>
				<td>
					<span class={`status-pill ${u.is_active ? 'status-hadir' : 'status-rejected'}`}>
						{u.is_active ? 'Aktif' : 'Nonaktif'}
					</span>
				</td>
				<td>
					{#if canManageUsers && (isAdmin || u.role === 'GURU')}
						<Button variant="text" onclick={() => openEdit(u)}>Ubah</Button>
					{:else}
						-
					{/if}
				</td>
			</tr>
		{/each}
	</DataTable>
{:else if isAdmin}
	<DataTable
		headers={['Waktu', 'Aktor', 'Aksi', 'Target', 'Detail']}
		isEmpty={auditLogs.length === 0}
		emptyText="Belum ada catatan audit."
	>
		{#each auditLogs as log (log.id)}
			<tr>
				<td>{new Date(log.created_at).toLocaleString('id-ID')}</td>
				<td>{log.actor_name ?? 'Sistem'}</td>
				<td><code>{log.action}</code></td>
				<td>{log.target_type ?? '-'}</td>
				<td><code class="meta-json">{JSON.stringify(log.metadata)}</code></td>
			</tr>
		{/each}
	</DataTable>
{/if}

<Dialog headline={editingUser ? 'Ubah Akun Pengguna' : 'Tambah Akun Baru'} bind:open={dialogOpen}>
	<form id="user-form" class="user-form" onsubmit={saveUser}>
		<TextFieldOutlined label="Nama Lengkap" bind:value={formName} required />
		<TextFieldOutlined label="NIP (Opsional)" bind:value={formNip} />
		<TextFieldOutlined label="Email" type="email" bind:value={formEmail} required />

		{#if isAdmin}
			<SelectOutlined
				label="Peran (Role)"
				bind:value={formRole}
				options={[
					{ text: 'GURU (Mobile SSO)', value: 'GURU' },
					{ text: 'OPERATOR (Portal Web)', value: 'OPERATOR' },
					{ text: 'KEPALA_SEKOLAH (Portal Web)', value: 'KEPALA_SEKOLAH' },
					{ text: 'ADMIN (Full Access)', value: 'ADMIN' }
				]}
			/>
		{/if}

		{#if formRole !== 'GURU'}
			<TextFieldOutlined
				label={editingUser ? 'Kata Sandi Baru (Kosongkan jika tetap)' : 'Kata Sandi (min 8 karakter)'}
				type="password"
				bind:value={formPassword}
				required={!editingUser}
			/>
		{/if}

		<label class="switch-row">
			<span>Wajib / Diizinkan Absen Mobile (`can_attend`)</span>
			<Switch bind:checked={formCanAttend} />
		</label>

		<label class="switch-row">
			<span>Akun Aktif</span>
			<Switch bind:checked={formIsActive} />
		</label>
	</form>

	{#snippet buttons()}
		<Button variant="text" onclick={() => (dialogOpen = false)} disabled={saving}>
			Batal
		</Button>
		<Button form="user-form" disabled={saving}>
			{saving ? 'Menyimpan...' : 'Simpan'}
		</Button>
	{/snippet}
</Dialog>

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

	.user-form {
		display: flex;
		flex-direction: column;
		gap: 14px;
		min-width: min(82vw, 420px);
	}

	.user-form > :global(.m3-container) {
		width: 100%;
		min-width: 0;
	}

	.switch-row {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 12px;
		font-size: 0.9rem;
	}

	.meta-json {
		font-size: 0.76rem;
		word-break: break-word;
	}
</style>
