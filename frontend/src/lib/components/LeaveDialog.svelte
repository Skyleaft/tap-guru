<script lang="ts">
	import { Button, Dialog, TextFieldOutlinedMultiline } from 'm3-svelte';
	import type { LeaveRequestItem } from '$lib/api/client';

	interface Props {
		open: boolean;
		leave: LeaveRequestItem | null;
		action: 'APPROVED' | 'REJECTED';
		submitting?: boolean;
		onSubmit: (note: string) => void;
	}

	let {
		open = $bindable(),
		leave,
		action,
		submitting = false,
		onSubmit
	}: Props = $props();

	let note = $state('');

	$effect(() => {
		if (open) {
			note = '';
		}
	});

	function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		onSubmit(note);
	}
</script>

<Dialog
	headline={action === 'APPROVED' ? 'Setujui Pengajuan' : 'Tolak Pengajuan'}
	bind:open
>
	{#if leave}
		<div class="summary-box">
			<p><strong>Guru:</strong> {leave.full_name ?? leave.email ?? '-'}</p>
			<p><strong>Jenis & Tanggal:</strong> {leave.leave_type} ({leave.start_date} s.d. {leave.end_date})</p>
			<p><strong>Alasan:</strong> {leave.reason}</p>
			{#if leave.attachment_url}
				<p>
					<a href={leave.attachment_url} target="_blank" rel="noreferrer">
						Lihat Lampiran Surat
					</a>
				</p>
			{/if}
		</div>
	{/if}

	<form id="leave-review-form" onsubmit={handleSubmit}>
		<TextFieldOutlinedMultiline
			label="Catatan Peninjau (Opsional)"
			bind:value={note}
		/>
	</form>

	{#snippet buttons()}
		<Button variant="text" onclick={() => (open = false)} disabled={submitting}>
			Batal
		</Button>
		<Button form="leave-review-form" disabled={submitting}>
			{submitting
				? 'Menyimpan...'
				: action === 'APPROVED'
					? 'Setujui & Kirim Notif'
					: 'Tolak & Kirim Notif'}
		</Button>
	{/snippet}
</Dialog>

<style>
	.summary-box {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 12px 14px;
		margin-bottom: 16px;
		border-radius: 14px;
		background: var(--m3c-surface-container);
		font-size: 0.9rem;
	}
	.summary-box p {
		margin: 0;
	}
	.summary-box a {
		color: var(--m3c-primary);
		font-weight: 600;
	}
</style>
