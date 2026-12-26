<script lang="ts">
	import Button from './Button.svelte';

	interface Props {
		open: boolean;
		title: string;
		message: string;
		confirmLabel?: string;
		cancelLabel?: string;
		danger?: boolean;
		loading?: boolean;
		onConfirm: () => void;
		onCancel: () => void;
	}

	let {
		open,
		title,
		message,
		confirmLabel = 'Xác nhận',
		cancelLabel = 'Hủy',
		danger = true,
		loading = false,
		onConfirm,
		onCancel
	}: Props = $props();

	function handleKeydown(event: KeyboardEvent) {
		if (open && !loading && event.key === 'Escape') {
			onCancel();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
	<button
		type="button"
		class="dialog-backdrop"
		aria-label="Đóng hộp thoại"
		disabled={loading}
		onclick={onCancel}
	></button>

	<div
		class="dialog-panel"
		role="dialog"
		aria-modal="true"
		aria-labelledby="confirm-dialog-title"
		tabindex="-1"
	>
		<h2 id="confirm-dialog-title" class="dialog-title">{title}</h2>
		<p class="dialog-message">{message}</p>

		<div class="dialog-actions">
			<Button type="button" variant="ghost" disabled={loading} onclick={onCancel}>
				{cancelLabel}
			</Button>
			<Button type="button" variant={danger ? 'danger' : 'primary'} {loading} onclick={onConfirm}>
				{confirmLabel}
			</Button>
		</div>
	</div>
{/if}

<style>
	.dialog-backdrop {
		position: fixed;
		inset: 0;
		z-index: 60;
		border: none;
		padding: 0;
		background: rgba(2, 6, 23, 0.72);
		cursor: pointer;
	}

	.dialog-panel {
		position: fixed;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		z-index: 70;
		width: min(400px, calc(100vw - 2rem));
		padding: 1.4rem;
		border-radius: var(--radius-lg);
		background: var(--bg-surface);
		border: 1px solid var(--border-strong);
		box-shadow: 0 28px 70px rgba(0, 0, 0, 0.75);
	}

	.dialog-title {
		margin: 0 0 0.45rem;
		font-size: 1.15rem;
		font-weight: 700;
		color: var(--text-primary);
	}

	.dialog-message {
		margin: 0 0 1.25rem;
		font-size: 0.92rem;
		line-height: 1.5;
		color: var(--text-secondary);
	}

	.dialog-actions {
		display: flex;
		justify-content: flex-end;
		gap: 0.6rem;
	}
</style>
