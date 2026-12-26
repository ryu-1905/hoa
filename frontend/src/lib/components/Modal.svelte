<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		open: boolean;
		title: string;
		onClose: () => void;
		children: Snippet;
	}

	let { open, title, onClose, children }: Props = $props();

	function handleKeydown(event: KeyboardEvent) {
		if (open && event.key === 'Escape') {
			onClose();
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

{#if open}
	<button type="button" class="modal-backdrop" aria-label="Đóng hộp thoại" onclick={onClose}
	></button>

	<div
		class="modal-panel"
		role="dialog"
		aria-modal="true"
		aria-labelledby="modal-title"
		tabindex="-1"
	>
		<div class="modal-header">
			<h2 id="modal-title">{title}</h2>
			<button type="button" class="modal-close" aria-label="Đóng" onclick={onClose}>
				<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
					<path d="M6 6l12 12M18 6L6 18" stroke-linecap="round" />
				</svg>
			</button>
		</div>

		<div class="modal-body">
			{@render children()}
		</div>
	</div>
{/if}

<style>
	.modal-backdrop {
		position: fixed;
		inset: 0;
		z-index: 60;
		border: none;
		padding: 0;
		background: rgba(2, 6, 23, 0.72);
		cursor: pointer;
	}

	.modal-panel {
		position: fixed;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		z-index: 70;
		width: min(600px, calc(100vw - 2rem));
		max-height: min(86dvh, 740px);
		display: flex;
		flex-direction: column;
		border-radius: var(--radius-lg);
		background: var(--bg-surface);
		border: 1px solid var(--border-strong);
		box-shadow: 0 28px 70px rgba(0, 0, 0, 0.75);
		overflow: hidden;
	}

	.modal-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 1.15rem 1.35rem;
		border-bottom: 1px solid var(--border-subtle);
		flex-shrink: 0;
	}

	.modal-header h2 {
		margin: 0;
		font-size: 1.15rem;
		font-weight: 700;
		color: var(--text-primary);
	}

	.modal-close {
		width: 38px;
		height: 38px;
		padding: 0;
		border: 1px solid transparent;
		border-radius: var(--radius-md);
		background: transparent;
		color: var(--text-secondary);
		display: grid;
		place-items: center;
		cursor: pointer;
	}

	.modal-close:hover {
		background: var(--bg-hover);
		color: var(--text-primary);
	}

	.modal-close svg {
		width: 20px;
		height: 20px;
	}

	.modal-body {
		padding: 1.25rem 1.35rem 1.4rem;
		overflow-y: auto;
	}

	@media (max-width: 640px) {
		.modal-panel {
			top: auto;
			bottom: 0;
			left: 50%;
			transform: translateX(-50%);
			width: 100vw;
			max-height: 88dvh;
			border-bottom-left-radius: 0;
			border-bottom-right-radius: 0;
			border-left: none;
			border-right: none;
			border-bottom: none;
		}
		.modal-body {
			padding-bottom: calc(1.4rem + env(safe-area-inset-bottom));
		}
	}
</style>
